//! Changing an error that was recorded before, once what's read after it says the mistake more exactly.
//!
//! **It's found by its code and its text**, and never by its place alone: the errors of the blanks and the
//! comments before a token are recorded with the token's own, and before them.

use laros_base::TextRange;
use laros_diagnostics::{Code, Diagnostic, Edit, Message, messages::S020, words};

use crate::parser::{Checkpoint, Parser};

/// A recorded error, by where it stands in the list. Recording it or a search for it gives one, and it stays there:
/// the checkpoints around it count from its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) struct ErrorId(usize);

impl Parser<'_> {
    /// The error of `code` about the text at `range`, if one was recorded since `cp`.
    pub(in crate::parser) fn error_since(
        &self,
        cp: Checkpoint,
        code: Code,
        range: TextRange,
    ) -> Option<ErrorId> {
        let mut since = self.errors.list.iter().skip(cp.errors());
        let nth = since.position(|rec| rec.error.code() == code && rec.range == range)?;
        Some(ErrorId(cp.errors() + nth))
    }

    /// Records `error`, which the grammar found at `range`, for what's read after it to amend.
    pub(in crate::parser) fn record_to_amend(
        &mut self,
        error: Diagnostic,
        range: TextRange,
    ) -> ErrorId {
        let recorded = ErrorId(self.recorded_errors());
        self.record(error, range);
        recorded
    }

    /// Each error recorded after `error`, in the order found.
    pub(in crate::parser) fn errors_after(
        &self,
        error: ErrorId,
    ) -> impl Iterator<Item = &Diagnostic> {
        self.errors.list[error.0 + 1..].iter().map(|rec| &rec.error)
    }

    /// Has one that says `message` about the text in `range` stand in the place of `error`: for one said at
    /// a token, whose mistake takes in what follows it, or that the text read after it names more exactly.
    pub(in crate::parser) fn replace_error(
        &mut self,
        error: ErrorId,
        message: impl Into<Message>,
        range: TextRange,
    ) {
        let anchor = self.anchor(range);
        let recorded = &mut self.errors.list[error.0];
        recorded.range = range;
        recorded.error = Diagnostic::new(message, anchor);
    }

    /// Gives `error` the quick fix `edit`.
    pub(in crate::parser) fn fix_error(&mut self, error: ErrorId, edit: Edit) {
        self.errors.list[error.0].error.edit = Some(edit);
    }

    /// [`Self::replace_error`] by what the row of `word`, another language's, says for `place`.
    pub(in crate::parser) fn replace_with_word(
        &mut self,
        error: ErrorId,
        word: &str,
        place: words::Place,
        range: TextRange,
    ) {
        let anchor = self.anchor(range);
        let recorded = &mut self.errors.list[error.0];
        recorded.range = range;
        recorded.error = Diagnostic::of_known_word(word, place, anchor);
    }

    /// Gives `error` a safe quick fix, which writes each of the `changes`, in text order, in place of its
    /// range: for one whose text the code read after it says.
    pub(in crate::parser) fn give_edit(
        &mut self,
        error: ErrorId,
        changes: impl IntoIterator<Item = (TextRange, String)>,
    ) {
        let edit = self.edit_of(changes);
        self.errors.list[error.0].error.edit = Some(edit);
    }

    /// Has `error`, about what's missing at a text's start, say that all of the text at `range` doesn't belong
    /// there: what's missing follows it.
    pub(in crate::parser) fn replace_by_leftover(&mut self, error: ErrorId, range: TextRange) {
        let found = self.leftover_in_words(range);
        self.replace_error(error, S020::Leftover { found }, range);
        let removed = self.anchor(self.with_blanks_before(range));
        self.fix_error(error, Edit::unsafe_replace(removed, ""));
    }

    /// The error recorded last.
    pub(in crate::parser) fn last_error(&self) -> Option<ErrorId> {
        self.errors.list.len().checked_sub(1).map(ErrorId)
    }
}
