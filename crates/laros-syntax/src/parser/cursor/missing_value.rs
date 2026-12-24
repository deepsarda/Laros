//! A value or a type that's missing (`S065`), and the operator before it that may be the mistake already
//! (Compiler → 10. The front end → The parser → Recovery, rule 1).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use super::Parser;
use crate::parser::note;

/// `S065`'s arguments: what the missing thing comes after, and what it is, like a value or a type.
pub(crate) fn missing_after(after: &str, what: NoteId) -> [Arg; 2] {
    [Arg::Text(after.into()), note(what)]
}

impl Parser<'_> {
    /// Records that the token consumed last ends an operator Laros has none of, like `===`, `and` or
    /// `??=`, which has its own error.
    pub(crate) fn note_refused_operator(&mut self) {
        self.errors.refused_operator = Some(self.consumed.count());
    }

    /// Whether the token consumed last ends an [operator Laros has none
    /// of](Self::note_refused_operator): what's missing after it is part of its mistake.
    pub(crate) fn after_refused_operator(&self) -> bool {
        self.errors.refused_operator == Some(self.consumed.count())
    }

    /// Records that the line at the cursor is one of its own: the one above lacks what it needs, and
    /// this isn't it.
    pub(crate) fn note_own_line(&mut self) {
        self.own_line = Some(self.offset);
    }

    /// Whether the line at the cursor was told to be [one of its own](Self::note_own_line), so nothing
    /// in it goes on with the line above, a `-` neither.
    pub(crate) fn at_own_line(&self) -> bool {
        self.own_line == Some(self.offset)
    }

    /// Reports at `range` that the value after `after` is missing.
    pub(crate) fn error_missing_value(&mut self, range: TextRange, after: &str) {
        self.error_missing(range, after, NoteId::MissingValue);
    }

    /// Reports at `range` that the type after `after` is missing.
    pub(crate) fn error_missing_type(&mut self, range: TextRange, after: &str) {
        self.error_missing(range, after, NoteId::MissingType);
    }

    /// Reports at `range` that the duration after `after` is missing.
    pub(crate) fn error_missing_duration(&mut self, range: TextRange, after: &str) {
        self.error_missing(range, after, NoteId::MissingDuration);
    }

    /// Reports at `range` that `what` is missing after `after`.
    ///
    /// Straight after an operator Laros has none of it's found and not recorded, and it stands for
    /// whatever else is wrong with the token there, as the error would: writing Laros's operator is
    /// the first thing to do, whatever follows.
    fn error_missing(&mut self, range: TextRange, after: &str, what: NoteId) {
        if self.after_refused_operator() {
            self.find_at_token(range);
        } else {
            self.error_at(Code::S065, range, missing_after(after, what));
        }
    }
}
