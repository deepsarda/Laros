//! What a test says about a text: its errors, its tree, or both.

use crate::{Checked, Diag, Entry, assert_snapshot, check};

/// The only error of `input`, which is on this `line` of it, counted from 1. It's for a test of what stands
/// around a mistake: what the error says there is for the agreed examples of `programs/mistakes`.
#[track_caller]
pub(crate) fn one_error_on(line: usize, entry: Entry, input: &str) -> Diag {
    let diags = check(entry, input).diags;
    let [error] = &diags[..] else {
        panic!("one error, on line {line} of {input:?}: {diags:?}")
    };
    let above = input[..error.at.start].matches('\n').count();
    assert_eq!(above + 1, line, "the line of {error:?} in {input:?}");
    error.clone()
}

/// Checks `input`, and snapshots its tree with its errors, which stand nowhere else.
pub(crate) fn assert_tree(name: &str, entry: Entry, input: &str) -> Checked {
    let checked = check(entry, input);
    assert_snapshot(name, input, &checked);
    checked
}

/// Checks `input`, and asserts its diagnostics are exactly `expected`.
pub(crate) fn assert_errors(entry: Entry, input: &str, expected: &[Diag]) -> Checked {
    let checked = check(entry, input);
    assert_eq!(checked.diags, expected, "diagnostics for {input:?}");
    checked
}

/// Checks `input`, asserts its diagnostics are exactly `expected`, and snapshots its tree.
/// That's for correct code, and once for each way the parser recovers. Other wrong code has [`assert_errors`].
pub(crate) fn assert_parse(name: &str, entry: Entry, input: &str, expected: &[Diag]) -> Checked {
    let checked = assert_errors(entry, input, expected);
    assert_snapshot(name, input, &checked);
    checked
}
