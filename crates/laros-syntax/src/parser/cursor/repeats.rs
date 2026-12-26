//! What only repeats another error of a file, which the lines can't tell: decided once, when the parse
//! finishes and every error is known (The front end → Recovery, rule 1).

use std::collections::BTreeSet;

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Change, Code, Diagnostic, Edit};

use crate::parser::cursor::errors::{Errors, said_at_a_token, text_of};

impl Errors {
    /// Every error, in the order of `text`: by where it starts, then where it ends. Errors about the same
    /// text keep the order they were found in, since the first says it best. A token's own inside a
    /// reported region, and those of text that a later error stands for, are marked as
    /// [repeats](Diagnostic::repeats).
    pub(super) fn finish(mut self, text: &str) -> Vec<Diagnostic> {
        let covered = merged(&mut self.covered);
        let part_of_another = merged(&mut self.part_of_another);
        for rec in &mut self.list {
            rec.error.repeats |= (rec.from_token
                && is_covered(&covered, rec.range)
                && !self.took_a_close.contains(&rec.range.start()))
                || is_covered(&part_of_another, rec.range);
        }
        self.repeat_what_a_token_says(text);
        let mut errors: Vec<Diagnostic> = self.list.into_iter().map(|rec| rec.error).collect();
        errors.sort_by_key(|error| (text_of(error).start(), text_of(error).end()));
        mend_line_breaks_at_once(&mut errors);
        errors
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
