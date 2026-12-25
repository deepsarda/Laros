//! What `laros fix` writes. Many people take an edit without reading it first, and a safe one asks for
//! no look at all. So every text of these tests that has an error with an edit is read once more with
//! that edit made: the error is gone, and no other one has come, but for one that it hid (see
//! [`HIDDEN`]).

use std::ops::Range;

use laros_diagnostics::Code;

use crate::{Diag, Entry, check_as_written};

/// How much of a text its edits may read again, in bytes. Each reads the whole text, and some texts,
/// which are there for their length, have thousands: of such a one, only the first edit is tried.
const MOST_READ: usize = 16 * 1024;

/// Recovery makes "a run of broken text" one error (Compiler → 10. The front end → The parser →
/// Recovery, rule 1), so where a line has two mistakes, the second may show only once the first is
/// mended. These are the errors with an edit that hide another on their line, and which.
///
/// An operator hides one more, wherever its line is: that there's nothing after it.
const HIDDEN: [(Code, &[Code]); 5] = [
    // `<1a>x</1a>`: the first `<` is text, and then the closing tag closes nothing.
    (Code::S015, &[Code::S131]),
    // In a type or a header that's broken already, what comes after the edit was passed over.
    (Code::S006, &[Code::S067, Code::S173]),
    (Code::S149, &[Code::S067, Code::S159]),
    // `{ a } b }`: behind bare braces, a `}` alone and the block of an `else` are told of once these are
    // gone.
    (Code::S191, &[Code::S191, Code::S192]),
    // A value with the wrong sign that's left open too has had its error, at the same sign.
    (Code::S193, &[Code::S020, Code::S021, Code::S046]),
];

/// Asserts that each edit in `diags`, the errors of `input`, mends its own error and brings no other.
#[track_caller]
pub(crate) fn assert_edits_mend(entry: Entry, input: &str, diags: &[Diag]) {
    let edited = diags.iter().filter(|diag| diag.written().is_some());
    let tried = MOST_READ / input.len().max(1);
    for mended in edited.take(tried.max(1)) {
        let edit = Edit::of(mended);
        let mut text = input.to_owned();
        text.replace_range(edit.replaced.clone(), edit.written);
        let mut left: Vec<&Diag> = diags.iter().filter(|diag| *diag != mended).collect();
        for diag in check_as_written(entry, &text).diags {
            let was_there = |before: &&Diag| {
                before.code == diag.code
                    && edit.moves_start(before.at.start, diag.at.start)
                    && edit.moves(before.at.end, diag.at.end)
            };
            if let Some(found) = left.iter().position(was_there) {
                left.swap_remove(found);
                continue;
            }
            assert!(
                edit.hid(mended.code, &text, &diag),
                "the edit of {:?} in {input:?} gives {text:?}, with an error that isn't one of the \
                 others before it: {diag:?}\nbefore: {diags:?}",
                mended.code
            );
        }
    }
}

/// The text that an edit writes, and the bytes whose place it takes.
struct Edit<'a> {
    replaced: &'a Range<usize>,
    written: &'a str,
}

impl<'a> Edit<'a> {
    fn of(diag: &'a Diag) -> Self {
        Self {
            replaced: diag.over.as_ref().unwrap_or(&diag.at),
            written: diag.written().expect("an edit"),
        }
    }

    /// Whether the byte `before` is at `after` once the edit is made. One inside what it replaces may
    /// be anywhere in what it writes.
    fn moves(&self, before: usize, after: usize) -> bool {
        let Range { start, end } = *self.replaced;
        let written = start..=start + self.written.len();
        if before <= start {
            after == before
        } else if before >= end {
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

    /// Whether `shown`, an error of the `text` with this edit made, is one that the error of `code`,
    /// whose edit this is, hid before.
    fn hid(&self, code: Code, text: &str, shown: &Diag) -> bool {
        let end = self.replaced.start + self.written.len();
        let between = &text[end.min(shown.at.start)..end.max(shown.at.start)];
        let nothing_after = ["value", "type"]
            // An edit may write a space beside its operator.
            .map(|what| format!("a {what} is missing after `{}`", self.written.trim()))
            .contains(&shown.message);
        if shown.code == Code::S065 && nothing_after {
            return shown.at.start >= end && between.trim().is_empty();
        }
        let hides = |&(by, hidden): &(Code, &[Code])| by == code && hidden.contains(&shown.code);
        !between.contains('\n') && HIDDEN.iter().any(hides)
    }
}

#[test]
#[should_panic(expected = "an error that isn't one of the others before it")]
fn an_edit_that_leaves_its_error_is_found() {
    let input = "x = 'a'\n";
    let mut diags = check_as_written(Entry::Body, input).diags;
    diags[0].safe = Some(String::from("`a`"));
    assert_edits_mend(Entry::Body, input, &diags);
}

#[test]
#[should_panic(expected = "an error that isn't one of the others before it")]
fn an_edit_that_brings_another_error_is_found() {
    let input = "x = 'a'\ny = ]\n";
    let mut diags = check_as_written(Entry::Body, input).diags;
    diags[0].safe = Some(String::from("]"));
    assert_edits_mend(Entry::Body, input, &diags);
}
