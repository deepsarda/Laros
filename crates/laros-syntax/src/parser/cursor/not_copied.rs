//! What advice doesn't copy as it stands, of the code that it quotes (Compiler → 12. Diagnostics → How
//! a message's text is put together): a comment, a string in another language's quotes, a `===`, and what
//! the mistake around it has too much, or writes as Laros doesn't.
//!
//! Each is kept as its text is consumed, in text order. So the parts of some code are found by where it
//! stands, however many there are elsewhere.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Change, Code, Diagnostic, Place, words};

use crate::parser::words::row_of;
use crate::parser::{Checkpoint, LEFT_OUT, Parser};

/// A part of the code that advice doesn't copy as it stands.
#[derive(Debug)]
pub(in crate::parser) struct NotCopied {
    pub(in crate::parser) at: TextRange,
    /// What advice has in its place, if anything.
    pub(in crate::parser) instead: Option<String>,
    /// The text that the error is about which the code has no more then. `None` where nothing that Laros
    /// has says the same, so that the mistake stays one of the code around it.
    pub(super) mistake: Option<TextRange>,
}

impl NotCopied {
    /// Whether the code has the mistake at `at` no more, as advice writes it.
    pub(in crate::parser) fn is_about(&self, at: TextRange) -> bool {
        self.mistake == Some(at)
    }

    /// The token that `error` is about, as Laros writes it, where that's its one mistake: a string in
    /// other quotes, or an operator between two values that Laros spells otherwise, like `===`. `None` for
    /// any other mistake.
    pub(in crate::parser) fn token(error: &Diagnostic) -> Option<Self> {
        let is_operator = row_of(error).is_some_and(|row| row.place == words::Place::Between);
        let edit = error.edit.as_ref();
        let edit = edit.filter(|edit| edit.safe && (is_operator || error.code() == Code::S006))?;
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
        let at = at.direct_range()?;
        Some(Self {
            at,
            instead: Some(text.clone()),
            mistake: Some(at),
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
        self.write_form_in_advice(at, at, laros);
    }

    /// [`Self::write_in_advice`] for a mistake whose error is about `mistake`, the operator in `at`.
    pub(in crate::parser) fn write_form_in_advice(
        &mut self,
        at: TextRange,
        mistake: TextRange,
        laros: &str,
    ) {
        self.insert_not_copied(NotCopied {
            at,
            instead: (!laros.is_empty()).then(|| laros.to_owned()),
            mistake: Some(mistake),
        });
    }

    /// Has all advice write a `…` for the code at `at`, which was consumed, or for more of the code around it.
    /// Its own error says what it becomes, and code that left that out would do something else.
    pub(in crate::parser) fn write_gap_in_advice(&mut self, at: TextRange) {
        self.insert_not_copied(NotCopied {
            at,
            instead: Some(LEFT_OUT.to_owned()),
            mistake: None,
        });
    }

    /// Puts `part` before what's in it, which may be quoted alone.
    fn insert_not_copied(&mut self, part: NotCopied) {
        let inside = self.first_not_copied(part.at.start());
        self.consumed.not_copied.insert(inside, part);
    }

    /// Whether advice that shows the code in `range`, which was just read, would have a mistake of that
    /// code too. Of thousands of mistakes the last ones tell.
    ///
    /// The mark of such a mistake may start in front of the code, as the one over `async function` does,
    /// whose function starts at its own word. One that stands all around the code is about what's around it.
    pub(in crate::parser) fn has_mistake_in_advice(&self, range: TextRange) -> bool {
        /// More than the code has that a message shows.
        const MOST_LOOKED_AT: usize = 300;
        let written = self.not_copied_in(range);
        let is_of_the_code = |mistake: TextRange| {
            let overlaps = mistake.start() < range.end() && range.start() < mistake.end();
            range.contains_range(mistake) || overlaps && !mistake.contains_range(range)
        };
        self.last_mistakes(MOST_LOOKED_AT)
            .filter(|&mistake| is_of_the_code(mistake))
            .any(|mistake| !written.iter().any(|part| part.is_about(mistake)))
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
