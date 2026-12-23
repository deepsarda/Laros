//! The brackets and `;`s of the code on one line, for what a close on it was meant to be
//! ([`Parser::close_reads_as`]).
//!
//! **No stretch of the line is read twice.** Of constructs open inside one another on a line, each
//! asks for the code from its own opening on, once what it holds has ended: the innermost first, and
//! up to 1,000 of them. So what was read is kept, and one further out reads only up to it.

use std::collections::VecDeque;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::closes::is_close;

/// The brackets and `;`s read of the line asked about last.
#[derive(Debug, Default)]
pub(super) struct LineMarks {
    /// Where the line ends, its line break included.
    line_end: usize,
    /// The kind of each and where it starts, in text order.
    marks: VecDeque<(SyntaxKind, usize)>,
    /// Which of them the code asked about starts with.
    first: usize,
    /// How far the line was read, and whether that's to its end.
    read_to: usize,
    is_whole: bool,
    /// The first token below the line, once asked for.
    below: Option<Ahead>,
}

impl LineMarks {
    /// Goes to the bracket that opens at byte `from`, on the line that ends at byte `line_end`.
    pub(super) fn start_at(&mut self, p: &Parser<'_>, from: usize, line_end: usize) {
        if self.line_end != line_end {
            *self = Self {
                line_end,
                ..Self::default()
            };
        }
        self.first = 0;
        match self.marks.binary_search_by_key(&from, |&(_, start)| start) {
            Ok(known) => self.first = known,
            Err(0) if !self.marks.is_empty() => self.read_up_to_known(p, from),
            Err(_) => self.read_afresh(from),
        }
    }

    /// Mark `n`, counted from the one gone to, if the line has so many.
    pub(super) fn get(&mut self, p: &Parser<'_>, n: usize) -> Option<(SyntaxKind, usize)> {
        while !self.is_whole && self.marks.len() <= self.first + n {
            let token = code_at(p, self.read_to);
            if token.kind == SyntaxKind::EOF || token.start >= self.line_end {
                self.is_whole = true;
            } else {
                self.read_to = token.end;
                self.marks.extend(mark(token));
            }
        }
        self.marks.get(self.first + n).copied()
    }

    /// The first token below the line.
    pub(super) fn below(&mut self, p: &Parser<'_>) -> Ahead {
        *self.below.get_or_insert_with(|| code_at(p, self.line_end))
    }

    /// Reads from byte `from`, before the marks known, up to the first of them.
    fn read_up_to_known(&mut self, p: &Parser<'_>, from: usize) {
        let known = self
            .marks
            .front()
            .map_or(self.line_end, |&(_, start)| start);
        let mut before = Vec::new();
        let mut at = from;
        loop {
            let token = code_at(p, at);
            if token.start == known {
                break;
            }
            if token.start > known || token.end > known {
                // The known ones were read inside a string, whose text is no code from out here.
                self.read_afresh(at);
                break;
            }
            at = token.end;
            before.extend(mark(token));
        }
        for mark in before.into_iter().rev() {
            self.marks.push_front(mark);
        }
    }

    /// Forgets the marks known, to read on from byte `from`.
    fn read_afresh(&mut self, from: usize) {
        self.marks.clear();
        self.read_to = from;
        self.is_whole = false;
    }
}

/// `token`, if it's a bracket or a `;`, with where it starts.
fn mark(token: Ahead) -> Option<(SyntaxKind, usize)> {
    let is_mark = is_close(token.kind)
        || matches!(
            token.kind,
            SyntaxKind::L_PAREN
                | SyntaxKind::L_BRACKET
                | SyntaxKind::L_BRACE
                | SyntaxKind::AT_BRACE
                | SyntaxKind::SEMI
        );
    is_mark.then_some((token.kind, token.start))
}
