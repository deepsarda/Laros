//! What advice doesn't copy as it stands, of the code that it quotes (Compiler → 12. Diagnostics → How
//! a message's text is put together): a comment, a string in another language's quotes, a `===`, and what
//! the mistake around it has too much, or writes as Laros doesn't.
//!
//! Each is kept as its text is consumed, in text order. So the parts of some code are found by where it
//! stands, however many there are elsewhere.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Change, Code, Diagnostic, Place};

use crate::parser::{Checkpoint, Parser};

/// A part of the code that advice doesn't copy as it stands.
#[derive(Debug)]
pub(in crate::parser) struct NotCopied {
    pub(in crate::parser) at: TextRange,
    /// What advice has in its place, if anything.
    pub(in crate::parser) instead: Option<String>,
}

impl NotCopied {
    /// The token that `error` is about, as Laros writes it, where that's its one mistake: a string in
    /// other quotes, or a `===`. `None` for any other mistake.
    pub(in crate::parser) fn token(error: &Diagnostic) -> Option<Self> {
        let is_other_spelling = matches!(error.code, Code::S006 | Code::S014);
        let edit = error.edit.as_ref().filter(|_| is_other_spelling)?;
        let [
            Change::Text {
                at,
                place: Place::Replace,
                text,
            },
        ] = &*edit.changes
        else {
            return None;
        };
        Some(Self {
            at: at.direct_range()?,
            instead: Some(text.clone()),
        })
    }
}

impl Parser<'_> {
    /// Records `error`, which the lexer found in what's consumed now: a token that starts at byte `token`,
    /// or the blanks before it.
    pub(super) fn record_token_error(&mut self, error: Diagnostic, token: usize) {
        self.consumed.not_copied.extend(NotCopied::token(&error));
        self.errors.push_from_token(error, token);
    }

    /// Leaves out of all advice what was consumed since `cp`: code that a mistake has too much, and
    /// that no advice may tell to write again.
    pub(in crate::parser) fn leave_out_of_advice(&mut self, cp: Checkpoint) {
        if let Some(at) = self.span_since(cp) {
            self.write_in_advice(at, "");
        }
    }

    /// Has all advice write `laros`, or nothing where that's empty, for the code at `at`, which was
    /// consumed: another language's, that a mistake of its own is about.
    pub(in crate::parser) fn write_in_advice(&mut self, at: TextRange, laros: &str) {
        // What's in it may be quoted alone.
        let inside = self.first_not_copied(at.start());
        let instead = (!laros.is_empty()).then(|| laros.to_owned());
        let part = NotCopied { at, instead };
        self.consumed.not_copied.insert(inside, part);
    }

    /// The parts of the code in `range` that advice doesn't copy, in text order. What stands in one of
    /// them follows it. The text of `range` was consumed.
    pub(in crate::parser) fn not_copied_in(&self, range: TextRange) -> &[NotCopied] {
        let [start, end] = [range.start(), range.end()].map(|at| self.first_not_copied(at));
        &self.consumed.not_copied[start..end]
    }

    /// The place of the first of these parts that starts at byte `at` or after it.
    fn first_not_copied(&self, at: TextSize) -> usize {
        let parts = &self.consumed.not_copied;
        parts.partition_point(|part| part.at.start() < at)
    }
}
