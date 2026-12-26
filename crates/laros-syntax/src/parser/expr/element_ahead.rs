//! Where an element or an `@{ }` ends that's read ahead of the cursor. What stands in an element's text is no
//! code, and a `}` or a `)` there closes nothing, so a look ahead over code passes it whole
//! ([`Parser::end_of_element_in_code`]). And in `c ? <p>a</p> : b`, the
//! `:` that tells whose the `?` is stands after the element ([`ternary`](super::ternary)).
//!
//! Each part is read in the mode the lexer needs there, with a loop and a stack, never
//! by recursing. An element ends at its own closing tag, whatever is left open in it, as the parser
//! ends it. One that's left open has no end, and neither has one with a closing tag in it that closes
//! nothing: what it was meant to be is the parser's to say, once it's read.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::ahead::{Ahead, CodeTokens, is_left_open, token_before};
use crate::parser::markup::is_void_element;
use crate::parser::parts::end_of_unit;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{CodeFrom, Parser};

/// Where each element that was read ahead ends, by the code from its `<` on: `None` for one that
/// has no end there. An element inside another is kept too, and passed when the one around it is read,
/// so none is read again however deep they nest.
#[derive(Debug, Default)]
pub(in crate::parser) struct ElementEnds(BTreeMap<CodeFrom, Option<usize>>);

/// What a reading is inside.
#[derive(Debug)]
enum Part<'a> {
    /// The start tag of the element `name`, whose `<` is at byte `start`.
    StartTag { start: usize, name: &'a str },
    /// What stands in quotes, by its lexer mode: a value in a start tag, or a string of code.
    Quoted(Mode),
    /// The content of the element `name`, whose `<` is at byte `start`.
    Content { start: usize, name: &'a str },
    /// Code up to its `}`, where `tags` tells whether a tag can start. What stands before the block of an
    /// `@if (…)` ends at the `{` outside its `parens`, and so many are open.
    Code {
        parens: Option<usize>,
        tags: TagStarts,
    },
}

impl Part<'_> {
    /// The code after an `@{`, or after JSX's `{`.
    const IN_BRACES: Self = Self::Code {
        parens: None,
        tags: TagStarts::after(SyntaxKind::L_BRACE),
    };
    /// The code after an `@if`, an `@for`, an `@match` or an `@catch`, up to its block. An `else`
    /// after that is read as text, and the elements in its block as any others.
    const AFTER_KEYWORD: Self = Self::Code {
        parens: Some(0),
        tags: TagStarts::after(SyntaxKind::AT_IF),
    };
}

impl Parser<'_> {
    /// Where the element ends whose `<`, which starts a tag, is at byte `start`.
    /// `None` for one that's left open, or that holds a closing tag which closes nothing.
    pub(in crate::parser) fn end_of_element(&mut self, start: usize) -> Option<usize> {
        let mut ends = std::mem::take(&mut self.element_ends);
        let from = self.code_from(start);
        if !ends.0.contains_key(&from) {
            let mut reading = Reading {
                p: self,
                ends: &mut ends,
                open: Vec::new(),
                end: self.text_end(),
                is_insertion: false,
                with_elements: true,
            };
            let name_end = reading.open_tag(start);
            reading.read(name_end);
        }
        let end = ends.0.get(&from).copied().flatten();
        self.element_ends = ends;
        end
    }

    /// Where the `@{ }` ends whose code starts at byte `code`, after its `}`, when that stands before byte
    /// `line_end`, where its line ends or the text does that it's in. This is the one search for it.
    ///
    /// The parser ends an element left open at the insertion's `}`, as in `@{<b>5}`. So where the elements
    /// don't end, the line is read once more, with its tags as code.
    pub(in crate::parser) fn end_of_insertion(
        &self,
        code: usize,
        line_end: usize,
    ) -> Option<usize> {
        let read = |with_elements| {
            let mut reading = Reading {
                p: self,
                ends: &mut ElementEnds::default(),
                open: vec![Part::IN_BRACES],
                end: line_end.min(self.text_end()),
                is_insertion: true,
                with_elements,
            };
            reading.read(code)
        };
        read(true).or_else(|| read(false))
    }

    /// [`Self::end_of_element`] of the one that starts with `token`, the next token of the code that
    /// `tags` has read, if one does.
    pub(in crate::parser) fn end_of_element_in_code(
        &mut self,
        token: Ahead,
        tags: &TagStarts,
    ) -> Option<usize> {
        let starts_one = tags.starts_with(self, token);
        starts_one
            .then(|| self.end_of_element(token.start))
            .flatten()
    }

    /// Where the code ends that `token` starts, the next token of what `tags` has read: the token, or all
    /// of the element, the string or the brackets that it opens. `tags` goes on past it.
    pub(in crate::parser) fn pass_unit(&mut self, token: Ahead, tags: &mut TagStarts) -> usize {
        let element = self.end_of_element_in_code(token, tags);
        let end = element.unwrap_or_else(|| end_of_unit(self, token));
        tags.pass(CodeTokens::last_kind(token.kind));
        if end != token.end {
            tags.pass(if element.is_some() {
                SyntaxKind::SLASH_GT
            } else {
                SyntaxKind::R_PAREN // of the brackets it opens
            });
        }
        end
    }
}

/// A reading ahead of the cursor.
struct Reading<'r, 'a> {
    p: &'r Parser<'a>,
    ends: &'r mut ElementEnds,
    /// What it's inside, innermost last.
    open: Vec<Part<'a>>,
    /// The byte where the text ends that's read.
    end: usize,
    /// Whether it's of an `@{ }`. Each one in its strings is read as it's written, to its own `}`: whether one
    /// is left open is [asked with this answer](Parser::end_of_hole_left_open).
    is_insertion: bool,
    /// Whether a tag in code opens an element.
    with_elements: bool,
}

impl<'a> Reading<'_, 'a> {
    /// Reads on from byte `at`. Returns where the last part closes, if all of them do.
    fn read(&mut self, mut at: usize) -> Option<usize> {
        while !self.open.is_empty() {
            let Some(next) = self.read_on(at) else {
                self.leave_open(0);
                return None;
            };
            at = next;
        }
        Some(at)
    }

    /// Reads one token at byte `at`, inside the last of the open parts, and returns where the next
    /// one is read. `None` where no element and no code goes on so.
    fn read_on(&mut self, at: usize) -> Option<usize> {
        let (p, end) = (self.p, self.end);
        let token_in = |mode| token_before(p, mode, at, Some(end));
        match self.open.last_mut()? {
            &mut Part::StartTag { start, name } => {
                let token = token_in(Mode::Tag);
                match token.kind {
                    SyntaxKind::EOF | SyntaxKind::LT | SyntaxKind::LT_SLASH => return None,
                    SyntaxKind::STRING_OPEN => self.open.push(Part::Quoted(Mode::AttrText)),
                    SyntaxKind::AT_BRACE | SyntaxKind::L_BRACE => self.open.push(Part::IN_BRACES),
                    SyntaxKind::GT if !is_void_element(name) => {
                        self.open.pop();
                        self.open.push(Part::Content { start, name });
                    }
                    SyntaxKind::GT | SyntaxKind::SLASH_GT => self.close(start, token.end),
                    _ => {}
                }
                Some(token.end)
            }
            &mut Part::Quoted(mode) => {
                let token = token_in(mode);
                match token.kind {
                    // A line break, which a value may go on after.
                    SyntaxKind::EOF if mode == Mode::AttrText && token.start < end => {
                        return Some(token.start + 1);
                    }
                    SyntaxKind::EOF => return None,
                    SyntaxKind::STRING_CLOSE | SyntaxKind::MULTILINE_STRING_CLOSE => {
                        self.open.pop();
                    }
                    SyntaxKind::AT_BRACE => {
                        if !self.is_insertion
                            && let Some(end) = p.end_of_hole_left_open(token.end)
                        {
                            return Some(end);
                        }
                        self.open.push(Part::IN_BRACES);
                    }
                    _ => {}
                }
                Some(token.end)
            }
            &mut Part::Content { start, name } => {
                let token = token_in(Mode::Content);
                match token.kind {
                    // Content stops before a tag, and where the text ends.
                    SyntaxKind::EOF => return self.read_tag((start, name), token.start),
                    SyntaxKind::AT_BRACE => self.open.push(Part::IN_BRACES),
                    SyntaxKind::AT_IF
                    | SyntaxKind::AT_FOR
                    | SyntaxKind::AT_MATCH
                    | SyntaxKind::AT_CATCH => self.open.push(Part::AFTER_KEYWORD),
                    _ => {}
                }
                Some(token.end)
            }
            Part::Code { parens, tags } => {
                let token = token_in(Mode::Code);
                if self.with_elements && tags.starts_with(p, token) {
                    // Another element may stand straight after this one, as after a `;`.
                    tags.pass(SyntaxKind::SEMI);
                    return self.read_inner(token.start);
                }
                tags.pass_token(p, token);
                match token.kind {
                    SyntaxKind::EOF => return None,
                    SyntaxKind::STRING_OPEN => self.open.push(Part::Quoted(Mode::StringSingle)),
                    SyntaxKind::MULTILINE_STRING_OPEN => {
                        self.open.push(Part::Quoted(Mode::StringMulti));
                    }
                    // The rest of the line is no string's, which has its error.
                    SyntaxKind::BAD_STRING if is_left_open(&p.text()[token.start..token.end]) => {
                        let quote = p.text()[token.start..].chars().next();
                        return Some(token.start + quote.map_or(1, char::len_utf8));
                    }
                    SyntaxKind::L_PAREN => *parens = parens.map(|open| open + 1),
                    SyntaxKind::R_PAREN => *parens = parens.map(|open| open.saturating_sub(1)),
                    SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => {
                        tags.pass(SyntaxKind::R_BRACE); // what stands before the code behind the braces
                        if *parens == Some(0) {
                            self.open.pop();
                        }
                        self.open.push(Part::IN_BRACES);
                    }
                    SyntaxKind::R_BRACE => {
                        self.open.pop();
                    }
                    _ => {}
                }
                Some(token.end)
            }
        }
    }

    /// Reads the tag at byte `at` in the content of `element`, given by its start and its name: a start
    /// tag, or the closing tag of that element or of one around it. Any other closing tag is a mistake.
    fn read_tag(&mut self, element: (usize, &str), at: usize) -> Option<usize> {
        let p = self.p;
        let Some(written) = p.closing_tag_at(at) else {
            if !p.rest_in_reach(at).starts_with('<') {
                return None;
            }
            return self.read_inner(at);
        };
        let (start, name) = element;
        let after_name = at + "</".len() + written.len();
        let gt = token_before(p, Mode::Tag, after_name, Some(self.end));
        if gt.kind != SyntaxKind::GT {
            return None;
        }
        if written == name {
            self.close(start, gt.end);
            return Some(gt.end);
        }
        // The `</p>` in `<p>a <b>c</p>` ends the `<b>` too. No tag closes an element around the code
        // that it stands in.
        let around = self
            .open
            .iter()
            .rposition(|part| !matches!(part, Part::Content { name, .. } if *name != written))?;
        let &Part::Content { start, .. } = &self.open[around] else {
            return None;
        };
        self.leave_open(around + 1);
        self.close(start, gt.end);
        Some(gt.end)
    }

    /// Goes past the element at byte `start`, inside the last of the open parts, when it was read
    /// before, and into its start tag otherwise. `None` for one known to have no end: what's around it
    /// has none either.
    fn read_inner(&mut self, start: usize) -> Option<usize> {
        match self.ends.0.get(&self.p.code_from(start)) {
            Some(&known) => known,
            None => Some(self.open_tag(start)),
        }
    }

    /// Goes into the start tag whose `<` is at byte `start`, and returns where its name ends. JSX's `<>`
    /// has none.
    fn open_tag(&mut self, start: usize) -> usize {
        let from = start + "<".len();
        let name = self.p.tag_name_at(from);
        self.open.push(Part::StartTag { start, name });
        from + name.len()
    }

    /// Leaves the open parts from the one numbered `first` on. The elements among them have no end.
    fn leave_open(&mut self, first: usize) {
        for part in self.open.drain(first..) {
            if let Part::StartTag { start, .. } | Part::Content { start, .. } = part {
                self.ends.0.insert(self.p.code_from(start), None);
            }
        }
    }

    /// Closes the last of the open parts, the element that starts at byte `start`, at byte `end`.
    fn close(&mut self, start: usize, end: usize) {
        self.open.pop();
        self.ends.0.insert(self.p.code_from(start), Some(end));
    }
}
