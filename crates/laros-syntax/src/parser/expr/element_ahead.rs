//! Where an element ends that's read ahead of the cursor: in `c ?`, with `<p>a</p> :` on the line
//! below, only the `:` after the element tells that the `?` is JavaScript's
//! ([`ternary`](super::ternary)).
//!
//! Each part of the element is read in the mode the lexer needs there, with a loop and a stack, never
//! by recursing. One whose tags don't match, or that's left open, has no end: what it was meant to
//! be is the parser's to say, once it's read.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::{Mode, tag_name_len};
use crate::parser::ahead::{code_at, is_tag_after_lt, token_at};
use crate::parser::markup::is_void_element;
use crate::parser::{CodeFrom, Parser};

/// Where each element that was read ahead ends, by the code from its `<` on: `None` for one that
/// has no end there. An element inside another is kept too, so none is read again for a `?` inside it,
/// however deep they nest.
#[derive(Debug, Default)]
pub(super) struct ElementEnds(BTreeMap<CodeFrom, Option<usize>>);

/// What a reading is inside.
#[derive(Debug, Clone, Copy)]
enum Part<'a> {
    /// The start tag of the element `name`, whose `<` is at byte `start`.
    StartTag { start: usize, name: &'a str },
    /// A quoted value in a start tag.
    QuotedValue,
    /// The content of the element `name`, whose `<` is at byte `start`.
    Content { start: usize, name: &'a str },
    /// Code, `brackets` deep, after a token of kind `before`. It ends at the `}` that closes the
    /// last of its brackets: that of an `@{ }`, or of the block after an `@if (…)`.
    Code { brackets: usize, before: SyntaxKind },
}

impl Part<'_> {
    /// The code after an `@{`, or after JSX's `{`.
    const IN_BRACES: Self = Self::Code {
        brackets: 1,
        before: SyntaxKind::L_BRACE,
    };
    /// The code after an `@if`, an `@for`, an `@match` or an `@catch`, through its block. An `else`
    /// after that is read as text, and the elements in its block as any others.
    const AFTER_KEYWORD: Self = Self::Code {
        brackets: 0,
        before: SyntaxKind::AT_IF,
    };
}

impl ElementEnds {
    /// Where the element ends whose `<`, which [starts a tag](is_tag_after_lt), is at byte `start`.
    pub(super) fn end_of(&mut self, p: &Parser<'_>, start: usize) -> Option<usize> {
        if let Some(&end) = self.0.get(&p.code_from(start)) {
            return end;
        }
        let mut open = Vec::new();
        let mut at = open_tag(p, &mut open, start);
        while let Some(next) = self.read_on(p, &mut open, at) {
            at = next;
        }
        for part in open {
            if let Part::StartTag { start, .. } | Part::Content { start, .. } = part {
                self.0.insert(p.code_from(start), None);
            }
        }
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
        match *open.last()? {
            Part::StartTag { start, name } => {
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
                    SyntaxKind::AT_BRACE => open.push(Part::IN_BRACES),
                    _ => {}
                }
                Some(token.end)
            }
            Part::Content { start, name } => {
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
            Part::Code { brackets, before } => {
                let token = code_at(p, at);
                // On a new line one may start a statement, whatever stands above it.
                let can_be_tag = token.break_before || !before.can_end_statement();
                let mut left = brackets;
                match token.kind {
                    SyntaxKind::EOF => return None,
                    SyntaxKind::LT if can_be_tag && is_tag_after_lt(p, token.end) => {
                        // Another element may stand straight after this one, as after a `;`.
                        set_code(open, brackets, SyntaxKind::SEMI);
                        return Some(open_tag(p, open, token.start));
                    }
                    SyntaxKind::L_PAREN
                    | SyntaxKind::L_BRACKET
                    | SyntaxKind::L_BRACE
                    | SyntaxKind::AT_BRACE => left += 1,
                    SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                        left = left.checked_sub(1)?;
                    }
                    _ => {}
                }
                if left == 0 && token.kind == SyntaxKind::R_BRACE {
                    open.pop();
                } else {
                    set_code(open, left, token.kind);
                }
                Some(token.end)
            }
        }
    }

    /// Reads the tag at byte `at` in the content of `element`, given by its start and its name: that
    /// element's closing tag, or a start tag. Any other closing tag is a mistake.
    fn read_tag<'a>(
        &mut self,
        p: &Parser<'a>,
        open: &mut Vec<Part<'a>>,
        element: (usize, &str),
        at: usize,
    ) -> Option<usize> {
        let rest = &p.text_in_reach()[at..];
        let Some(close) = rest.strip_prefix("</") else {
            return rest.starts_with('<').then(|| open_tag(p, open, at));
        };
        let (start, name) = element;
        let written = &close[..tag_name_len(close, 0)];
        let gt = token_at(p, Mode::Tag, at + "</".len() + written.len());
        if written != name || gt.kind != SyntaxKind::GT {
            return None;
        }
        self.close(p, open, start, gt.end);
        Some(gt.end)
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
    let end = from + tag_name_len(p.text_in_reach(), from);
    let name = &p.text_in_reach()[from..end];
    open.push(Part::StartTag { start, name });
    end
}

/// Has the code that's read, the last of the `open` parts, go on `brackets` deep after a token of
/// kind `before`.
fn set_code(open: &mut Vec<Part<'_>>, brackets: usize, before: SyntaxKind) {
    open.pop();
    open.push(Part::Code { brackets, before });
}
