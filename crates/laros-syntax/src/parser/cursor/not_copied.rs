//! What advice doesn't copy as it stands, of the code that it quotes (Compiler → 12. Diagnostics → How
//! a message's text is put together): a comment, a string in another language's quotes, and what the
//! mistake around it has too much.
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
    /// The string that `error` is about, as Laros writes it, where that's its one mistake: other quotes,
    /// which have this error of their own. `None` for any other mistake.
    pub(in crate::parser) fn string(error: &Diagnostic) -> Option<Self> {
        let edit = error.edit.as_ref().filter(|_| error.code == Code::S006)?;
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
    /// Records `error`, which the lexer found in what's consumed now.
    pub(super) fn record_token_error(&mut self, error: Diagnostic) {
        self.consumed.not_copied.extend(NotCopied::string(&error));
        self.errors.push_from_token(error);
    }

    /// Leaves out of all advice what was consumed since `cp`: code that a mistake has too much, and
    /// that no advice may tell to write again.
    pub(in crate::parser) fn leave_out_of_advice(&mut self, cp: Checkpoint) {
        if let Some(at) = self.span_since(cp) {
            // What's in it may be quoted alone.
            let inside = self.first_not_copied(at.start());
            let instead = None;
            let part = NotCopied { at, instead };
            self.consumed.not_copied.insert(inside, part);
        }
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
