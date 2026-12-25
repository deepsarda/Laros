//! What the grammar expects at the cursor and doesn't find (`S020`): it's missing, or another thing stands
//! in its place (docs/errors.md → What an error looks like).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::closes::is_close;
use crate::parser::cursor::error_args::{expected_found, is_junk, is_word_or_value, note, token};

impl Parser<'_> {
    /// Records that something is missing at the cursor, in its [place](Self::place_of_missing).
    pub(crate) fn error_missing_here(&mut self, code: Code, args: impl Into<Box<[Arg]>>) {
        let (token, place) = (self.current_range(), self.place_of_missing());
        self.error_said_at(code, token, place, args);
    }

    /// Where something is that's missing at the cursor: straight behind the token before it (docs/errors.md
    /// → What an error looks like). The next one may stand on another line, and is right.
    pub(crate) fn place_of_missing(&mut self) -> TextRange {
        let before = self.last_token_range();
        before.map_or_else(
            || TextRange::empty(self.current_range().start()),
            |before| TextRange::empty(before.end()),
        )
    }

    /// [`Self::error_expected_here`], unless a `)`, `]` or `}` stands at the cursor that closes nothing:
    /// that one mistake is reported as itself.
    pub(crate) fn error_expected(&mut self, expected: Arg) {
        if !self.report_stray_close() {
            self.error_expected_here(expected);
        }
    }

    /// Records that an item of a list starts at the cursor, whatever ended the one before it.
    pub(crate) fn note_item_start(&mut self) {
        self.item_start = Some(self.offset);
    }

    /// Whether an item starts at the cursor, and what stands there is none, like the `...` on a line of
    /// its own among a record's fields: nothing lacks anything before it. A word or an `@` on a new line may
    /// be right, and start what comes after a list that isn't closed.
    fn at_no_item(&mut self) -> bool {
        let current = self.current();
        let may_be_right = is_word_or_value(current) || current == SyntaxKind::AT;
        self.item_start == Some(self.offset)
            && !is_close(current)
            && !self.at_text_end()
            && !(self.current_break_before() && may_be_right)
    }

    /// Reports `S020`, "expected `expected`, found …", where it's [missing](Self::error_missing_here). What
    /// stands in its place is what's wrong, and marked itself: an operator between two values, or a word,
    /// a value or a `...` where another one goes, on the line, and what's no item where one starts.
    pub(crate) fn error_expected_here(&mut self, expected: Arg) {
        let current = self.current();
        let is_sign = matches!(
            expected,
            Arg::Note(NoteId::Quoted | NoteId::EitherQuoted, _)
        );
        let stands_for_it = if is_sign {
            matches!(
                current,
                SyntaxKind::EQ | SyntaxKind::COLON | SyntaxKind::FAT_ARROW
            )
        } else {
            is_word_or_value(current) || current == SyntaxKind::PLACEHOLDER
        };
        let is_wrong = !self.current_break_before() && (is_junk(current) || stands_for_it);
        if is_wrong || self.at_no_item() {
            self.error_in_place_of(expected);
        } else {
            self.error_missing_expected(expected);
        }
    }

    /// [`Self::error_expected_here`] for what's missing whatever stands at the cursor, which is right.
    pub(crate) fn error_missing_expected(&mut self, expected: Arg) {
        let found = if self.current_break_before() && !self.at_text_end() {
            note(NoteId::ALineBreak)
        } else {
            self.found()
        };
        self.error_missing_here(Code::S020, expected_found(expected, found, false));
    }

    /// Reports `S020`, "expected `expected`, found …", at the current token: that one is wrong, wherever it
    /// stands. For an item of a list on lines, which is no end of what stands before it. A `)`, `]` or `}`
    /// that closes nothing is reported as itself here too.
    pub(crate) fn error_in_place_of(&mut self, expected: Arg) {
        if self.report_stray_close() {
            return;
        }
        let found = self.found();
        let junk = is_junk(self.current());
        self.error_here(Code::S020, expected_found(expected, found, junk));
    }

    /// Eats a token of `kind`, or reports it missing: `S020`, "expected `text`".
    pub(crate) fn expect(&mut self, kind: SyntaxKind, text: &str) -> bool {
        if self.eat(kind) {
            return true;
        }
        self.error_expected(token(text));
        false
    }
}
