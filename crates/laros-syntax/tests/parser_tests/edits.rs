//! What `laros fix` writes. A text of these tests with exactly one error is read once more with that error's
//! edit made, and the error is gone. Another one may show then. Where a text has several errors, each edit only
//! has to be possible: `laros fix` reads the file again after each one (docs/errors.md → What an error looks
//! like).

use std::ops::Range;

use laros_diagnostics::Code;

use crate::{Diag, Entry, check_as_written};

/// Asserts that each edit in `found`, every error of `input`, can be made, and that the edit of an error that's
/// the only one mends it.
#[track_caller]
pub(crate) fn assert_edits_mend(entry: Entry, input: &str, found: &[Diag]) {
    for mended in found.iter().filter(|diag| diag.written().is_some()) {
        let edit = Edit::of(mended, input);
        let mut text = input.to_owned();
        text.replace_range(edit.replaced.clone(), edit.written);
        if found.len() > 1 {
            continue;
        }
        // `S020` is about all that can be missing, so where it says something else, it's another mistake.
        let left = check_as_written(entry, &text)
            .found
            .into_iter()
            .find(|diag| {
                diag.code == mended.code
                    && (diag.code != Code::S020 || diag.message == mended.message)
                    && edit.moves_start(mended.at.start, diag.at.start)
                    && edit.moves(mended.at.end, diag.at.end)
            });
        assert!(
            left.is_none(),
            "the edit of {:?} in {input:?} gives {text:?}, which still has that error: {left:?}",
            mended.code
        );
    }
}

/// The text that an edit writes, and the bytes whose place it takes.
struct Edit<'a> {
    replaced: &'a Range<usize>,
    written: &'a str,
    /// How far on the code that stood there stands in what it writes, where it only writes around that.
    shift: Option<usize>,
}

impl<'a> Edit<'a> {
    fn of(diag: &'a Diag, input: &str) -> Self {
        let replaced = diag.over.as_ref().unwrap_or(&diag.at);
        let written = diag.written().expect("an edit");
        let before = &input[replaced.clone()];
        let shift = written.find(before).filter(|_| !before.is_empty());
        Self {
            replaced,
            written,
            shift,
        }
    }

    /// Whether the byte `before` is at `after` once the edit is made. One inside what it replaces may
    /// be anywhere in what it writes.
    fn moves(&self, before: usize, after: usize) -> bool {
        let Range { start, end } = *self.replaced;
        if let Some(shift) = self.shift
            && (start..=end).contains(&before)
            && after == before + shift
        {
            return true;
        }
        let written = start..=start + self.written.len();
        if before <= start {
            after == before
        } else if before == end {
            // What's missing behind it stands before the space that the edit may write there.
            after == *written.end() || after == start + self.written.trim_end().len()
        } else if before > end {
            after == before - end + written.end()
        } else {
            written.contains(&after)
        }
    }

    /// [`moves`](Self::moves) for where an error starts: one at the code that the edit replaces starts
    /// after the one space that the edit writes to stand apart.
    fn moves_start(&self, before: usize, after: usize) -> bool {
        let space = usize::from(self.written.starts_with(' '));
        self.moves(before, after) || (before == self.replaced.start && after == before + space)
    }
}

#[test]
#[should_panic(expected = "which still has that error")]
fn an_edit_that_leaves_its_error_is_found() {
    let input = "x = 'a'\n";
    let mut found = check_as_written(Entry::Body, input).found;
    found[0].safe = Some(String::from("`a`"));
    assert_edits_mend(Entry::Body, input, &found);
}
