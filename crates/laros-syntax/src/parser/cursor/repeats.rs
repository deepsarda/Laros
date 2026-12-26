//! What only repeats another error of a file, which the lines can't tell: decided once, when the parse
//! finishes and every error is known (The front end → Recovery, rule 1).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Change, Code, Diagnostic, Edit};

use crate::lexer::ts;
use crate::parser::cursor::errors::{Errors, Recorded, said_at_a_token, says_left_open, text_of};

impl Errors {
    /// Every error, in the order of `text`: by where it starts, then where it ends. Errors about the same
    /// text keep the order they were found in, since the first says it best. A token's own inside a
    /// reported region, those of text that a later error stands for, and those that only say what a
    /// stray `-->` did to the code after it are marked as [repeats](Diagnostic::repeats). `line_starts`
    /// says where each line of `text` starts.
    pub(super) fn finish(mut self, text: &str, line_starts: &[usize]) -> Vec<Diagnostic> {
        self.repeat_what_took_a_close(text, line_starts);
        let covered = merged(&mut self.covered);
        let part_of_another = merged(&mut self.part_of_another);
        let after_arrows = self.tokens_after_stray_arrows(text);
        for rec in &mut self.list {
            rec.error.repeats |= (rec.from_token
                && is_covered(&covered, rec.range)
                && !self.took_a_close.contains(&rec.range.start()))
                || is_covered(&part_of_another, rec.range)
                || (!rec.from_token
                    && !says_left_open(rec.error.code())
                    && after_arrows.binary_search(&rec.range.start()).is_ok());
        }
        self.repeat_what_a_token_says(text);
        let mut errors: Vec<Diagnostic> = self.list.into_iter().map(|rec| rec.error).collect();
        errors.sort_by_key(|error| (text_of(error).start(), text_of(error).end()));
        mend_line_breaks_at_once(&mut errors);
        errors
    }

    /// Marks each bracket and hole said to be left open whose close is in the text of a string or a
    /// comment further right on its line as one that [repeats](Diagnostic::repeats) the error of that
    /// text: in `f(a // b)`, the `//` took the `)`. What's left open between the two would have ended
    /// before that close, so it's part of the same mistake.
    fn repeat_what_took_a_close(&mut self, text: &str, line_starts: &[usize]) {
        // The index in `line_starts` of the line after.
        let line_after = |at: TextSize| line_starts.partition_point(|&start| start <= at.into());
        let own = self.list.iter().filter(|rec| !rec.error.repeats);
        let taken = own.filter_map(|rec| {
            let line_end = line_starts.get(line_after(rec.range.start())).copied();
            taken_by(rec, text, line_end.unwrap_or(text.len()))
        });
        // Where the last text starts that took a close of each kind, for each line.
        let mut takers = BTreeMap::new();
        for (start, close) in closes_taken(taken.collect(), text) {
            let last = takers.entry((line_after(start), close)).or_insert(start);
            *last = start.max(*last);
        }
        let mut same_mistake = Vec::new();
        for rec in self.list.iter().filter(|rec| !rec.error.repeats) {
            let line = line_after(rec.range.start());
            let taker = |close| takers.get(&(line, close)).copied();
            let last = closes_of(rec, text)
                .iter()
                .filter_map(|&close| taker(close))
                .max();
            if let Some(taker) = last.filter(|&taker| rec.range.end() <= taker) {
                same_mistake.push(TextRange::new(rec.range.start(), taker));
                self.took_a_close.insert(taker);
            }
        }
        let same_mistake = merged(&mut same_mistake);
        for rec in &mut self.list {
            let is_element = matches!(rec.error.code(), Code::S082 | Code::S083);
            let is_unclosed = is_element || !closes_of(rec, text).is_empty();
            rec.error.repeats |= is_unclosed && is_covered(&same_mistake, rec.range);
        }
    }

    /// Marks each error [said at a token](said_at_a_token) as one that [repeats](Diagnostic::repeats)
    /// another:
    ///
    /// - One said at that token before it. That's the same mistake, though something missing is marked
    ///   behind the token before, maybe on the line above.
    /// - One about what's wrong with the token itself, where something is missing before it on its line:
    ///   in `return ^ b` that's the `^`. Nothing is wrong with a bracket that's never closed, or with the
    ///   first word of a list of names: in `record {`, the name is missing all the same, and in
    ///   `if (a) number b, c` and `if (a) throw b`, the `{` is.
    fn repeat_what_a_token_says(&mut self, text: &str) {
        let own = self.list.iter().filter(|rec| !rec.error.repeats);
        let is_right_itself = |code| matches!(code, Code::S021 | Code::S182);
        let of_text = own
            .map(|rec| &rec.error)
            .filter(|error| !said_at_a_token(error.code()) && !is_right_itself(error.code()));
        let wrong: BTreeSet<TextSize> = of_text.map(|error| text_of(error).start()).collect();
        let mut said = BTreeSet::new();
        for rec in &mut self.list {
            if rec.error.repeats || !said_at_a_token(rec.error.code()) || rec.range.is_empty() {
                continue;
            }
            let token = rec.range.start();
            let place = text_of(&rec.error);
            // The name that a type alone on its line lacks was found at that type, before the place.
            let is_missing_there = place.is_empty()
                && rec.error.code() != Code::S194
                && place.end() <= token
                && !text[TextRange::new(place.end(), token)].contains(['\n', '\r']);
            let is_first = said.insert(token);
            rec.error.repeats = !is_first || (is_missing_there && wrong.contains(&token));
        }
    }

    /// Where the token starts that follows each `-->` outside a comment (`S022`) on its line, in
    /// text order. The `-->` is trivia, so in `n --> 0` a second value follows the first with
    /// nothing between the two: whatever the grammar says of it is that one mistake again.
    fn tokens_after_stray_arrows(&self, text: &str) -> Vec<TextSize> {
        let arrows = self
            .list
            .iter()
            .filter(|rec| rec.error.code() == Code::S022 && &text[rec.range] == "-->");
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

/// Has the first of the `errors` about a character that looks like a line break mend every one in the file, and
/// the others only repeat it. Where one line ends in it, most often each of them does.
fn mend_line_breaks_at_once(errors: &mut [Diagnostic]) {
    let mut changes = Vec::new();
    let mut first = None;
    for error in errors.iter_mut().filter(|error| error.code() == Code::S038) {
        let own = error.edit.as_ref().map(|edit| &*edit.changes);
        if !matches!(own, Some([Change::Text { text, .. }]) if text.starts_with('\n')) {
            continue;
        }
        changes.extend(error.edit.take().into_iter().flat_map(|edit| edit.changes));
        error.repeats |= first.is_some();
        first = first.or(Some(error));
    }
    if let Some(first) = first {
        first.edit = Some(Edit {
            changes: changes.into(),
            safe: true,
        });
    }
}

/// What closes the bracket or the hole that `rec` says is left open: nothing when `rec` says something
/// else. A hole that's cut ends with its line, so the quote of the text around it would end it too.
fn closes_of(rec: &Recorded, text: &str) -> &'static [char] {
    let opener = text[rec.range].chars().next_back();
    match (rec.error.code(), opener) {
        (Code::S046, _) => &['}', '"'],
        (Code::S021, Some('(')) => &[')'],
        (Code::S021, Some('[')) => &[']'],
        (Code::S021, Some('{')) => &['}'],
        (Code::S021, Some('<')) => &['>'],
        _ => &[],
    }
}

/// The text that a string or a comment took from the code of its line.
struct Taken {
    range: TextRange,
    /// It took the quote of the text around it too.
    has_quote: bool,
}

/// What the string or the comment took whose error is `rec`, on a line that ends at byte `line_end`. One
/// that's left open takes all the rest of it. A `"` in a comment is the quote of the text around it, and a
/// string in other quotes took that one wherever it is.
fn taken_by(rec: &Recorded, text: &str, line_end: usize) -> Option<Taken> {
    let line = TextRange::new(rec.range.start(), ts(line_end));
    let own = rec.range.intersect(line)?;
    let after = TextRange::new(own.end(), line.end());
    let (range, has_quote) = match rec.error.code() {
        Code::S007 => (line, false),
        Code::S003 | Code::S004 if rec.error.edit.is_none() => (line, text[line].contains('"')),
        Code::S006 if rec.error.edit.is_none() => (own, true),
        Code::S037 if text[after].trim_start().is_empty() => (own, true),
        Code::S003 => (own, text[own].contains('"')),
        _ => return None,
    };
    Some(Taken { range, has_quote })
}

/// The closes in each of the `taken` texts whose opening isn't in it, each with where that text starts.
///
/// Texts with the same end are read once, from there back: in `"@{"@{"@{`, each `"` takes all the rest.
fn closes_taken(mut taken: Vec<Taken>, text: &str) -> Vec<(TextSize, char)> {
    const BRACKETS: [(char, char); 4] = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];
    taken.sort_unstable_by_key(|taken| Reverse((taken.range.end(), taken.range.start())));
    let mut closes = Vec::new();
    // The text read last, and how many closes of each kind in it have no opening.
    let mut read = TextRange::default();
    let mut odd = [0_usize; BRACKETS.len()];
    for Taken { range, has_quote } in taken {
        if range.end() != read.end() {
            read = TextRange::empty(range.end());
            odd = [0; BRACKETS.len()];
        }
        let before = TextRange::new(range.start(), read.start());
        for c in text[before].chars().rev() {
            for (odd, (open, close)) in odd.iter_mut().zip(BRACKETS) {
                if c == close {
                    *odd += 1;
                } else if c == open {
                    *odd = odd.saturating_sub(1);
                }
            }
        }
        read = range;
        let brackets = BRACKETS.into_iter().zip(odd);
        let left = brackets.filter_map(|((_, close), odd)| (odd > 0).then_some(close));
        let quote = has_quote.then_some('"');
        closes.extend(left.chain(quote).map(|close| (range.start(), close)));
    }
    closes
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
