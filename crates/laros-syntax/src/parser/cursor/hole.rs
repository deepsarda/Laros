//! One-line holes: a string's `${ }`, in both kinds of string, and the `@{ }` of a quoted
//! attribute value. The code in one sits on one line (Language specification → Lexical structure →
//! Literals → Strings; Compiler → 10. The front end → The parser → Recovery, rule 3).
//!
//! **While the cursor is in a hole, the lexer reads the hole's line and no more.** So every
//! production meets the line's end as it meets the end of the file, however deep in the hole it
//! stands and however far it looks ahead: a header, a bracket, an operator, an element. None of
//! them checks for the line itself.
//!
//! **What the code lacks where its line ends is the hole's mistake, said once at its opening**
//! (`S046`): the value after a `+`, a header's `(`, a bracket's close or an element's closing tag
//! may well stand on the next line, so "missing" and "never closed" would be wrong of them. A
//! hole whose code had another error before its line ended has had its one error.

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{Code, Diagnostic};

use crate::SyntaxKind;
use crate::lexer::{Lexed, Mode, lex, ts};
use crate::parser::event::Event;
use crate::parser::{Checkpoint, Parser};

/// How a hole ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HoleEnd {
    /// At its `}`.
    Closed,
    /// With its line, before its `}`.
    CutAtLine,
    /// Before its `}` for another reason: the file ended, or a closing tag, which only the
    /// markup around the hole can hold, stands in its code.
    Open,
}

/// Where the text the cursor could read ended before it entered a hole.
#[derive(Debug, Clone, Copy)]
#[must_use = "leaving the hole gives it back"]
pub(crate) struct OuterEnd(Option<usize>);

/// A one-line hole open around the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct OpenHole {
    /// Where its code starts.
    pub(super) code: usize,
    /// It's a one-line string's, read by the grammar: not an attribute's `@{ }`, a hole of a
    /// `"""` string, or one in text that's skipped.
    pub(super) in_string: bool,
}

/// The next token of a hole's `line`, the text up to the line's end. A comment left open there
/// spans the line break, or the end of the file, and a comment that spans lines counts as a line
/// break (Language specification → Lexical structure → Comments, rule 1): the code ends before
/// it, and it's no unclosed comment of the file.
pub(super) fn lex_in_hole(file: &FilePath, mode: Mode, line: &str, start: usize) -> Lexed {
    let left_open = |error: &Diagnostic| matches!(error.code, Code::S004 | Code::S041);
    let mut lexed = lex(file, mode, line, ts(start));
    if lexed.errors.iter().any(left_open) {
        debug_assert_eq!(
            lexed.token.kind,
            SyntaxKind::EOF,
            "a comment left open runs to the end of the text"
        );
        lexed.trivia.pop();
        lexed.errors.retain(|error| !left_open(error));
    }
    lexed
}

/// Where `quote` first stands in `text` with no `\` before it.
pub(super) fn find_unescaped(text: &str, quote: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(at) = text[from..].find(['\\', '"']).map(|at| from + at) {
        if text[at..].starts_with(quote) {
            return Some(at);
        }
        // Past the quote mark, or the `\` and the character it escapes.
        let escaped = text[at..].starts_with('\\');
        let rest = &text[at + 1..];
        let next = rest.chars().next().filter(|_| escaped);
        from = at + 1 + next.map_or(0, char::len_utf8);
    }
    None
}

impl Parser<'_> {
    /// Reads the code of a one-line hole with `code`, from after its opening token.
    pub(crate) fn one_line_hole<R>(&mut self, code: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.enter_hole();
        let result = code(self);
        self.leave_hole(outer);
        result
    }

    /// [`Self::one_line_hole`] of a one-line string, whose `}` may stand on a later line
    /// ([`Self::late_hole_close`]).
    pub(crate) fn string_hole<R>(&mut self, code: impl FnOnce(&mut Self) -> R) -> R {
        self.one_line_hole(|p| {
            if let Some(hole) = p.holes.last_mut() {
                hole.in_string = true;
            }
            code(p)
        })
    }

    /// Enters a one-line hole, whose opening token was just read: the text ends with its line.
    pub(crate) fn enter_hole(&mut self) -> OuterEnd {
        self.holes.push(OpenHole {
            code: self.offset,
            in_string: false,
        });
        let outer = self.hole_end;
        if outer.is_none() {
            self.hole_end = Some(self.end_of_line());
            self.drop_lookahead();
        }
        OuterEnd(outer)
    }

    /// Leaves a hole, giving back the text around it. When that's another hole, its line is the one
    /// the cursor came to: a string inside it may have gone on below
    /// ([`Self::skip_to_late_close`]).
    pub(crate) fn leave_hole(&mut self, outer: OuterEnd) {
        self.holes.pop();
        if outer.0.is_none() && self.hole_end.is_some() {
            self.hole_end = None;
            self.drop_lookahead();
        }
    }

    /// Whether the cursor is in a one-line hole.
    pub(crate) const fn in_one_line_hole(&self) -> bool {
        self.hole_end.is_some()
    }

    /// Whether the line of the hole around the cursor ends at the cursor.
    pub(crate) fn at_hole_end(&mut self) -> bool {
        self.hole_end.is_some() && self.raw_token(0).0 == SyntaxKind::EOF
    }

    /// Whether what the cursor stands in, left open, ends only because its hole's line does.
    /// It's a mistake found, and the hole reports it ([`Self::report_cut_hole`]).
    pub(crate) fn ends_with_its_hole(&mut self) -> bool {
        let ends = self.at_hole_end();
        if ends {
            self.count_mistake();
        }
        ends
    }

    /// Reports the hole opened at `open` as not closed on its line, unless something in it, since
    /// `before`, had an error already: one mistake, one message. An error that's dropped with the
    /// text it's in, which was skipped, is none.
    pub(crate) fn report_cut_hole(&mut self, open: TextRange, before: Checkpoint) {
        // What follows the hole's line is no code of the hole's, so a comment left open in the hole
        // doesn't take it.
        if self.hole_end.is_none() && self.text()[self.end_of_line()..].trim_start().is_empty() {
            self.note_text_end_inside_opening();
        }
        if !self.reports_error_since(before, open.start()) {
            self.error_at(Code::S046, open, [self.quote(open)]);
        }
    }

    /// Goes on, after a hole cut at its line, with the string or the quoted value around it:
    /// takes the text up to its `quote` or to the line's end, whichever comes first, as one token
    /// of `kind`. Returns whether the quote is there.
    ///
    /// The hole's code read all of the line it could, so only spaces and a comment that runs to
    /// the line's end are left, and a `${` in that comment opens nothing. The quote is no part of
    /// the comment: in `"${a // b}"` it closes the string, which is what its writer meant. In a
    /// string, one after a `\` is text, as everywhere else in it.
    pub(crate) fn bump_text_after_cut_hole(&mut self, kind: SyntaxKind, quote: &str) -> bool {
        let (start, line_end) = (self.offset, self.end_of_line());
        let rest = &self.text()[start..line_end];
        let quote_at = if kind == SyntaxKind::STRING_TEXT {
            find_unescaped(rest, quote)
        } else {
            rest.find(quote)
        };
        self.bump_text_to(kind, start + quote_at.unwrap_or(rest.len()));
        quote_at.is_some()
    }

    /// Takes the text from the cursor to byte `end`, if there is any, as one token of `kind`,
    /// whatever the lexer would make of it. It isn't asked: a mode of text reads on to its line's
    /// end, which would be read again for each value on it that has no quotes.
    pub(crate) fn bump_text_to(&mut self, kind: SyntaxKind, end: usize) {
        let start = self.offset;
        if start < end {
            self.events.push(Event::Token {
                kind,
                len: ts(end - start),
            });
            self.last_token_can_end_stmt = kind.can_end_statement();
            self.consumed.push(start, end);
            self.set_offset(end);
        }
    }
}
