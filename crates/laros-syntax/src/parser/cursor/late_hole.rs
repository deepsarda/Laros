//! A one-line string's hole whose `}` stands on a later line (Compiler → 10. The front end → The
//! parser → Recovery, rule 3): `"sum @{a +` above `b} items"`. The code in it should have been on
//! one line, which is the one mistake (`S046`), so the string goes on after the `}`.
//!
//! **The string's own quote tells that `}` from the one of a block around the string**: it stands
//! after the `}` on its line, and with it taken, the quotes on the rest of the line pair up.
//!
//! In the code of a hole nothing is looked for: only the outermost one may go on below its line.

use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize};
use crate::parser::Parser;
use crate::parser::ahead::{code_at, token_at};
use crate::parser::cursor::hole::find_unescaped;

/// What was found of the holes cut at their lines.
#[derive(Debug, Default)]
pub(super) struct LateHoles {
    /// Where the code of the hole starts whose `}` was found last, and where that stands.
    last: Option<(usize, usize)>,
    /// Where the last line ends whose holes nothing below closes.
    none_from: Option<usize>,
}

impl Parser<'_> {
    /// Where the `}` stands, on a line below, that closes the hole of a one-line string cut at its
    /// line, before the cursor, whose code starts at byte `code`.
    ///
    /// Nothing is found where the quote stands on the hole's own line, nor past a string left open:
    /// a line below that breaks the same way ends the search, so many of them cost one reading of
    /// the text.
    pub(crate) fn late_hole_close(&mut self, code: usize) -> Option<usize> {
        if self.in_one_line_hole() {
            return None;
        }
        if let Some((_, close)) = self.late_holes.last.filter(|&(hole, _)| hole == code) {
            return Some(close);
        }
        let line_end = self.end_of_line();
        if self.late_holes.none_from == Some(line_end) {
            return None;
        }
        let close = self.find_late_close(code, line_end);
        match close {
            Some(close) => self.late_holes.last = Some((code, close)),
            None => self.late_holes.none_from = Some(line_end),
        }
        close
    }

    fn find_late_close(&self, code: usize, line_end: usize) -> Option<usize> {
        if find_unescaped(&self.text()[self.offset..line_end], "\"").is_some() {
            return None;
        }
        let close = self.hole_close_after(code, self.text().len())?;
        if close < line_end {
            return None;
        }
        let string_end = self.end_of_string_after_hole(close + "}".len())?;
        self.quotes_pair_up_after(string_end).then_some(close)
    }

    /// Where the `}` stands that closes the hole whose code starts at byte `code`. No token is read that
    /// starts at byte `end` or after it.
    fn hole_close_after(&self, code: usize, end: usize) -> Option<usize> {
        let mut at = code;
        let mut braces = 0_usize;
        loop {
            let token = code_at(self, at);
            if token.start >= end {
                return None;
            }
            match token.kind {
                SyntaxKind::EOF | SyntaxKind::STRING_OPEN => return None,
                SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => braces += 1,
                SyntaxKind::R_BRACE if braces > 0 => braces -= 1,
                SyntaxKind::R_BRACE => return Some(token.start),
                _ => {}
            }
            at = token.end;
        }
    }

    /// Where the one-line string ends whose text is read on from byte `at`: `None` when its line ends
    /// first.
    fn end_of_string_after_hole(&self, mut at: usize) -> Option<usize> {
        let line_end = self.end_of_line_at(at);
        loop {
            let token = token_at(self, Mode::StringSingle, at);
            at = match token.kind {
                SyntaxKind::EOF => return None,
                SyntaxKind::STRING_CLOSE => return Some(token.end),
                SyntaxKind::AT_BRACE => {
                    let close = self.hole_close_after(token.end, line_end);
                    close
                        .map(|close| close + "}".len())
                        .or_else(|| self.end_of_hole_left_open(token.end))?
                }
                _ => token.end,
            };
        }
    }

    /// Whether no string is left open between byte `at`, in code, and the end of its line.
    fn quotes_pair_up_after(&self, mut at: usize) -> bool {
        let line_end = self.end_of_line_at(at);
        loop {
            let token = code_at(self, at);
            if token.kind == SyntaxKind::EOF || token.start >= line_end {
                return true;
            }
            if token.kind == SyntaxKind::STRING_OPEN {
                return false;
            }
            at = token.end;
        }
    }

    /// Takes the text up to the `}` at byte `close`, which [`Self::late_hole_close`] found, as one
    /// error node with no error of its own: the hole's is the one. Leaves the cursor at the `}`.
    pub(crate) fn skip_to_late_close(&mut self, close: usize) {
        let from = self.offset;
        let lines = self.start();
        self.switch_mode(Mode::Code);
        while self.current_token_start() < close {
            if matches!(
                self.current(),
                SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN
            ) {
                self.skip_construct();
            } else {
                self.bump();
            }
        }
        self.cover(range_usize(from, self.offset));
        lines.complete_unless_empty(self, SyntaxKind::ERROR);
    }
}
