//! One error's edit, and where the places of a text are once it's made.

use std::ops::Range;

use laros_diagnostics::{Change, Diagnostic};

/// The bytes that each change replaces, in the text's order, and what it writes there.
#[derive(Debug)]
pub(super) struct Edit<'a>(Vec<(Range<usize>, &'a str)>);

/// The bytes that `error` is about.
pub(super) fn range_of(error: &Diagnostic) -> Range<usize> {
    let range = error.anchor.direct_range();
    range.expect("a syntax error is anchored at text").into()
}

impl<'a> Edit<'a> {
    pub(super) fn of(error: &'a Diagnostic) -> Option<Self> {
        let changes = &error.edit.as_ref()?.changes;
        let changes = changes.iter().map(|change| match change {
            Change::Text { at, text, .. } => {
                let range = at.direct_range();
                let range = range.expect("a syntax error's edit is in its text");
                (range.into(), text.as_str())
            }
            Change::Rename { .. } => panic!("a syntax error renames a file: {error:?}"),
        });
        Some(Self(changes.collect()))
    }

    /// Whether each change starts where the one before it ends, or later.
    pub(super) fn is_in_order(&self) -> bool {
        self.0.is_sorted_by(|(a, _), (b, _)| a.end <= b.start)
    }

    /// What it writes in `text`, and in place of what.
    pub(super) fn in_words(&self, text: &str) -> String {
        let changes = self.0.iter().map(|(range, written)| {
            let replaced = &text[range.clone()];
            format!("{written:?} for {replaced:?}")
        });
        changes.collect::<Vec<_>>().join(", ")
    }

    pub(super) fn made_in(&self, text: &str) -> String {
        let mut edited = text.to_owned();
        for (range, written) in self.0.iter().rev() {
            edited.replace_range(range.clone(), written);
        }
        edited
    }

    /// Each side of each change: where it's in the text, and where once the edit is made.
    pub(super) fn sides(&self) -> Vec<(usize, usize)> {
        let (mut written_before, mut replaced_before) = (0, 0);
        let sides = self.0.iter().flat_map(|(range, written)| {
            let start = range.start + written_before - replaced_before;
            written_before += written.len();
            replaced_before += range.len();
            [(range.start, start), (range.end, start + written.len())]
        });
        sides.collect()
    }

    /// Where the byte `at` of the text may be once the edit is made: at one place, or anywhere in what
    /// a change writes, for one inside what that replaces.
    fn moved(&self, at: usize) -> (usize, usize) {
        let mut moved = (at, at);
        for sides in self.sides().chunks(2) {
            let [(start, start_now), (end, end_now)] = [sides[0], sides[1]];
            if at > end || (at == end && start < end) {
                let now = end_now + at - end;
                moved = (now, now);
            } else if at > start || start == end && at == start {
                moved = (start_now, end_now);
            } else if at == start {
                moved = (start_now, start_now);
            }
        }
        moved
    }

    /// Whether what's at the bytes `before` of the text may be at `now` once the edit is made.
    pub(super) fn moves(&self, before: &Range<usize>, now: &Range<usize>) -> bool {
        let may_be = |before, now| {
            let (first, last) = self.moved(before);
            (first..=last).contains(&now)
        };
        may_be(before.start, now.start) && may_be(before.end, now.end)
    }

    /// Whether the byte `now` is in what stood at the bytes `before` of the text, once the edit is
    /// made.
    pub(super) fn is_where(&self, before: &Range<usize>, now: usize) -> bool {
        let (start, end) = (self.moved(before.start).0, self.moved(before.end).1);
        now == start || (start..end).contains(&now)
    }
}
