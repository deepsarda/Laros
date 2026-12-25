//! Where an element ends that's read ahead of the cursor. What stands in its text is no code, and a
//! `}` or a `)` there closes nothing, so a look ahead over code passes it whole
//! ([`Parser::end_of_element_in_code`]). And in `c ?`, with `<p>a</p> :` on the line below, only the
//! `:` after the element tells that the `?` is JavaScript's ([`ternary`](super::ternary)).
//!
//! Each part of the element is read in the mode the lexer needs there, with a loop and a stack, never
//! by recursing. An element ends at its own closing tag, whatever is left open in it, as the parser
//! ends it. One that's left open has no end, and neither has one with a closing tag in it that closes
//! nothing: what it was meant to be is the parser's to say, once it's read.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::ahead::{Ahead, CodeTokens, code_at, token_at};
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
    /// A quoted value in a start tag.
    QuotedValue,
    /// The content of the element `name`, whose `<` is at byte `start`.
    Content { start: usize, name: &'a str },
    /// Code, `brackets` deep, where `tags` tells whether a tag can start. It ends at the `}` that
    /// closes the last of its brackets: that of an `@{ }`, or of the block after an `@if (…)`.
    Code { brackets: usize, tags: TagStarts },
}

impl Part<'_> {
    /// The code after an `@{`, or after JSX's `{`.
    const IN_BRACES: Self = Self::Code {
        brackets: 1,
        tags: TagStarts::after(SyntaxKind::L_BRACE),
    };
    /// The code after an `@if`, an `@for`, an `@match` or an `@catch`, through its block. An `else`
    /// after that is read as text, and the elements in its block as any others.
    const AFTER_KEYWORD: Self = Self::Code {
        brackets: 0,
        tags: TagStarts::after(SyntaxKind::AT_IF),
    };
}

impl Parser<'_> {
    /// Where the element ends whose `<`, which starts a tag, is at byte `start`.
    /// `None` for one that's left open, or that holds a closing tag which closes nothing.
    pub(in crate::parser) fn end_of_element(&mut self, start: usize) -> Option<usize> {
        let mut ends = std::mem::take(&mut self.element_ends);
        let end = ends.end_of(self, start);
        self.element_ends = ends;
        end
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

    /// [`Self::end_of_element_in_code`], for an element that ends at byte `limit` at the latest.
    pub(in crate::parser) fn end_of_element_within(
        &mut self,
        limit: usize,
        token: Ahead,
        tags: &TagStarts,
    ) -> Option<usize> {
        if !tags.starts_with(self, token) {
            return None;
        }
        self.with_text_to(limit, |p| p.end_of_element(token.start))
    }

    /// Where the code ends that `token` starts, the next token of what `tags` has read: the token, or all
    /// of the element, the string or the brackets that it opens. `tags` goes on past it.
    pub(super) fn pass_unit(&mut self, token: Ahead, tags: &mut TagStarts) -> usize {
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

impl ElementEnds {
    /// [`Parser::end_of_element`].
    fn end_of(&mut self, p: &Parser<'_>, start: usize) -> Option<usize> {
        if let Some(&end) = self.0.get(&p.code_from(start)) {
            return end;
        }
        let mut open = Vec::new();
        let mut at = open_tag(p, &mut open, start);
        while let Some(next) = self.read_on(p, &mut open, at) {
            at = next;
        }
        self.leave_open(p, open);
        self.0.get(&p.code_from(start)).copied().flatten()
    }

    /// Reads one token at byte `at`, inside the last of the `open` parts, and returns where the next
    /// one is read. `None` once the first part is closed, and where no element goes on so.
    fn read_on<'a>(
        &mut self,
        p: &Parser<'a>,
        open: &mut Vec<Part<'a>>,
        at: usize,
    ) -> Option<usize> {
        match open.last_mut()? {
            &mut Part::StartTag { start, name } => {
                let token = token_at(p, Mode::Tag, at);
                match token.kind {
                    SyntaxKind::EOF | SyntaxKind::LT | SyntaxKind::LT_SLASH => return None,
                    SyntaxKind::STRING_OPEN => open.push(Part::QuotedValue),
                    SyntaxKind::AT_BRACE | SyntaxKind::L_BRACE => open.push(Part::IN_BRACES),
                    SyntaxKind::GT if !is_void_element(name) => {
                        open.pop();
                        open.push(Part::Content { start, name });
                    }
                    SyntaxKind::GT | SyntaxKind::SLASH_GT => self.close(p, open, start, token.end),
                    _ => {}
                }
                Some(token.end)
            }
            Part::QuotedValue => {
                let token = token_at(p, Mode::AttrText, at);
                match token.kind {
                    SyntaxKind::EOF if token.start < p.text_end() => {
                        // A line break, which the value may go on after.
                        return Some(token.start + 1);
                    }
                    SyntaxKind::EOF => return None,
                    SyntaxKind::STRING_CLOSE => {
                        open.pop();
                    }
                    SyntaxKind::AT_BRACE => {
                        match p.end_of_hole_left_open(token.end, Mode::AttrText) {
                            Some(end) => return Some(end),
                            None => open.push(Part::IN_BRACES),
                        }
                    }
                    _ => {}
                }
                Some(token.end)
            }
            &mut Part::Content { start, name } => {
                let token = token_at(p, Mode::Content, at);
                match token.kind {
                    // Content stops before a tag, and where the text ends.
                    SyntaxKind::EOF => return self.read_tag(p, open, (start, name), token.start),
                    SyntaxKind::AT_BRACE => open.push(Part::IN_BRACES),
                    SyntaxKind::AT_IF
                    | SyntaxKind::AT_FOR
                    | SyntaxKind::AT_MATCH
                    | SyntaxKind::AT_CATCH => open.push(Part::AFTER_KEYWORD),
                    _ => {}
                }
                Some(token.end)
            }
            Part::Code { brackets, tags } => {
                let token = code_at(p, at);
                match token.kind {
                    SyntaxKind::EOF => return None,
                    SyntaxKind::LT if tags.starts_with(p, token) => {
                        // Another element may stand straight after this one, as after a `;`.
                        tags.pass(SyntaxKind::SEMI);
                        return self.read_inner(p, open, token.start);
                    }
                    SyntaxKind::L_PAREN
                    | SyntaxKind::L_BRACKET
                    | SyntaxKind::L_BRACE
                    | SyntaxKind::AT_BRACE => *brackets += 1,
                    SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                        *brackets = brackets.checked_sub(1)?;
                    }
                    _ => {}
                }
                tags.pass(token.kind);
                if *brackets == 0 && token.kind == SyntaxKind::R_BRACE {
                    open.pop();
                }
                Some(token.end)
            }
        }
    }

    /// Reads the tag at byte `at` in the content of `element`, given by its start and its name: a start
    /// tag, or the closing tag of that element or of one around it. Any other closing tag is a mistake.
    fn read_tag<'a>(
        &mut self,
        p: &Parser<'a>,
        open: &mut Vec<Part<'a>>,
        element: (usize, &str),
        at: usize,
    ) -> Option<usize> {
        let Some(written) = p.closing_tag_at(at) else {
            if !p.rest_in_reach(at).starts_with('<') {
                return None;
            }
            return self.read_inner(p, open, at);
        };
        let (start, name) = element;
        let gt = token_at(p, Mode::Tag, at + "</".len() + written.len());
        if gt.kind != SyntaxKind::GT {
            return None;
        }
        if written == name {
            self.close(p, open, start, gt.end);
            return Some(gt.end);
        }
        // The `</p>` in `<p>a <b>c</p>` ends the `<b>` too. No tag closes an element around the code
        // that it stands in.
        let around = open
            .iter()
            .rposition(|part| !matches!(part, Part::Content { name, .. } if *name != written))?;
        let &Part::Content { start, .. } = &open[around] else {
            return None;
        };
        self.leave_open(p, open.drain(around + 1..));
        self.close(p, open, start, gt.end);
        Some(gt.end)
    }

    /// Goes past the element at byte `start`, inside the last of the `open` parts, when it was read
    /// before, and into its start tag otherwise. `None` for one known to have no end: what's around it
    /// has none either.
    fn read_inner<'a>(
        &self,
        p: &Parser<'a>,
        open: &mut Vec<Part<'a>>,
        start: usize,
    ) -> Option<usize> {
        match self.0.get(&p.code_from(start)) {
            Some(&known) => known,
            None => Some(open_tag(p, open, start)),
        }
    }

    /// Keeps that the elements among `parts` have no end.
    fn leave_open<'a>(&mut self, p: &Parser<'_>, parts: impl IntoIterator<Item = Part<'a>>) {
        for part in parts {
            if let Part::StartTag { start, .. } | Part::Content { start, .. } = part {
                self.0.insert(p.code_from(start), None);
            }
        }
    }

    /// Closes the last of the `open` parts, the element that starts at byte `start`, at byte `end`.
    fn close(&mut self, p: &Parser<'_>, open: &mut Vec<Part<'_>>, start: usize, end: usize) {
        open.pop();
        self.0.insert(p.code_from(start), Some(end));
    }
}

/// Goes into the start tag whose `<` is at byte `start`, and returns where its name ends. JSX's `<>`
/// has none.
fn open_tag<'a>(p: &Parser<'a>, open: &mut Vec<Part<'a>>, start: usize) -> usize {
    let from = start + "<".len();
    let name = p.tag_name_at(from);
    open.push(Part::StartTag { start, name });
    from + name.len()
}
