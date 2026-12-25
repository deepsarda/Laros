//! A one-line string's hole whose `}` stands on a later line (Compiler → 10. The front end → The
//! parser → Recovery, rule 3): `"sum ${a +` above `b} items"`. The code in it should have been on
//! one line, which is the one mistake (`S046`), so the string goes on after the `}`.
//!
//! **The string's own quote tells that `}` from the one of a block around the string**: it stands
//! after the `}`, and with it taken, the quotes on the rest of the line pair up. Before that quote,
//! the string may open another hole that its line cuts, and with the string closed, the code goes on
//! of the hole around it, in `"a ${f("b ${c` above `d}")} e"`. So the text is read to the end of the
//! outermost string, once, and every close found is kept for the holes it closes.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize};
use crate::parser::Parser;
use crate::parser::ahead::{code_at, token_at};
use crate::parser::cursor::hole::find_unescaped;
use crate::parser::nesting::Nest;

/// What was found of the holes cut at their lines.
#[derive(Debug, Default)]
pub(super) struct LateHoles {
    /// Where the `}` of each stands, by where its code starts.
    closes: BTreeMap<usize, usize>,
    /// Where the last line ends whose holes nothing below closes. A line cuts only holes inside one
    /// another, and what the innermost needs, the others need too.
    none_from: Option<usize>,
}

/// A hole whose close is looked for.
#[derive(Debug, Clone, Copy)]
struct CutHole {
    /// Where its code starts.
    code: usize,
    /// How many braces are open in that code, where it's read on from.
    braces: usize,
}

/// How a string goes on after the `}` of one of its holes.
enum RestOfString {
    /// To its quote, which ends at this byte.
    Closed(usize),
    /// Into another hole that its line cuts, whose code starts at this byte.
    Cut(usize),
}

impl Parser<'_> {
    /// Where the `}` stands, on a line below, that closes the hole of a one-line string cut at its
    /// line, before the cursor, whose code starts at byte `code`.
    ///
    /// Nothing is found where the quote stands on the hole's own line, nor past a string left open:
    /// a line below that breaks the same way ends the search, so many of them cost one reading of
    /// the text.
    pub(crate) fn late_hole_close(&mut self, code: usize) -> Option<usize> {
        if let Some(&close) = self.late_holes.closes.get(&code) {
            return Some(close);
        }
        let line_end = self.end_of_line();
        if self.late_holes.none_from == Some(line_end) {
            return None;
        }
        let closes = self.with_whole_text(|p| p.find_late_closes(code, line_end));
        let Some(closes) = closes else {
            self.late_holes.none_from = Some(line_end);
            return None;
        };
        self.late_holes.closes.extend(closes);
        self.late_holes.closes.get(&code).copied()
    }

    /// The closes of the hole whose code starts at byte `code`, of the holes around it, and of those
    /// their strings open further on, each with where its hole's code starts: all of them, or none.
    fn find_late_closes(&mut self, code: usize, line_end: usize) -> Option<Vec<(usize, usize)>> {
        if find_unescaped(&self.text()[self.offset..line_end], "\"").is_some() {
            return None;
        }
        let mut around = self.cut_holes_around(code)?.into_iter();
        let mut hole = CutHole { code, braces: 0 };
        let mut closes = Vec::new();
        let text_end = self.text().len();
        let mut at = code;
        loop {
            let close = self.hole_close_after(at, hole.braces, text_end)?;
            if closes.is_empty() && close < line_end {
                return None;
            }
            closes.push((hole.code, close));
            match self.rest_of_string_after_hole(close + "}".len())? {
                RestOfString::Cut(code) => {
                    at = code;
                    hole = CutHole { code, braces: 0 };
                }
                RestOfString::Closed(end) => {
                    at = end;
                    match around.next() {
                        Some(outer) => hole = outer,
                        None => break,
                    }
                }
            }
        }
        self.quotes_pair_up_after(at).then_some(closes)
    }

    /// The holes around the one whose code starts at byte `code`, the innermost first. `None` where
    /// one isn't a one-line string's, where an element is open inside one, or where the hole is in
    /// text that's skipped, whose brackets aren't counted.
    fn cut_holes_around(&self, code: usize) -> Option<Vec<CutHole>> {
        if self.holes.is_empty() {
            return Some(Vec::new());
        }
        let mut opens = self.nest.iter().rev().peekable();
        let own = opens.next()?;
        if usize::from(own.at.end()) != code {
            return None;
        }
        let mut around = Vec::with_capacity(self.holes.len());
        for hole in self.holes.iter().rev() {
            if !hole.in_string {
                return None;
            }
            let mut braces = 0;
            for open in opens.by_ref() {
                if usize::from(open.at.end()) == hole.code {
                    break;
                }
                if open.nest == Nest::Element {
                    return None;
                }
                braces += usize::from(open.nest.close() == Some(SyntaxKind::R_BRACE));
            }
            around.push(CutHole {
                code: hole.code,
                braces,
            });
        }
        Some(around)
    }

    /// Where the `}` stands that closes a hole, whose code is read on from byte `at` with `braces`
    /// open in it. No token is read that starts at byte `end` or after it.
    fn hole_close_after(&self, mut at: usize, mut braces: usize, end: usize) -> Option<usize> {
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

    /// How the one-line string goes on whose text is read on from byte `at`: `None` when its line
    /// ends first.
    fn rest_of_string_after_hole(&self, mut at: usize) -> Option<RestOfString> {
        let line_end = self.line_end_from(at);
        loop {
            let token = token_at(self, Mode::StringSingle, at);
            at = match token.kind {
                SyntaxKind::EOF => return None,
                SyntaxKind::STRING_CLOSE => return Some(RestOfString::Closed(token.end)),
                SyntaxKind::DOLLAR_L_BRACE => {
                    let close = self.hole_close_after(token.end, 0, line_end);
                    let after = close.map(|close| close + "}".len());
                    match after
                        .or_else(|| self.end_of_hole_left_open(token.end, Mode::StringSingle))
                    {
                        Some(after) => after,
                        None => return Some(RestOfString::Cut(token.end)),
                    }
                }
                _ => token.end,
            };
        }
    }

    /// Whether no string is left open between byte `at`, in code, and the end of its line.
    fn quotes_pair_up_after(&self, mut at: usize) -> bool {
        let line_end = self.line_end_from(at);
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

    /// Where the line of byte `at` ends, before its line break.
    fn line_end_from(&self, at: usize) -> usize {
        let line = self.text()[at..].lines().next().unwrap_or_default();
        at + line.len()
    }

    /// Takes the text up to the `}` at byte `close`, which [`Self::late_hole_close`] found, as one
    /// error node with no error of its own: the hole's is the one. Leaves the cursor at the `}`. In
    /// a hole around that one, the line to read is the `}`'s from here on.
    pub(crate) fn skip_to_late_close(&mut self, close: usize) {
        if self.hole_end.is_some() {
            self.hole_end = Some(self.line_end_from(close));
            self.drop_lookahead();
        }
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
