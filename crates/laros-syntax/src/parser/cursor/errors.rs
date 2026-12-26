//! The parse's errors: recording them, and what a finished parse hands over.
//!
//! **Every mistake that's found is recorded.** Which ones people see is chosen once all of a file's errors
//! are known, one for each line ([`laros_diagnostics::one_per_line`]). So a production never holds an
//! error back because another one stands for it.
//!
//! What the lines can't tell, the parser does: that an error only [repeats](Diagnostic::repeats) another
//! (The front end → Recovery, rule 1).
//!
//! - Text the parser reports as one error, a region it skipped or a region an error's
//!   range spans, holds no other mistake of its tokens: what the lexer found inside it
//!   (a `'` read as a quote in a line of words) is part of that one. These are marked
//!   once, when the parse finishes, whichever production reported the region.
//! - What's missing where the text ends is missing because an opening, or a comment, runs to there.
//!
//! **Errors are found out of text order, and put in it once, when the parse finishes.** The
//! grammar can't find them in order:
//!
//! - A token's own errors, and those of the trivia before it, are recorded when it's consumed,
//!   and the parser looks at it before: `f(${` misses its `)` at the `{`, then consumes the
//!   `$` before it.
//! - An opening left unclosed is reported at its opening once what it holds has been read, and
//!   an error over a stretch of text (a line that's no declaration, a run of junk, a `??`'s
//!   side) once the stretch ends: each comes after the errors inside.
//!
//! Until then the list only grows, in the order found: a [`Checkpoint`] names a place in it.

use std::collections::BTreeSet;

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{
    Anchor, Arg, Change, Code, Diagnostic, Edit, Message, NoteId, Place, messages::S007, words,
};

use crate::lexer::{Mode, syntax_anchor};
use crate::parser::cursor::Step;
use crate::parser::cursor::error_args::{note, quoted};
use crate::parser::{Checkpoint, Parser};

/// Every error of one parse, in the order found.
#[derive(Debug, Default)]
pub(super) struct Errors {
    pub(super) list: Vec<Recorded>,
    /// How many mistakes were found, without those of skipped tokens.
    found: usize,
    /// Text the parser reported as one error.
    pub(super) covered: Vec<TextRange>,
    /// Text whose every error, the grammar's included, is part of a mistake found after it.
    pub(super) part_of_another: Vec<TextRange>,
    /// Where each string and comment starts that took the close of a bracket or a hole further left on
    /// its line. Its error is the mistake then, in text reported as one error too.
    pub(super) took_a_close: BTreeSet<TextSize>,
    /// `(range, tokens consumed)` of the most recent error [said at a token](said_at_a_token).
    last_token_error: Option<(TextRange, usize)>,
    /// How many tokens were consumed when the last one ended the words before a declaration that Laros has
    /// none of.
    refused_words: Option<usize>,
    /// The text ended inside an opening, reported at it: an error at the end of the file
    /// after that says the same again.
    ended_inside_opening: bool,
    /// A comment left open (`S004`) runs to the end of the file, so whatever is open when
    /// the file ends was closed, if anywhere, inside it: that one mistake, already reported.
    comment_runs_to_end: bool,
    /// Where the last `/*` left open (`S041`) ends: the end of the file, when that comment runs
    /// to it as a `<!--` does, or its line's end in a mode that reads it no further.
    open_js_comment_end: Option<TextSize>,
    /// Where the cursor stood when a mistake was left to the `/*` waiting there: it has the one
    /// error, so it's read as a comment even where the mode that comes next has it as text.
    left_to_js_comment_at: Option<usize>,
}

#[derive(Debug)]
pub(super) struct Recorded {
    pub(super) error: Diagnostic,
    /// The text where the mistake was found, which the parser asks for: what the error is about, but for
    /// something [missing](Parser::error_missing_here), which was found at the token there.
    pub(super) range: TextRange,
    /// Found by a token on its own (the lexer's errors, and a placeholder in a file), not
    /// by a production of the grammar.
    pub(super) from_token: bool,
    /// It's about a comment or another character before a token, and not about code.
    pub(super) in_blanks: bool,
    /// It's among the mistakes [found](Errors::found): not a [whole comment's](is_whole_comment), nor
    /// one of a skipped token. Skipped text may be skipped again, as part of what's around it, and its
    /// errors are taken out of their number only once.
    counted: bool,
}

impl Recorded {
    fn new(error: Diagnostic, range: TextRange, from_token: bool) -> Self {
        Self {
            counted: !is_whole_comment(&error),
            error,
            range,
            from_token,
            in_blanks: false,
        }
    }
}

/// The text that `error`, one of a file's own text, is about.
pub(super) fn text_of(error: &Diagnostic) -> TextRange {
    let range = error.anchor.direct_range();
    range.expect("a syntax error is anchored at its text")
}

impl Errors {
    /// Records an `error` that a token has on its own, or the blanks before it, which end at byte `token`.
    pub(super) fn push_from_token(&mut self, error: Diagnostic, token: usize) {
        let range = text_of(&error);
        let mut recorded = Recorded::new(error, range, true);
        recorded.in_blanks = usize::from(recorded.range.start()) < token;
        self.found += usize::from(recorded.counted);
        match recorded.error.code() {
            Code::S004 => self.comment_runs_to_end = true,
            Code::S041 => self.open_js_comment_end = Some(recorded.range.end()),
            _ => {}
        }
        self.list.push(recorded);
    }
}

/// Whether `code` says that a bracket, a string or a hole is left open: a mistake of its own,
/// whatever stands before it.
pub(super) const fn says_left_open(code: Code) -> bool {
    matches!(code, Code::S007 | Code::S021 | Code::S043 | Code::S046)
}

/// Whether `code` is said at the token the parser stopped at: something expected or missing
/// there, or a close that closes nothing. Whatever else is wrong there is the same mistake.
pub(super) const fn said_at_a_token(code: Code) -> bool {
    matches!(
        code,
        Code::S020
            | Code::S022
            | Code::S061
            | Code::S065
            | Code::S066
            | Code::S067
            | Code::S071
            | Code::S072
            | Code::S073
            | Code::S074
            | Code::S075
            | Code::S076
            | Code::S077
            | Code::S078
            | Code::S079
            | Code::S087
            | Code::S088
            | Code::S089
            | Code::S090
            | Code::S094
            | Code::S095
            | Code::S144
            | Code::S148
            | Code::S194
    )
}

/// Whether `error` is about a comment as JavaScript writes one, and where that comment ends is known.
/// It reads as the `<!-- -->` it should be, so the code around it has no mistake for it. An `S003` with
/// no edit is a `//` whose end is a guess.
const fn is_whole_comment(error: &Diagnostic) -> bool {
    match error.code() {
        Code::S003 => error.edit.is_some(),
        Code::S042 => true,
        _ => false,
    }
}

impl Parser<'_> {
    /// `range` of the parsed file, as an anchor.
    pub(crate) fn anchor(&self, range: TextRange) -> Anchor {
        syntax_anchor(self.file, range)
    }

    /// The code in `range`, quoted.
    pub(crate) fn quote(&self, range: TextRange) -> Arg {
        Arg::Quote(self.anchor(range))
    }

    /// What stands at the cursor, as an error's "found …" names it: the current token,
    /// quoted, or the end of the file.
    pub(crate) fn found(&mut self) -> Arg {
        if self.at_text_end() {
            note(NoteId::EndOfFile)
        } else {
            let range = self.current_range();
            quoted(self.quote(range))
        }
    }

    /// Records one error.
    pub(crate) fn error_at(&mut self, message: impl Into<Message>, range: TextRange) {
        self.error_said_at(message, range, range);
    }

    /// Records one error about the text at `range`, found at `token`.
    pub(crate) fn error_said_at(
        &mut self,
        message: impl Into<Message>,
        token: TextRange,
        range: TextRange,
    ) {
        let mut error = Diagnostic::new(message, self.anchor(range));
        let at_text_end = token.is_empty() && usize::from(token.start()) == self.text().len();
        let is_at_token = said_at_a_token(error.code());
        error.repeats = (at_text_end
            && (self.errors.ended_inside_opening || self.ends_inside_comment()))
            || (is_at_token && self.is_swallowed(token));
        error.yields = words::yields(&self.text()[range]);
        if is_at_token {
            self.errors.last_token_error = Some((token, self.consumed.count()));
        }
        self.record(error, token);
    }

    /// Records `error`, which the grammar found at `range`.
    pub(in crate::parser) fn record(&mut self, error: Diagnostic, range: TextRange) {
        self.count_step(Step::Error);
        self.errors.found += 1;
        self.errors.list.push(Recorded::new(error, range, false));
    }

    /// Marks each error found since `cp` as one that [repeats](Diagnostic::repeats) another, which is
    /// recorded: for text over lines that's all one mistake. What's left open in it is one of its own.
    pub(crate) fn repeat_errors_since(&mut self, cp: Checkpoint) {
        for rec in &mut self.errors.list[cp.errors()..] {
            rec.error.repeats |= !says_left_open(rec.error.code());
        }
    }

    /// Records that the token consumed last ends the words before a declaration that Laros has none
    /// of, like `private static`, which have their own error.
    pub(crate) fn note_refused_words(&mut self) {
        self.errors.refused_words = Some(self.consumed.count());
    }

    /// Whether the token consumed last ends [such words](Self::note_refused_words). A value may have the
    /// same name, `a + async`, and no error: only what was reported tells.
    pub(crate) fn after_refused_words(&self) -> bool {
        self.errors.refused_words == Some(self.consumed.count())
    }

    pub(crate) fn error_here(&mut self, message: impl Into<Message>) {
        let range = self.current_range();
        self.error_at(message, range);
    }

    /// Whether the last error was said at the token at the cursor: whatever else is wrong with
    /// that token, or with a run of text it starts, is the same mistake. For an error said once
    /// the run is read, which [`Self::error_at`] can't tell from one at a token of its own.
    pub(crate) fn said_at_cursor(&mut self) -> bool {
        let at = Some((self.current_range(), self.consumed.count()));
        self.errors.last_token_error == at
    }

    /// Records an error that stands for all the text in `range`: whatever a token in it
    /// reports on its own is part of this one mistake (`S024`'s line of words).
    pub(crate) fn error_over(&mut self, message: impl Into<Message>, range: TextRange) {
        self.cover(range);
        self.error_at(message, range);
    }

    /// Records an error whose text `laros fix` safely replaces with `replacement`.
    pub(crate) fn error_with_fix(
        &mut self,
        message: impl Into<Message>,
        range: TextRange,
        replacement: impl Into<String>,
    ) {
        self.error_with_wider_fix(message, range, range, replacement);
    }

    /// [`Self::error_with_fix`] whose `replacement` stands for all of `replaced`, which takes in more
    /// than the text that the error is about.
    pub(crate) fn error_with_wider_fix(
        &mut self,
        message: impl Into<Message>,
        range: TextRange,
        replaced: TextRange,
        replacement: impl Into<String>,
    ) {
        self.error_with_changes(message, range, [(replaced, replacement.into())]);
    }

    /// [`Self::error_with_wider_fix`] for one that changes what the page shows, so that it isn't safe.
    pub(crate) fn error_with_unsafe_fix(
        &mut self,
        message: impl Into<Message>,
        range: TextRange,
        replaced: TextRange,
        replacement: impl Into<String>,
    ) {
        let edit = Edit::unsafe_replace(self.anchor(replaced), replacement);
        let error = Diagnostic::new(message, self.anchor(range)).with_edit(edit);
        self.record(error, range);
    }

    /// [`Self::error_with_fix`] that writes each of the `changes`, in text order, in place of its range.
    pub(crate) fn error_with_changes(
        &mut self,
        message: impl Into<Message>,
        range: TextRange,
        changes: impl IntoIterator<Item = (TextRange, String)>,
    ) {
        let edit = self.edit_of(changes);
        self.error_with_edit(message, range, edit);
    }

    /// Reports `message` at `range`, with what its quick fix writes.
    pub(in crate::parser) fn error_with_edit(
        &mut self,
        message: impl Into<Message>,
        range: TextRange,
        edit: Edit,
    ) {
        let error = Diagnostic::new(message, self.anchor(range)).with_edit(edit);
        self.record(error, range);
    }

    /// [`Self::error_with_changes`] for changes that aren't safe.
    pub(crate) fn error_with_unsafe_changes(
        &mut self,
        message: impl Into<Message>,
        range: TextRange,
        changes: impl IntoIterator<Item = (TextRange, String)>,
    ) {
        let edit = Edit {
            safe: false,
            ..self.edit_of(changes)
        };
        let error = Diagnostic::new(message, self.anchor(range)).with_edit(edit);
        self.record(error, range);
    }

    /// The safe edit that writes each of the `changes`, in text order, in place of its range.
    pub(in crate::parser) fn edit_of(
        &self,
        changes: impl IntoIterator<Item = (TextRange, String)>,
    ) -> Edit {
        let changes = changes.into_iter().map(|(replaced, text)| Change::Text {
            at: self.anchor(replaced),
            place: Place::Replace,
            text,
        });
        Edit {
            changes: changes.collect(),
            safe: true,
        }
    }

    /// Marks `range` as text the parser reports as one error: one that a token in it reports on its
    /// own [repeats](Diagnostic::repeats) that.
    pub(crate) fn cover(&mut self, range: TextRange) {
        self.errors.covered.push(range);
    }

    /// [`Self::cover`]s `text`, read since `cp`, but for each comment in it whose end is known: its error is
    /// about it alone.
    pub(super) fn cover_beside_comments(&mut self, text: TextRange, cp: Checkpoint) {
        let mut from = text.start();
        for found in &self.errors.list[cp.errors()..] {
            if is_whole_comment(&found.error) {
                let before = TextRange::new(from, found.range.start());
                self.errors.covered.push(before);
                from = found.range.end();
            }
        }
        self.cover(TextRange::new(from, text.end()));
    }

    /// Marks the text of each of `ranges` as part of the mistake just reported: every error
    /// found in it [repeats](Diagnostic::repeats) that one.
    pub(crate) fn make_part_of_error(&mut self, ranges: impl IntoIterator<Item = TextRange>) {
        self.errors.part_of_another.extend(ranges);
    }

    /// [`Self::cover`]s the tokens consumed since `cp`, which the parser skipped. What they
    /// reported on their own is no mistake found either: the error that covers them may not be
    /// said yet, and whoever says it asks first whether one was.
    pub(crate) fn cover_since(&mut self, cp: Checkpoint) {
        let Some(skipped) = self.span_since(cp) else {
            return;
        };
        self.cover(skipped);
        for rec in &mut self.errors.list[cp.errors()..] {
            if rec.from_token && rec.counted && skipped.contains_range(rec.range) {
                rec.counted = false;
                self.errors.found -= 1;
            }
        }
    }

    /// How many mistakes the parse has found so far, without those of skipped tokens.
    pub(super) const fn mistakes_found(&self) -> usize {
        self.errors.found
    }

    /// How many errors the parse has recorded so far. Errors are only ever added, so this
    /// is where the next one recorded stands in the list.
    pub(in crate::parser) fn recorded_errors(&self) -> usize {
        self.errors.list.len()
    }

    /// The code of each error recorded from the one at `index` on, in the order found.
    pub(in crate::parser) fn codes_since(&self, index: usize) -> impl Iterator<Item = Code> + '_ {
        let since = self.errors.list.get(index..).unwrap_or_default();
        since.iter().map(|rec| rec.error.code())
    }

    /// The errors recorded since `cp`, in the order found, without those of the blanks and the comments
    /// between the tokens.
    pub(in crate::parser) fn mistakes_since(
        &self,
        cp: Checkpoint,
    ) -> impl Iterator<Item = &Diagnostic> {
        let since = self.errors.list.get(cp.errors()..).unwrap_or_default();
        let mistakes = since.iter().filter(|rec| !rec.in_blanks);
        mistakes.map(|rec| &rec.error)
    }

    /// The errors recorded since `cp`, without a [whole comment's](is_whole_comment), each with the text
    /// it's about.
    pub(in crate::parser) fn told_since(
        &self,
        cp: Checkpoint,
    ) -> impl Iterator<Item = (TextRange, &Diagnostic)> {
        let since = self.errors.list.get(cp.errors()..).unwrap_or_default();
        let mistakes = since.iter().filter(|rec| !is_whole_comment(&rec.error));
        mistakes.map(|rec| (rec.range, &rec.error))
    }

    /// The text of each of the last `most` errors that's about a mistake, the last one first.
    pub(super) fn last_mistakes(&self, most: usize) -> impl Iterator<Item = TextRange> + '_ {
        let last = self.errors.list.iter().rev().take(most);
        let mistakes = last.filter(|rec| !is_whole_comment(&rec.error));
        mistakes.map(|rec| rec.range)
    }

    /// Whether the error recorded last is one that the token at `range` has on its own.
    fn last_error_is_of_token(&self, range: TextRange) -> bool {
        let last = self.errors.list.last();
        last.is_some_and(|last| last.from_token && last.range == range)
    }

    /// Reports with `message` that the opening at `open` is never closed: `S021` and the openings'
    /// own forms of it. It's a suspect too: the second parse may end it by indentation (The front end →
    /// Recovery, rule 4).
    pub(crate) fn report_unclosed(&mut self, message: impl Into<Message>, open: TextRange) {
        self.note_cut_bracket(open);
        self.error_at(message, open);
        self.note_reported_unclosed(open);
    }

    /// [`Self::report_unclosed`] for an `error` of its own, which may be marked at another place.
    pub(in crate::parser) fn record_unclosed(&mut self, error: Diagnostic, open: TextRange) {
        self.note_cut_bracket(open);
        self.record(error, open);
        self.note_reported_unclosed(open);
    }

    /// Notes what follows from the opening at `open` having no close, whose error was recorded last.
    fn note_reported_unclosed(&mut self, open: TextRange) {
        let string = self.string_it_ends_with();
        if string.is_none() {
            self.note_text_end_inside_opening();
        }
        // Its close stands in the text of the string or the comment that's left open.
        if string.is_some() || self.ends_inside_comment() {
            self.repeat_last_error();
            self.errors.took_a_close.extend(string);
        } else if !self.at_hole_end() {
            self.note_unclosed(usize::from(open.start()));
        }
    }

    /// Marks the error recorded last as one that [repeats](Diagnostic::repeats) another.
    fn repeat_last_error(&mut self) {
        if let Some(last) = self.errors.list.last_mut() {
            last.error.repeats = true;
        }
    }

    /// Records that what stands at `open` was skipped and is left open at its line's end: a string, or
    /// a hole in one. It took what follows it on the line. One in other quotes said so itself.
    pub(in crate::parser) fn note_skipped_opening(&mut self, open: TextRange, around: Mode) {
        if self.text()[open].starts_with(['$', '@']) {
            let message = self.message_of_cut_hole(open, around);
            self.error_at(message, open);
        } else if !self.last_error_is_of_token(open) {
            self.error_at(S007 {}, open);
        }
    }

    /// Records, where the text ends, that it ended inside an opening, reported there: what's
    /// missing at its end after that says the same again.
    pub(super) fn note_text_end_inside_opening(&mut self) {
        if self.at_text_end() {
            self.errors.ended_inside_opening = true;
        }
    }

    /// Whether the parser is at the end of the file and a comment left open runs to it, its
    /// `S004` or `S041` recorded or still waiting on the end-of-file token's trivia. The caller
    /// leaves its own mistake to that error.
    fn ends_inside_comment(&mut self) -> bool {
        if !self.at_text_end() {
            return false;
        }
        let text_end = TextSize::of(self.text());
        if self.errors.comment_runs_to_end || self.errors.open_js_comment_end == Some(text_end) {
            return true;
        }
        let waiting = self.lookahead.front().and_then(|eof| {
            let mut errors = eof.lexed.errors.iter();
            errors.find(|error| match error.code() {
                Code::S004 => true,
                Code::S041 => error.anchor.direct_range().map(TextRange::end) == Some(text_end),
                _ => false,
            })
        });
        if waiting.is_some_and(|error| error.code() == Code::S041) {
            self.errors.left_to_js_comment_at = Some(self.offset);
        }
        waiting.is_some()
    }

    /// Whether a mistake was left to the `/*` that waits at the cursor.
    pub(crate) fn left_to_waiting_comment(&self) -> bool {
        self.errors.left_to_js_comment_at == Some(self.offset)
    }
}
