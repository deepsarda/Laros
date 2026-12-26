//! The parser's one way to ask the table of words (Compiler → 12. Diagnostics; `docs/errors.md`, "One
//! lookup"). It asks where Laros's own grammar has just failed, and the row it gets has all that the error
//! says.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::words::{self, Place, QuickFix, RowId, WordRow};
use laros_diagnostics::{Code, Diagnostic, Edit};

use crate::parser::Parser;

impl Parser<'_> {
    /// Reports `word`, another language's, which stands at `at`, as its row for `place` says. Where the quick
    /// fix takes the word out, the blanks behind it and a `;` go too.
    pub(in crate::parser) fn error_of_word(&mut self, word: &str, place: Place, at: TextRange) {
        let mut error = Diagnostic::of_known_word(word, place, self.anchor(at));
        if row_of(&error).is_some_and(|row| row.quick_fix == QuickFix::Swap("")) {
            let wide = self.with_blanks_behind(at);
            let semi = self.text()[usize::from(wide.end())..].starts_with(';');
            let end = wide.end() + TextSize::from(u32::from(semi));
            let safe = error.edit.as_ref().is_some_and(|edit| edit.safe);
            let edit = self.edit_of([(TextRange::new(at.start(), end), String::new())]);
            error = error.with_edit(Edit { safe, ..edit });
        }
        self.record(error, at);
    }

    /// [`Self::error_of_word`] for `written`, which says what `word` does in the reader's own spelling:
    /// `swich` for `switch`.
    pub(in crate::parser) fn error_of_misspelled_word(
        &mut self,
        written: &str,
        word: &str,
        place: Place,
        at: TextRange,
    ) {
        let row = words::row(word, place).expect("each word that the parser knows has a row");
        let error = Diagnostic::of_word(row, written, self.anchor(at));
        self.record(error, at);
    }

    /// [`Self::error_of_word`] where what stands around the word tells what to write: the quick fix writes
    /// each of the `changes`, in text order, in place of its range.
    pub(in crate::parser) fn error_of_word_with_changes(
        &mut self,
        word: &str,
        place: Place,
        at: TextRange,
        changes: impl IntoIterator<Item = (TextRange, String)>,
    ) {
        let error = Diagnostic::of_known_word(word, place, self.anchor(at));
        let error = error.with_edit(self.edit_of(changes));
        self.record(error, at);
    }
}

/// The row that `error` prints. `None` for one that's about no word of another language.
pub(in crate::parser) fn row_of(error: &Diagnostic) -> Option<&'static WordRow> {
    error.message.row().map(RowId::row)
}

/// Whether `error` is about a statement of another language, or about a keyword that's misspelled, and not
/// about a sign or a word in a value.
pub(in crate::parser) fn is_of_statement(error: &Diagnostic) -> bool {
    match error.code() {
        Code::S189 => true,
        Code::S159 => row_of(error).is_none_or(|row| row.place == Place::Statement),
        _ => false,
    }
}
