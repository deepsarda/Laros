//! A hole left open in a text that goes on to its quote: `title="a @{x">`, `"hi @{name"` (Compiler →
//! 10. The front end → The parser → Recovery, rule 3).
//!
//! A hole that has its own `}` on its line is closed, whatever a quote in it looks like. One that has
//! none ends at the first quote right behind a finished value, where no string starts, or else at one
//! that nothing closes: that's the quote of the text around it. With neither, it ends with its line.

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::Parser;
use crate::parser::ahead::{is_left_open, token_before};
use crate::parser::cursor::hole::find_unescaped;
use crate::parser::markup::insertion_end;
use crate::parser::tag_starts::TagStarts;

/// How many bytes before its line's end a hole may start whose quote is looked for, so a line of many
/// holes isn't read to its end for each.
const FARTHEST: usize = 1000;

impl Parser<'_> {
    /// Where the one-line hole ends whose code starts at byte `code`, when it's left open and its text
    /// goes on to a quote on the line: before that quote. `None` for one that's closed, or that ends with
    /// its line. An element's text may hold any quote, so past one nothing is guessed.
    pub(in crate::parser) fn end_of_hole_left_open(&self, code: usize) -> Option<usize> {
        let line_end = self.end_of_line_at(code).min(self.text_end());
        if line_end > code + FARTHEST || insertion_end(self, code, line_end).is_some() {
            return None;
        }
        let mut tags = TagStarts::after(SyntaxKind::AT_BRACE);
        let mut at = code;
        loop {
            let token = token_before(self, Mode::Code, at, Some(line_end));
            if token.kind == SyntaxKind::EOF || tags.starts_with(self, token) {
                return None;
            }
            at = token.end;
            let written = &self.text()[token.start..token.end];
            let opens_string = match token.kind {
                SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN => true,
                SyntaxKind::BAD_STRING => is_left_open(written),
                _ => false,
            };
            if opens_string && !tags.at_value() {
                return Some(token.start);
            }
            if opens_string && token.kind == SyntaxKind::BAD_STRING {
                at = token.start + written.chars().next().map_or(1, char::len_utf8);
            } else if opens_string {
                let Some(close) = find_unescaped(&self.text()[at..line_end], written) else {
                    // Of three quotes, the first two are an empty string.
                    return Some(at - "\"".len());
                };
                at += close + written.len();
                tags.pass(SyntaxKind::STRING_CLOSE);
            } else if token.kind == SyntaxKind::TAGGED_STRING_NAME {
                tags.pass(SyntaxKind::NAME); // a value, whatever quote touches it
            } else {
                tags.pass_token(self, token);
            }
        }
    }
}
