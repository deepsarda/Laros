//! A value or a type that's missing (`S065`), and the line below it that isn't it.

use laros_diagnostics::{NoteId, messages::S065};

use super::Parser;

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
        self.error_missing_here(S065 { sign: after, what });
    }

    /// Reports that `what` is missing after `after` at the end of the line above the cursor: what stands at
    /// the cursor is a line of its own, which may have mistakes of its own.
    pub(crate) fn error_missing_above(&mut self, after: &str, what: NoteId) {
        let place = self.place_of_missing();
        self.error_at(S065 { sign: after, what }, place);
    }
}
