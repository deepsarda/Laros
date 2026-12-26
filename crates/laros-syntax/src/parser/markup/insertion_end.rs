//! Where an `@{ }` of one line ends, read ahead of the cursor: a quoted value that spans lines is
//! told by what stands after the insertions in it (Language specification → Markup → Attributes). This is
//! the one search for it.
//!
//! **The code may hold elements, and their text is no code**: in `@{<b>5" // or so</b>}` the `"`
//! opens no string and the `//` starts no comment. So each stretch is read in the lexer's own mode
//! for it, as the parser reads it.
//!
//! **An element left open is no element here.** The parser ends one at the insertion's `}`, as in
//! `@{<b>5}`, so the line is read once more, with its tags as code.

use crate::SyntaxKind;
use crate::lexer::{Mode, ends_at_keyword, one_word_else_if};
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, is_left_open, is_tag_after_lt, token_before};
use crate::parser::markup::is_void_element;
use crate::parser::tag_starts::TagStarts;

/// What the reading is inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// Code, up to its `}`.
    Code,
    /// What stands before the `{` of a control block in content, `@if (…)`, that many `(` deep.
    Header { parens: usize },
    /// A string's text, by its lexer mode.
    Text(Mode),
    /// A start tag.
    Tag { is_void: bool },
    /// A quoted value in a tag.
    Value,
    /// An element's content.
    Content,
    /// The closing tag of the element whose content is around it.
    EndTag,
}

impl Part {
    const fn mode(self) -> Mode {
        match self {
            Self::Code | Self::Header { .. } => Mode::Code,
            Self::Text(mode) => mode,
            Self::Tag { .. } | Self::EndTag => Mode::Tag,
            Self::Value => Mode::AttrText,
            Self::Content => Mode::Content,
        }
    }
}

/// Where a reading is.
struct Reading {
    /// Whether a tag opens an element, whose text is no code.
    with_elements: bool,
    at: usize,
    /// What it's inside, innermost last. The insertion's own code is the first.
    parts: Vec<Part>,
    /// What the code read tells of a `<` that comes next.
    tags: TagStarts,
    /// Where the last element ended. A `<` right there starts another (Language specification →
    /// Markup → Modes → Where a tag can start, rule 1).
    element_end: usize,
}

/// Where the `@{ }` ends whose code starts at byte `code`, after its `}`, when that stands before
/// byte `line_end`, where its line ends or the text does that it's in. A hole in one of its strings is read as
/// it's written, from its `@{` to its own `}`: whether that one is left open is asked with this answer.
pub(in crate::parser) fn insertion_end(
    p: &Parser<'_>,
    code: usize,
    line_end: usize,
) -> Option<usize> {
    read(p, code, line_end, true).or_else(|| read(p, code, line_end, false))
}

fn read(p: &Parser<'_>, code: usize, line_end: usize, with_elements: bool) -> Option<usize> {
    let mut reading = Reading {
        with_elements,
        at: code,
        parts: vec![Part::Code],
        tags: TagStarts::after(SyntaxKind::AT_BRACE),
        element_end: code,
    };
    while let Some(&part) = reading.parts.last() {
        let token = token_before(p, part.mode(), reading.at, Some(line_end));
        // Content stops before each `<`.
        let at_tag = part == Part::Content && token.kind == SyntaxKind::EOF;
        if token.kind == SyntaxKind::EOF && !(at_tag && token.start < line_end) {
            return None;
        }
        reading.at = token.end;
        match part {
            Part::Code | Part::Header { .. } => reading.read_code(p, token),
            Part::Text(_) => match token.kind {
                SyntaxKind::AT_BRACE => reading.open_code(),
                SyntaxKind::STRING_CLOSE | SyntaxKind::MULTILINE_STRING_CLOSE => {
                    reading.close(SyntaxKind::STRING_CLOSE);
                }
                _ => {}
            },
            Part::Tag { is_void } => match token.kind {
                SyntaxKind::STRING_OPEN => reading.parts.push(Part::Value),
                SyntaxKind::AT_BRACE => reading.open_code(),
                SyntaxKind::GT if !is_void => {
                    reading.parts.pop();
                    reading.parts.push(Part::Content);
                }
                SyntaxKind::GT | SyntaxKind::SLASH_GT => reading.close_element(),
                _ => {}
            },
            Part::Value => match token.kind {
                SyntaxKind::AT_BRACE => reading.open_code(),
                SyntaxKind::STRING_CLOSE => reading.close(SyntaxKind::STRING_CLOSE),
                _ => {}
            },
            Part::Content if at_tag => reading.read_tag_start(p, token.start, line_end)?,
            Part::Content => match token.kind {
                SyntaxKind::AT_BRACE => reading.open_code(),
                SyntaxKind::AT_IF
                | SyntaxKind::AT_FOR
                | SyntaxKind::AT_MATCH
                | SyntaxKind::AT_CATCH => reading.parts.push(Part::Header { parens: 0 }),
                _ => {}
            },
            Part::EndTag => {
                if token.kind == SyntaxKind::GT {
                    reading.parts.pop();
                    reading.close_element();
                }
            }
        }
    }
    Some(reading.at)
}

impl Reading {
    fn open_code(&mut self) {
        self.parts.push(Part::Code);
        self.tags.pass(SyntaxKind::L_BRACE);
    }

    /// Leaves the innermost part. In the code around it, it's a value that ends with a `last`.
    fn close(&mut self, last: SyntaxKind) {
        self.parts.pop();
        self.tags.pass(last);
    }

    fn close_element(&mut self) {
        self.close(SyntaxKind::R_BRACE);
        self.element_end = self.at;
    }

    /// Goes on past `token`, of code.
    fn read_code(&mut self, p: &Parser<'_>, token: Ahead) {
        let starts_tag = token.kind == SyntaxKind::LT
            && self.with_elements
            && (self.tags.starts_tag(p, token.end)
                || (token.start == self.element_end && is_tag_after_lt(p, token.end)));
        self.tags.pass(token.kind);
        match token.kind {
            _ if starts_tag => self.open_tag(p),
            SyntaxKind::STRING_OPEN => self.parts.push(Part::Text(Mode::StringSingle)),
            SyntaxKind::MULTILINE_STRING_OPEN => self.parts.push(Part::Text(Mode::StringMulti)),
            // The rest of the line is no string's, which has its error.
            SyntaxKind::BAD_STRING if is_left_open(&p.text()[token.start..token.end]) => {
                let quote = p.text()[token.start..].chars().next();
                self.at = token.start + quote.map_or(1, char::len_utf8);
            }
            SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => {
                // The block of a control statement in content is its last part.
                if self.parts.last() == Some(&Part::Header { parens: 0 }) {
                    self.parts.pop();
                }
                self.open_code();
            }
            SyntaxKind::R_BRACE => {
                self.close(SyntaxKind::R_BRACE);
                let goes_on = self.parts.last() == Some(&Part::Content);
                if goes_on && starts_else_branch(p.text()[self.at..].trim_start()) {
                    self.parts.push(Part::Header { parens: 0 });
                }
            }
            SyntaxKind::L_PAREN | SyntaxKind::R_PAREN => {
                if let Some(Part::Header { parens }) = self.parts.last_mut() {
                    *parens = if token.kind == SyntaxKind::L_PAREN {
                        *parens + 1
                    } else {
                        parens.saturating_sub(1)
                    };
                }
            }
            _ => {}
        }
    }

    /// Goes on past the `<` and the name of a start tag.
    fn open_tag(&mut self, p: &Parser<'_>) {
        let name = p.tag_name_at(self.at);
        self.parts.push(Part::Tag {
            is_void: is_void_element(name),
        });
        self.at += name.len();
    }

    /// Goes on past the `<` or the `</` at byte `at` of content.
    fn read_tag_start(&mut self, p: &Parser<'_>, at: usize, line_end: usize) -> Option<()> {
        let token = token_before(p, Mode::Tag, at, Some(line_end));
        self.at = token.end;
        match token.kind {
            SyntaxKind::LT => self.open_tag(p),
            SyntaxKind::LT_SLASH => self.parts.push(Part::EndTag),
            SyntaxKind::EOF => return None,
            _ => {}
        }
        Some(())
    }
}

/// Whether `text` starts with an `else` and what goes on after one: its block, or an `if`. The
/// `elseif (b) {` of another language is one too.
fn starts_else_branch(text: &str) -> bool {
    let is_own = text.strip_prefix("else").is_some_and(|after| {
        let branch = after.trim_start();
        let nested = branch.strip_prefix("if").is_some_and(ends_at_keyword);
        branch.starts_with('{') || (nested && branch.len() < after.len())
    });
    is_own || one_word_else_if(text).is_some()
}
