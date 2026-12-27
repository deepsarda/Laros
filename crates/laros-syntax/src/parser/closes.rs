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
//! **It's one too many if the innermost bracket's own close still follows on the line**: in
//! `[(1 + 2)), 3]` it does, so the second `)` is. That holds too where a bracket of its kind waits
//! further out, as in `f([g(a))])`. **But not if the closes after it all fit the brackets further out**:
//! in `f(() => { g(1 })`, the `)` is the one of `f(`. Then it closes the one that waits, and what's open
//! inside lacks its close, as the `(` of `g(` there, or the `[` of `f([1, 2)`.
//!
//! **Behind other code on its line, it's also one too many if the innermost bracket was opened on a line
//! above and its own close stands below, indented as that line is**: like the second `)` of `log(a))` in a
//! callback of several lines, whose `})` still follows.

use laros_diagnostics::messages::S144;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::nesting::{Nest, Open};

/// What was found of the closes that no bracket of their kind waits for.
#[derive(Debug, Default)]
pub(super) struct OddCloses {
    /// The last close asked about at the cursor.
    last: Option<Reading>,
    /// The last run of them counted.
    run: Option<OddRun>,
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
/// asks for the whole run.
#[derive(Debug, Clone, Copy)]
struct OddRun {
    from: RunStart,
    len: usize,
}

/// All that the length of a run depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RunStart {
    at: usize,
    /// Which of the [`CLOSES`] no bracket waits for.
    odd: [bool; CLOSES.len()],
    /// How the text is read there, and how far.
    mode: Mode,
    in_one_line_hole: bool,
    open_suspects: usize,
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
        let is_waited_for = self.closes_enclosing_bracket(kind);
        let on_its_line = self.next_line(open.at.start().into()) == self.next_line(at);
        let closes = if is_waited_for { kind } else { own };
        let is_extra = if on_its_line {
            self.is_one_too_many(own, closes)
        } else {
            is_waited_for && !self.nth_break_before(0) && self.closes_below(open, at)
        };
        if is_extra {
            reading.extra = is_waited_for;
        } else if !is_waited_for && open.nest != Nest::Block {
            // After a statement in a block, one too many is much the likelier slip.
            if on_its_line {
                reading.kind = own;
            } else {
                self.read_odd_close(own, &mut reading);
            }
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

    /// Whether the close at the cursor is one too many inside the innermost bracket, since `own`, the close
    /// of that one, still follows on the line. It isn't when the closes after the cursor's all fit the
    /// brackets in front of the one that this one would close, by its close `closes`, on that one's line.
    fn is_one_too_many(&mut self, own: SyntaxKind, closes: SyntaxKind) -> bool {
        let after = self.closes_after();
        // A `}` closes the block around the bracket.
        let ends_search = |close: &&SyntaxKind| **close == own || **close == SyntaxKind::R_BRACE;
        if after.iter().find(ends_search) != Some(&own) {
            return false;
        }
        let line_of = |open: &Open| self.next_line(open.at.start().into());
        let brackets = self.nest.iter().rev();
        let mut around = brackets.filter(|open| open.nest.close().is_some());
        let closed = around.find(|open| open.nest.close() == Some(closes));
        let line = closed.map(line_of);
        !after.iter().all(|&close| {
            around
                .next()
                .is_some_and(|open| open.nest.close() == Some(close) && Some(line_of(open)) == line)
        })
    }

    /// Whether the close of `open`, the innermost bracket, starts the first line below byte `at` that is
    /// indented no further than the bracket's own line, and is indented as that one is.
    fn closes_below(&mut self, open: Open, at: usize) -> bool {
        if let Some((line, closes)) = open.next_line_out
            && at < line
        {
            return closes;
        }
        let own_indent = self.line_indent_width(open.at.start().into());
        let mut line = self.next_line(at);
        let found = loop {
            let further_in = self.line_indents[line..].iter();
            line += further_in
                .take_while(|&&indent| indent > own_indent)
                .count();
            let start = self.line_starts.get(line).copied();
            // An empty line's is the one of a line below.
            let first = code_at(self, start.unwrap_or(self.text().len()));
            let indent = self.line_indent_width(first.start);
            if first.kind == SyntaxKind::EOF || indent <= own_indent {
                let closes = Some(first.kind) == open.nest.close() && indent == own_indent;
                break (first.start, closes);
            }
            line = self.next_line(first.start);
        };
        if let Some(open) = self.nest.last_mut() {
            open.next_line_out = Some(found);
        }
        found.1
    }

    /// The closes on the line of the one at the cursor, after it, whose bracket isn't opened after it.
    /// None for a line too long to tell.
    fn closes_after(&mut self) -> Vec<SyntaxKind> {
        /// More tokens than a line has that someone typed.
        const LONGEST: usize = 200;
        let mut at = self.current_range().end().into();
        let mut found = Vec::new();
        // What closes each bracket opened since, the innermost last.
        let mut waiting = Vec::new();
        for _ in 0..LONGEST {
            let token = code_at(self, at);
            if token.break_before || token.kind == SyntaxKind::EOF {
                return found;
            }
            match token.kind {
                SyntaxKind::L_PAREN => waiting.push(SyntaxKind::R_PAREN),
                SyntaxKind::L_BRACKET => waiting.push(SyntaxKind::R_BRACKET),
                SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => waiting.push(SyntaxKind::R_BRACE),
                close if is_close(close) => {
                    match waiting.iter().rposition(|&other| other == close) {
                        Some(opened) => waiting.truncate(opened),
                        None => found.push(close),
                    }
                }
                _ => {}
            }
            at = token.end;
        }
        Vec::new()
    }

    /// Decides whether the close at the cursor, which closes nothing, is one too many inside a bracket
    /// opened on an earlier line, or was typed for that one's close, `own`, which is likely on a later
    /// line. What follows the close tells: at its line's start, nothing but a bracket's close stands
    /// alone.
    fn read_odd_close(&mut self, own: SyntaxKind, reading: &mut Reading) {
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

    /// How many closes stand in a row at the cursor that close nothing, the one there included.
    fn odd_run_len(&mut self) -> usize {
        let odd = CLOSES.map(|kind| !self.closes_enclosing_bracket(kind));
        let from = RunStart {
            at: self.offset(),
            odd,
            mode: self.mode(),
            in_one_line_hole: self.in_one_line_hole(),
            open_suspects: self.open_suspects,
        };
        if let Some(run) = self.odd_closes.run.filter(|run| run.from == from) {
            return run.len;
        }
        let mut len = 1;
        loop {
            let kind = self.nth(len);
            if !is_close(kind) || !odd[place(kind)] {
                break;
            }
            len += 1;
        }
        self.odd_closes.run = Some(OddRun { from, len });
        len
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
        self.error_with_unsafe_fix(message, at, at, own);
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
        _ => kind.is_assign_op(),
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
