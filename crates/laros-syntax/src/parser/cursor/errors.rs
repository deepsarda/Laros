//! The parse's errors: recording them, keeping one message per mistake, and what a finished
//! parse hands over.
//!
//! Two rules keep one mistake to one message (The front end → Recovery, rule 1):
//!
//! - A second error said at a token ([`said_at_a_token`]: something expected or missing
//!   there, or a stray close) at the same token, with nothing consumed since, is the same
//!   mistake found again by another production, and isn't recorded.
//! - Text the parser reports as one error, a region it skipped or a region an error's
//!   range spans, holds no other error from its tokens: what the lexer found inside it
//!   (a `'` read as a quote in a line of words) is part of that one mistake. These are
//!   dropped once, when the parse finishes, whichever production reported the region.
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

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Anchor, Arg, Change, Code, Diagnostic, Edit, NoteId, Place};

use crate::SyntaxKind;
use crate::lexer::syntax_anchor;
use crate::parser::cursor::Step;
use crate::parser::cursor::error_args::{expected_found, is_junk, note, quoted, token};
use crate::parser::{Checkpoint, Parser};

/// Every error of one parse, in the order found.
#[derive(Debug, Default)]
pub(super) struct Errors {
    list: Vec<Recorded>,
    /// How many mistakes were found, recorded or not.
    found: usize,
    /// The first error of the quiet read around the cursor, which it didn't report.
    pub(super) swallowed: Option<Diagnostic>,
    /// Text the parser reported as one error.
    covered: Vec<TextRange>,
    /// Text whose every error, the grammar's included, is part of a mistake found after it.
    part_of_another: Vec<TextRange>,
    /// `(range, tokens consumed)` of the most recent error [said at a token](said_at_a_token).
    last_token_error: Option<(TextRange, usize)>,
    /// How many tokens were consumed when the last one ended an operator Laros has none of.
    pub(super) refused_operator: Option<usize>,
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
struct Recorded {
    error: Diagnostic,
    /// The text the error is about: its anchor's range.
    range: TextRange,
    /// Found by a token on its own (the lexer's errors, and a placeholder in a file), not
    /// by a production of the grammar.
    from_token: bool,
    /// It's among the mistakes [found](Errors::found): not a [whole comment's](is_whole_comment), nor
    /// one of a skipped token. Skipped text may be skipped again, as part of what's around it, and its
    /// errors are taken out of their number only once.
    counted: bool,
    /// It says again what a mistake found after it does.
    said_by_another: bool,
}

impl Recorded {
    fn new(error: Diagnostic, from_token: bool) -> Self {
        let range = error
            .anchor
            .direct_range()
            .expect("a syntax error is anchored at its text");
        Self {
            counted: !is_whole_comment(&error),
            error,
            range,
            from_token,
            said_by_another: false,
        }
    }
}

impl Errors {
    pub(super) fn push_from_token(&mut self, error: Diagnostic) {
        let recorded = Recorded::new(error, true);
        self.found += usize::from(recorded.counted);
        match recorded.error.code {
            Code::S004 => self.comment_runs_to_end = true,
            Code::S041 => self.open_js_comment_end = Some(recorded.range.end()),
            _ => {}
        }
        self.list.push(recorded);
    }

    /// The errors to report, in the order of `text`: every one, except a token's own inside a
    /// reported region, those of text that a later error stands for, and those that only say what a
    /// stray `-->` did to the code after it. Text order is by where an error starts, then where it
    /// ends, then its code, and errors equal in all three keep the order they were found in.
    pub(super) fn finish(mut self, text: &str) -> Vec<Diagnostic> {
        let covered = merged(&mut self.covered);
        let part_of_another = merged(&mut self.part_of_another);
        let after_arrows = self.tokens_after_stray_arrows(text);
        self.list.retain(|rec| {
            !rec.said_by_another
                && !(rec.from_token && is_covered(&covered, rec.range))
                && !is_covered(&part_of_another, rec.range)
                && (rec.from_token
                    || says_left_open(rec.error.code)
                    || after_arrows.binary_search(&rec.range.start()).is_err())
        });
        self.list
            .sort_by_key(|rec| (rec.range.start(), rec.range.end(), rec.error.code));
        self.list.into_iter().map(|rec| rec.error).collect()
    }

    /// Where the token starts that follows each `-->` outside a comment (`S005`) on its line, in
    /// text order. The `-->` is trivia, so in `n --> 0` a second value follows the first with
    /// nothing between the two: whatever the grammar says of it is that one mistake again.
    fn tokens_after_stray_arrows(&self, text: &str) -> Vec<TextSize> {
        let arrows = self.list.iter().filter(|rec| rec.error.code == Code::S005);
        let mut after: Vec<TextSize> = arrows
            .filter_map(|rec| {
                let rest = &text[usize::from(rec.range.end())..];
                let code = rest.trim_start_matches([' ', '\t']);
                let follows = !code.is_empty() && !code.starts_with(['\r', '\n']);
                follows.then(|| rec.range.end() + TextSize::of(rest) - TextSize::of(code))
            })
            .collect();
        after.sort_unstable();
        after
    }
}

/// Whether `code` says that a bracket, a string or a hole is left open: a mistake of its own,
/// whatever stands before it.
const fn says_left_open(code: Code) -> bool {
    matches!(code, Code::S007 | Code::S021 | Code::S043 | Code::S046)
}

/// Whether `code` is said at the token the parser stopped at: something expected or missing
/// there, or a close that closes nothing. Two productions that stop at one token find its
/// mistake once each, so only the first is kept.
const fn said_at_a_token(code: Code) -> bool {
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
            | Code::S095
            | Code::S144
            | Code::S148
    )
}

/// Whether `error` is about a comment as JavaScript writes one, and where that comment ends is known.
/// It reads as the `<!-- -->` it should be, so the code around it has no mistake for it. An `S003` with
/// no edit is a `//` whose end is a guess.
pub(in crate::parser) const fn is_whole_comment(error: &Diagnostic) -> bool {
    match error.code {
        Code::S003 => error.edit.is_some(),
        Code::S042 => true,
        _ => false,
    }
}

/// `ranges`, sorted, with overlapping and touching ranges merged.
fn merged(ranges: &mut [TextRange]) -> Vec<TextRange> {
    ranges.sort_unstable_by_key(|r| (r.start(), r.end()));
    let mut out: Vec<TextRange> = Vec::with_capacity(ranges.len());
    for &range in ranges.iter() {
        match out.last_mut() {
            Some(last) if range.start() <= last.end() => {
                *last = TextRange::new(last.start(), last.end().max(range.end()));
            }
            _ => out.push(range),
        }
    }
    out
}

/// Whether `range` lies inside one of the disjoint, sorted `covered` ranges. An empty
/// range at a region's very end stands at the next token, so it isn't inside.
fn is_covered(covered: &[TextRange], range: TextRange) -> bool {
    let after = covered.partition_point(|r| r.start() <= range.start());
    after.checked_sub(1).is_some_and(|i| {
        let region = covered[i];
        region.contains_range(range) && (range.start() < region.end() || region.is_empty())
    })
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

    /// Records one error. Its `args` must fill exactly the placeholders of `code`'s templates.
    /// Inside text whose one error is already reported (a [quiet](super::Ctx::quiet) context),
    /// it's found and not recorded.
    pub(crate) fn error_at(&mut self, code: Code, range: TextRange, args: impl Into<Box<[Arg]>>) {
        self.errors.found += 1;
        // What else is wrong with a word that's misspelled shows once it's spelled right.
        if self.is_misspelled(range) {
            return;
        }
        // Something missing where a hole's line ends is the hole's own error.
        if range.is_empty() && self.at_hole_end() {
            return;
        }
        if range.is_empty()
            && usize::from(range.start()) == self.text().len()
            && (self.errors.ended_inside_opening || self.ends_inside_comment())
        {
            return;
        }
        if said_at_a_token(code) && !self.ctx().is_quiet() {
            if self.is_swallowed(range) {
                return;
            }
            let at = Some((range, self.consumed.count()));
            if self.errors.last_token_error == at {
                return;
            }
            self.errors.last_token_error = at;
        }
        let error = Diagnostic::new(code, self.anchor(range), args);
        self.record(error);
    }

    /// Finds a mistake at the token at `range` and records none, since an error before it stands for
    /// it: no other error is [said at that token](said_at_a_token) then.
    pub(crate) fn find_at_token(&mut self, range: TextRange) {
        self.errors.found += 1;
        if !self.ctx().is_quiet() {
            self.errors.last_token_error = Some((range, self.consumed.count()));
        }
    }

    pub(crate) fn error_here(&mut self, code: Code, args: impl Into<Box<[Arg]>>) {
        let range = self.current_range();
        self.error_at(code, range, args);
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
    pub(crate) fn error_over(&mut self, code: Code, range: TextRange, args: impl Into<Box<[Arg]>>) {
        self.cover(range);
        self.error_at(code, range, args);
    }

    /// Records an error whose text `laros fix` safely replaces with `replacement`.
    pub(crate) fn error_with_fix(
        &mut self,
        code: Code,
        range: TextRange,
        args: impl Into<Box<[Arg]>>,
        replacement: impl Into<String>,
    ) {
        self.error_with_wider_fix(code, range, args, range, replacement);
    }

    /// [`Self::error_with_fix`] whose `replacement` stands for all of `replaced`, which takes in more
    /// than the text that the error is about.
    pub(crate) fn error_with_wider_fix(
        &mut self,
        code: Code,
        range: TextRange,
        args: impl Into<Box<[Arg]>>,
        replaced: TextRange,
        replacement: impl Into<String>,
    ) {
        self.error_with_changes(code, range, args, [(replaced, replacement.into())]);
    }

    /// [`Self::error_with_fix`] that writes each of the `changes`, in text order, in place of its range.
    pub(crate) fn error_with_changes(
        &mut self,
        code: Code,
        range: TextRange,
        args: impl Into<Box<[Arg]>>,
        changes: impl IntoIterator<Item = (TextRange, String)>,
    ) {
        self.errors.found += 1;
        let changes = changes.into_iter().map(|(replaced, text)| Change::Text {
            at: self.anchor(replaced),
            place: Place::Replace,
            text,
        });
        let edit = Edit {
            changes: changes.collect(),
            safe: true,
        };
        self.record(Diagnostic::new(code, self.anchor(range), args).with_edit(edit));
    }

    pub(super) fn push_error(&mut self, error: Diagnostic) {
        self.count_step(Step::Error);
        self.errors.list.push(Recorded::new(error, false));
    }

    /// Marks `range` as text the parser reports as one error: an error that one of its
    /// tokens reports on its own is dropped when the parse finishes.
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
    /// found in it is dropped when the parse finishes.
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

    /// Drops the first error of `code` recorded since `cp` about text that starts at `start`, when
    /// there's one: the mistake just found says it too. What else is wrong in that text is still
    /// reported, unlike with [`Self::make_part_of_error`].
    pub(crate) fn drop_as_said(&mut self, cp: Checkpoint, code: Code, start: TextSize) {
        let mut since = self.errors.list[cp.errors()..].iter_mut();
        if let Some(rec) = since.find(|rec| rec.error.code == code && rec.range.start() == start) {
            rec.said_by_another = true;
        }
    }

    /// How many mistakes the parse has found so far, recorded or not.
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
        since.iter().map(|rec| rec.error.code)
    }

    /// Where the last error of `code` stands among those recorded from the one at `index` on.
    pub(in crate::parser) fn last_range_since(
        &self,
        index: usize,
        code: Code,
    ) -> Option<TextRange> {
        let since = self.errors.list.get(index..).unwrap_or_default();
        let last = since.iter().rfind(|rec| rec.error.code == code)?;
        Some(last.range)
    }

    /// [`Self::codes_since`] `cp`, without a [whole comment's](is_whole_comment).
    pub(in crate::parser) fn mistakes_since(&self, cp: Checkpoint) -> impl Iterator<Item = Code> {
        self.told_since(cp).map(|(_, error)| error.code)
    }

    /// The errors of [`Self::mistakes_since`], each with the text it's about.
    pub(in crate::parser) fn told_since(
        &self,
        cp: Checkpoint,
    ) -> impl Iterator<Item = (TextRange, &Diagnostic)> {
        let since = self.errors.list.get(cp.errors()..).unwrap_or_default();
        let mistakes = since.iter().filter(|rec| !is_whole_comment(&rec.error));
        mistakes.map(|rec| (rec.range, &rec.error))
    }

    /// The error that the token at `range`, the one consumed last, reported on its own.
    pub(super) fn last_token_error(&self, range: TextRange) -> Option<Diagnostic> {
        let last = self.errors.list.last()?;
        (last.from_token && last.range == range).then(|| last.error.clone())
    }

    /// Whether an error recorded since `cp`, in the text from `start` on, is one to report, not a
    /// token's own in text that's [covered](Self::cover) or a [whole comment's](is_whole_comment).
    pub(super) fn reports_error_since(&self, cp: Checkpoint, start: TextSize) -> bool {
        let covered = self.errors.covered.iter().rev();
        let covered = covered.take_while(|text| text.start() >= start);
        self.errors.list[cp.errors()..].iter().any(|rec| {
            !is_whole_comment(&rec.error)
                && !(rec.from_token && covered.clone().any(|text| text.contains_range(rec.range)))
        })
    }

    /// Gives the error recorded at `index` the text in `range` to be about, and `args` to print: for
    /// one said at a token, whose mistake takes in what follows it.
    pub(in crate::parser) fn widen_error(
        &mut self,
        index: usize,
        range: TextRange,
        args: impl Into<Box<[Arg]>>,
    ) {
        let anchor = self.anchor(range);
        let recorded = &mut self.errors.list[index];
        recorded.range = range;
        recorded.error = Diagnostic::new(recorded.error.code, anchor, args);
    }

    /// Replaces the first error recorded since `cp`, when it's one of code `found`, with one
    /// of `code` at the same text: for a mistake that text read after it names more exactly.
    /// It keeps its place in the list, which the checkpoints around it count from.
    pub(crate) fn amend_first_error_since(
        &mut self,
        cp: Checkpoint,
        found: Code,
        code: Code,
        args: impl Into<Box<[Arg]>>,
    ) {
        let Some(rec) = self.errors.list.get_mut(cp.errors()) else {
            return;
        };
        if rec.error.code != found {
            return;
        }
        let anchor = rec.error.anchor.clone();
        let edit = rec.error.edit.take();
        let mut error = Diagnostic::new(code, anchor, args);
        error.edit = edit;
        rec.error = error;
    }

    /// Gives the first [mistake](Self::mistakes_since) recorded since `cp`, when it's one of code `found`,
    /// another advice: its last argument, which `advice` works out from the error, or leaves as it is.
    /// For one whose own advice is right only where its text could stand.
    pub(in crate::parser) fn amend_advice_since(
        &mut self,
        cp: Checkpoint,
        found: Code,
        advice: impl FnOnce(&Diagnostic) -> Option<Arg>,
    ) {
        let mut since = self.errors.list[cp.errors()..].iter_mut();
        let first = since.find(|rec| !is_whole_comment(&rec.error));
        let Some(rec) = first.filter(|rec| rec.error.code == found) else {
            return;
        };
        if let Some(advice) = advice(&rec.error)
            && let Some(last) = rec.error.args.last_mut()
        {
            *last = advice;
            rec.error.edit = None;
        }
    }

    /// Reports `S020`, "expected `expected`, found …", at the current token, unless it's a
    /// `)`, `]` or `}` that closes nothing: that one mistake is reported as itself.
    pub(crate) fn error_expected(&mut self, expected: Arg) {
        if !self.report_stray_close() {
            self.error_expected_here(expected);
        }
    }

    /// Reports `S020`, "expected `expected`, found …", at the current token, whatever it is.
    pub(crate) fn error_expected_here(&mut self, expected: Arg) {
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

    /// Reports the opening at `open` as never closed, with `code` and `args`: `S021` and
    /// the openings' own forms of it. It's a suspect too: the second parse may end it by
    /// indentation (The front end → Recovery, rule 4).
    pub(crate) fn report_unclosed(
        &mut self,
        open: TextRange,
        code: Code,
        args: impl Into<Box<[Arg]>>,
    ) {
        self.note_cut_bracket(open);
        if self.ends_with_its_hole() {
            return;
        }
        if self.ends_with_its_string() {
            self.count_mistake();
            return;
        }
        self.note_text_end_inside_opening();
        if self.ends_inside_comment() {
            return;
        }
        self.note_unclosed(usize::from(open.start()));
        self.error_at(code, open, args);
    }

    /// Records, where the text ends, that it ended inside an opening, reported there: what's
    /// missing at its end after that says the same again.
    pub(super) fn note_text_end_inside_opening(&mut self) {
        if self.at_text_end() {
            self.errors.ended_inside_opening = true;
        }
    }

    /// Counts a mistake that another error stands for.
    pub(super) const fn count_mistake(&mut self) {
        self.errors.found += 1;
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
            errors.find(|error| match error.code {
                Code::S004 => true,
                Code::S041 => error.anchor.direct_range().map(TextRange::end) == Some(text_end),
                _ => false,
            })
        });
        if waiting.is_some_and(|error| error.code == Code::S041) {
            self.errors.left_to_js_comment_at = Some(self.offset);
        }
        waiting.is_some()
    }

    /// Whether a mistake was left to the `/*` that waits at the cursor.
    pub(crate) fn left_to_waiting_comment(&self) -> bool {
        self.errors.left_to_js_comment_at == Some(self.offset)
    }
}
