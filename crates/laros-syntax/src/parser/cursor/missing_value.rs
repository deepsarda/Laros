//! A value or a type that's missing (`S065`), and the line below it that isn't it.

use laros_diagnostics::{Arg, Code, NoteId};

use super::Parser;
use crate::parser::note;

/// `S065`'s arguments: what the missing thing comes after, and what it is, like a value or a type.
pub(crate) fn missing_after(after: &str, what: NoteId) -> [Arg; 2] {
    [Arg::Text(after.into()), note(what)]
}

impl Parser<'_> {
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

    /// Reports that `what` is missing at the cursor, after `after`.
    pub(crate) fn error_missing(&mut self, after: &str, what: NoteId) {
        self.error_missing_here(Code::S065, missing_after(after, what));
    }

    /// Reports that `what` is missing after `after` at the end of the line above the cursor: what stands at
    /// the cursor is a line of its own, which may have mistakes of its own.
    pub(crate) fn error_missing_above(&mut self, after: &str, what: NoteId) {
        let place = self.place_of_missing();
        self.error_at(Code::S065, place, missing_after(after, what));
    }
}
