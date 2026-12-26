//! A `)`, `]` or `}` that doesn't close the innermost bracket (Compiler → 10. The front end → The
//! parser → Recovery, rule 2). With no bracket of its own kind open around it, it's one of two
//! mistakes:
//!
//! - **One too many**, like the second `)` of `if (a)) { … }`. It's skipped, with one error, and
//!   the text after it is read as if it weren't there.
//! - **One typed in place of another**, like the `)` of `[1, 2)`. It closes the innermost bracket,
//!   with one error, and every production meets it as the close it was meant to be: at the cursor,
//!   it reads as one ([`Parser::nth`]).
//!
//! Which it is depends on whether the innermost bracket finds its own close further on: in
//! `[(1 + 2)), 3]` it does, so the second `)` is one too many.
//!
//! Where a bracket of its kind does wait further out, it closes that one, and what's open inside
//! lacks its close, as the `[` of `f([1, 2)`. **The line's closes, counted, tell the other two
//! mistakes**: `f([1, 2))` has one for each bracket open, so the first `)` was typed for the `]`, and
//! in `f([a)], b)`, one more than that, it's too many.

use laros_diagnostics::{Edit, messages::S144};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::Parser;
use crate::parser::ahead::Ahead;
use crate::parser::line_marks::LineMarks;
use crate::parser::nesting::{Nest, Open};

/// What was found of the closes that no bracket of their kind waits for.
#[derive(Debug, Default)]
pub(super) struct OddCloses {
    /// The last close asked about at the cursor.
    last: Option<Reading>,
    /// The last run of them counted.
    run: Option<OddRun>,
    /// The last line read for its brackets.
    line: LineBrackets,
    /// What that line was read from.
    marks: LineMarks,
}

/// What a close at the cursor reads as.
#[derive(Debug, Clone, Copy)]
struct Reading {
    /// Where the close starts, or the run of closes read alike: from the first through the last.
    from: usize,
    to: usize,
    /// How many openings were around it.
    depth: usize,
    kind: SyntaxKind,
    /// It's one too many, though a bracket around it waits for its kind.
    extra: bool,
}

/// Closes in a row at the cursor that close nothing. Up to 1,000 constructs end at one, and each
/// asks for the whole run. So does each close of the run, about those that are left of it.
#[derive(Debug, Clone, Copy)]
struct OddRun {
    around: RunAround,
    /// How many tokens had been read in front of it.
    token: usize,
    len: usize,
}

/// All that the length of a run depends on, besides where it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RunAround {
    /// Which of the [`CLOSES`] no bracket waits for.
    odd: [bool; CLOSES.len()],
    /// How the text is read there, and how far.
    mode: Mode,
    in_one_line_hole: bool,
    open_suspects: usize,
}

/// The openings of a line, from the first one read on.
#[derive(Debug, Default)]
struct LineBrackets {
    from: usize,
    to: usize,
    /// Where each one starts whose own close is on the line, sorted.
    closed: Vec<usize>,
    /// Where each close starts that was typed for the innermost bracket's, though one of its own
    /// kind waits for it further out, sorted.
    typed_for_another: Vec<usize>,
    /// Where each close starts that is one too many, though a bracket of its kind waits for it,
    /// sorted.
    extra: Vec<usize>,
}

/// Where a bracket opened before a line is to close, for a close of its kind on the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outside {
    /// On the line: what's below it isn't inside the bracket.
    EndsHere,
    /// Further down, so a close of its kind on the line stands for another bracket's.
    GoesOn,
    /// Further down, but a `}` always closes its block (Recovery, rule 2); or past the end of the
    /// hole that the line's code is in.
    OutOfReach,
}

/// What a line has for its brackets.
#[derive(Debug, Clone, Copy)]
enum Mark {
    /// An opening, by what closes it.
    Open(SyntaxKind),
    /// A close, with what tells what it closes.
    Close {
        kind: SyntaxKind,
        /// How many closes, from this one to the statement's end on the line, close nothing opened
        /// after it.
        left: usize,
        /// The kind of the next of those after this one.
        next: Option<SyntaxKind>,
    },
    /// A `;` in no braces, which ends a statement.
    Semi,
}

impl Mark {
    const fn close(kind: SyntaxKind) -> Self {
        Self::Close {
            kind,
            left: 0,
            next: None,
        }
    }
}

/// The tokens that close a bracket.
pub(super) const CLOSES: [SyntaxKind; 3] = [
    SyntaxKind::R_PAREN,
    SyntaxKind::R_BRACKET,
    SyntaxKind::R_BRACE,
];

/// Which of the [`CLOSES`] `close` is.
pub(super) const fn place(close: SyntaxKind) -> usize {
    match close {
        SyntaxKind::R_PAREN => 0,
        SyntaxKind::R_BRACKET => 1,
        _ => 2,
    }
}

/// Whether `kind` closes a bracket.
pub(super) const fn is_close(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE
    )
}

impl Parser<'_> {
    /// What the close of `kind` at the cursor reads as: itself, or the close of the innermost
    /// bracket, when it was typed in its place.
    pub(super) fn close_reads_as(&mut self, kind: SyntaxKind) -> SyntaxKind {
        let Some(open) = self.nest.last().copied() else {
            return kind;
        };
        let Some(own) = open.nest.close() else {
            return kind;
        };
        if own == kind || self.reads_closes_as_written {
            return kind;
        }
        let (at, depth) = (self.nth_offset(0), self.nest.len());
        if let Some(last) = self.odd_closes.last
            && last.depth == depth
            && last.from <= at
            && at <= last.to
        {
            return last.kind;
        }
        let mut reading = Reading {
            from: at,
            to: at,
            depth,
            kind,
            extra: false,
        };
        if self.closes_enclosing_bracket(kind) {
            self.count_closes(open, own, &mut reading);
        } else {
            self.read_odd_close(open, own, &mut reading);
        }
        self.odd_closes.last = Some(reading);
        reading.kind
    }

    /// Whether the close at the cursor is one too many, though a bracket around it waits for its
    /// kind.
    pub(super) fn at_extra_close(&mut self) -> bool {
        let kind = self.current();
        let (at, depth) = (self.current_token_start(), self.nest.len());
        is_close(kind)
            && self
                .odd_closes
                .last
                .is_some_and(|last| last.extra && last.depth == depth && last.from == at)
    }

    /// Decides whether the close at the cursor, for whose kind a bracket waits outside `open`, was
    /// typed for `own`, the close of `open`, or is one too many inside it.
    fn count_closes(&mut self, open: Open, own: SyntaxKind, reading: &mut Reading) {
        let opened_at = usize::from(open.at.start());
        if self.next_line(opened_at) != self.next_line(reading.from) {
            return;
        }
        let line = self.brackets_of_line(opened_at);
        if line.typed_for_another.binary_search(&reading.from).is_ok() {
            reading.kind = own;
        } else {
            reading.extra = line.extra.binary_search(&reading.from).is_ok();
        }
    }

    /// Decides whether the close at the cursor, which closes nothing, is one too many inside
    /// `open` or was typed for its close, `own`.
    fn read_odd_close(&mut self, open: Open, own: SyntaxKind, reading: &mut Reading) {
        let opened_at = usize::from(open.at.start());
        if open.nest == Nest::Block {
            if self.ends_block(opened_at, own, reading.from) {
                reading.kind = own;
            }
            return;
        }
        if self.next_line(opened_at) == self.next_line(reading.from) {
            if !self.closes_on_its_line(opened_at) {
                reading.kind = own;
            }
            return;
        }
        // Opened on an earlier line, so its own close is likely on a later one. What follows
        // the close tells: at its line's start, nothing but a bracket's close stands alone.
        let starts_line = self.nth_break_before(0);
        let run = self.odd_run_len();
        let (next, next_starts_line) = (self.nth(run), self.nth_break_before(run));
        let goes_on = next == own
            || (!starts_line
                && (own == SyntaxKind::R_BRACE
                    || next == SyntaxKind::COMMA
                    || continues_value(next, next_starts_line)));
        if goes_on {
            reading.to = self.nth_offset(run - 1);
        } else {
            reading.kind = own;
        }
    }

    /// Whether the close at the cursor, at byte `at`, was typed for the `}` of the block opened at
    /// `opened_at`. After a statement one too many is much the likelier slip, so the block must
    /// have nothing else to close it: it's all on one line, which the close ends, and no line below
    /// is indented as its own.
    fn ends_block(&mut self, opened_at: usize, own: SyntaxKind, at: usize) -> bool {
        self.next_line(opened_at) == self.next_line(at)
            && !self.in_one_line_hole()
            && !self.closes_on_its_line(opened_at)
            && self.nth(1) != own
            && (self.nth(1) == SyntaxKind::EOF || self.nth_break_before(1))
            && {
                let next = self.nth_offset(1);
                self.line_indent_width(next) <= self.line_indent_width(opened_at)
            }
    }

    /// How many closes stand in a row at the cursor that close nothing, the one there included.
    pub(super) fn odd_run_len(&mut self) -> usize {
        let odd = CLOSES.map(|kind| !self.closes_enclosing_bracket(kind));
        let token = self.checkpoint().tokens();
        let around = RunAround {
            odd,
            mode: self.mode(),
            in_one_line_hole: self.in_one_line_hole(),
            open_suspects: self.open_suspects,
        };
        if let Some(run) = self.odd_closes.run.filter(|run| run.around == around)
            && (run.token..run.token + run.len).contains(&token)
        {
            return run.token + run.len - token;
        }
        let mut len = 1;
        loop {
            let kind = self.nth(len);
            if !is_close(kind) || !odd[place(kind)] {
                break;
            }
            len += 1;
        }
        self.odd_closes.run = Some(OddRun { around, token, len });
        len
    }

    /// Whether the bracket opened at byte `opener` finds its own close on its line.
    fn closes_on_its_line(&mut self, opener: usize) -> bool {
        let line = self.brackets_of_line(opener);
        line.closed.binary_search(&opener).is_ok()
    }

    /// The brackets of the line of the one opened at byte `opener`.
    fn brackets_of_line(&mut self, opener: usize) -> &LineBrackets {
        let line = &self.odd_closes.line;
        if opener < line.from || opener >= line.to {
            self.odd_closes.line = self.pair_line_brackets(opener);
        }
        &self.odd_closes.line
    }

    /// Pairs the brackets of the line that holds `opener`, from the outermost one open around the
    /// cursor there on, so one reading answers for all of them. In a hole it's the hole's code: what
    /// goes on after its `}` is text.
    fn pair_line_brackets(&mut self, opener: usize) -> LineBrackets {
        let line = self.next_line(opener);
        let mut from = opener;
        let mut in_hole = false;
        for i in (0..self.nest.len()).rev() {
            let open = self.nest[i];
            let start = usize::from(open.at.start());
            if open.nest.close().is_none() || self.next_line(start) != line {
                break;
            }
            in_hole = start < opener && self.text()[start..].starts_with(['@', '$']);
            if in_hole {
                break;
            }
            from = from.min(start);
        }
        let line_end = self.line_starts.get(line).copied();
        let line_end = line_end.unwrap_or(self.text().len());
        let (marks, to) = self.marks_between(from, line_end, in_hole);
        let next = self.with_whole_text(|p| p.with_line_marks(|line, p| line.below(p)));
        let around = CLOSES.map(|close| self.waits_outside(from, close, next, in_hole));

        let mut read = LineBrackets {
            from,
            to,
            ..LineBrackets::default()
        };
        // The brackets open so far, by what closes each, and how many wait for each close.
        let mut open: Vec<(SyntaxKind, usize)> = Vec::new();
        let mut waiting = [0_usize; CLOSES.len()];
        for (mark, start) in marks {
            let (kind, left, next) = match mark {
                Mark::Open(close) => {
                    waiting[place(close)] += 1;
                    open.push((close, start));
                    continue;
                }
                Mark::Close { kind, left, next } => (kind, left, next),
                Mark::Semi => continue,
            };
            let Some(&(own, _)) = open.last() else {
                continue;
            };
            let here = waiting[place(kind)] > 0;
            let outside = around[place(kind)];
            // One that closes neither these nor a bracket around them is one too many.
            if !here && outside.is_none() {
                continue;
            }
            if own != kind && left > open.len() && next == Some(own) {
                read.extra.push(start);
                continue;
            }
            // One close for each bracket the line has to close: this one stands for the innermost's.
            let to_close = open.len() + usize::from(outside == Some(Outside::EndsHere));
            let may_stand = here || matches!(outside, Some(Outside::GoesOn | Outside::EndsHere));
            if own != kind && left == to_close && may_stand {
                read.typed_for_another.push(start);
                open.pop();
                waiting[place(own)] -= 1;
                continue;
            }
            while let Some((close, opened)) = open.pop() {
                waiting[place(close)] -= 1;
                if close == kind {
                    read.closed.push(opened);
                    break;
                }
            }
        }
        read.closed.sort_unstable();
        read
    }

    /// Where the innermost bracket opened before byte `from` that waits for `close` is to close, by
    /// the first token below the line, `next`. `None` when none waits for it.
    fn waits_outside(
        &mut self,
        from: usize,
        close: SyntaxKind,
        next: Ahead,
        in_hole: bool,
    ) -> Option<Outside> {
        let opened = |open: &Open| usize::from(open.at.start());
        let open = self
            .nest
            .iter()
            .rfind(|open| opened(open) < from && open.nest.close() == Some(close))
            .copied()?;
        if in_hole {
            return Some(Outside::OutOfReach);
        }
        let around = self.line_indent_width(opened(&open));
        let below = self.line_indent_width(next.start);
        let goes_on = next.kind != SyntaxKind::EOF
            && (below > around || (below == around && next.kind == close));
        Some(match open.nest {
            _ if !goes_on => Outside::EndsHere,
            Nest::Block => Outside::OutOfReach,
            _ => Outside::GoesOn,
        })
    }

    /// Asks `ask` of the brackets read of the line.
    fn with_line_marks<R>(&mut self, ask: impl FnOnce(&mut LineMarks, &Self) -> R) -> R {
        let mut marks = std::mem::take(&mut self.odd_closes.marks);
        let answer = ask(&mut marks, self);
        self.odd_closes.marks = marks;
        answer
    }

    /// The brackets of the code between bytes `from` and `to`, each with where it starts, and where
    /// the code ends: `in_hole`, that's at the hole's `}`, if it comes first.
    fn marks_between(
        &mut self,
        from: usize,
        to: usize,
        in_hole: bool,
    ) -> (Vec<(Mark, usize)>, usize) {
        let mut marks = Vec::new();
        let mut braces = 0_usize;
        let mut end = to;
        let mut read = |kind: SyntaxKind, start: usize| {
            if in_hole && braces == 0 && kind == SyntaxKind::R_BRACE {
                end = start;
                return false;
            }
            let mark = match kind {
                SyntaxKind::L_PAREN => Mark::Open(SyntaxKind::R_PAREN),
                SyntaxKind::L_BRACKET => Mark::Open(SyntaxKind::R_BRACKET),
                SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => {
                    braces += 1;
                    Mark::Open(SyntaxKind::R_BRACE)
                }
                SyntaxKind::R_BRACE => {
                    braces = braces.saturating_sub(1);
                    Mark::close(SyntaxKind::R_BRACE)
                }
                kind if is_close(kind) => Mark::close(kind),
                _ if braces == 0 => Mark::Semi,
                _ => return true,
            };
            marks.push((mark, start));
            true
        };
        self.with_line_marks(|line, p| {
            line.start_at(p, from, to);
            let mut n = 0;
            while line
                .get(p, n)
                .is_some_and(|(kind, start)| read(kind, start))
            {
                n += 1;
            }
        });
        // From the end back: the closes that nothing between them and what was read opens.
        let mut unpaired = Vec::new();
        for (mark, _) in marks.iter_mut().rev() {
            match mark {
                Mark::Open(_) => {
                    unpaired.pop();
                }
                Mark::Close { kind, left, next } => {
                    *next = unpaired.last().copied();
                    unpaired.push(*kind);
                    *left = unpaired.len();
                }
                Mark::Semi => unpaired.clear(),
            }
        }
        (marks, end)
    }

    /// Reports the close at the cursor when it reads as another one: it was typed in its place.
    pub(super) fn report_wrong_close(&mut self) {
        let (written, _, _) = self.raw_token(0);
        if !is_close(written) || self.close_reads_as(written) == written {
            return;
        }
        let Some(open) = self.nest.last().copied() else {
            return;
        };
        let at = self.current_range();
        let own = close_text(self.close_reads_as(written));
        let message = S144 {
            open: self.quote(open.at),
            right: own,
            wrong: self.quote(at),
            other: opener_text(written),
        };
        self.error_at(message, at);
        self.fix_last_error(Edit::unsafe_replace(self.anchor(at), own));
    }

    /// Skips the closes at the cursor that are one too many, as one error node with one error,
    /// when `goes_on` holds of the lookahead token after them: what the caller reads next stands
    /// there. Otherwise they're left for the production around it.
    pub(crate) fn skip_extra_closes(
        &mut self,
        goes_on: impl FnOnce(&mut Self, usize) -> bool,
    ) -> bool {
        if self.at_stray_close().is_none() {
            return false;
        }
        let run = self.odd_run_len();
        if !goes_on(self, run) {
            return false;
        }
        let err = self.start();
        self.report_stray_close();
        for _ in 0..run {
            self.bump();
        }
        err.complete(self, SyntaxKind::ERROR);
        true
    }

    /// Whether lookahead token `n` goes on with the value before the cursor: an operator, a
    /// member, a call or an index, or an assignment to it.
    pub(crate) fn continues_value_at(&mut self, n: usize) -> bool {
        let (kind, starts_line) = (self.nth(n), self.nth_break_before(n));
        continues_value(kind, starts_line)
    }
}

/// Whether a token of `kind` after a value goes on with it. At a line's start, only one that
/// starts nothing else does (Language specification → Lexical structure → Statements and line
/// breaks).
pub(super) const fn continues_value(kind: SyntaxKind, starts_line: bool) -> bool {
    match kind {
        SyntaxKind::DOT
        | SyntaxKind::QUESTION_DOT
        | SyntaxKind::PLUS
        | SyntaxKind::STAR
        | SyntaxKind::SLASH
        | SyntaxKind::PERCENT
        | SyntaxKind::EQ_EQ
        | SyntaxKind::BANG_EQ
        | SyntaxKind::LT_EQ
        | SyntaxKind::GT
        | SyntaxKind::AMP_AMP
        | SyntaxKind::PIPE_PIPE
        | SyntaxKind::QUESTION_QUESTION
        | SyntaxKind::PIPE
        | SyntaxKind::KW_IS
        | SyntaxKind::EQ
        | SyntaxKind::PLUS_EQ
        | SyntaxKind::MINUS_EQ
        | SyntaxKind::STAR_EQ
        | SyntaxKind::SLASH_EQ
        | SyntaxKind::PERCENT_EQ
        | SyntaxKind::REFUSED_ASSIGN
        | SyntaxKind::REFUSED_EQ_EQ_EQ
        | SyntaxKind::REFUSED_BANG_EQ_EQ
        | SyntaxKind::REFUSED_STAR_STAR
        | SyntaxKind::REFUSED_BIT_AND
        | SyntaxKind::REFUSED_BIT_XOR => true,
        SyntaxKind::MINUS
        | SyntaxKind::LT
        | SyntaxKind::L_PAREN
        | SyntaxKind::L_BRACKET
        | SyntaxKind::QUESTION => !starts_line,
        _ => false,
    }
}

/// How a `)`, `]` or `}` is written.
pub(crate) const fn close_text(close: SyntaxKind) -> &'static str {
    match close {
        SyntaxKind::R_PAREN => ")",
        SyntaxKind::R_BRACKET => "]",
        _ => "}",
    }
}

/// How the opening that `close` closes is written.
pub(super) const fn opener_text(close: SyntaxKind) -> &'static str {
    match close {
        SyntaxKind::R_PAREN => "(",
        SyntaxKind::R_BRACKET => "[",
        _ => "{",
    }
}
