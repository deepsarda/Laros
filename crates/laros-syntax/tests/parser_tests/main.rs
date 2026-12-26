//! Full-tree CST parser tests.
//!
//! Every test goes through [`check`], which asserts the structural invariants on the whole
//! tree (lossless round-trip, tokens covering the input end to end, no non-root node starting
//! or ending with trivia, no non-root node of zero width but an empty element's `CONTENT`, no
//! error node without an error,
//! every diagnostic span in bounds) and returns the complete diagnostic
//! list with each error's rendered message, fix line and safe replacement. The trees of correct
//! code, and one for each way the parser recovers, are asserted whole, through a snapshot of the
//! complete CST, or, for inputs too large to print, through exact node counts.

mod around;
mod correct_code_over_lines;
mod correct_holes;
mod declarations;
mod design_doc_snapshots;
mod edits;
mod elements_in_the_messages;
mod expressions;
mod import_names;
mod long_quotes;
mod markup;
mod missing_pieces;
mod nesting;
mod placeholders;
mod reads_as;
mod recovery;
mod reserved_keywords;
mod source_files;
mod statements;
mod type_errors;
mod value_signs;
mod values_in_text;

// What the tests are written with.
mod assertions;
mod checked;
mod entry;
mod expected;
mod printed;

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use laros_test_support::format_compiler_snapshot;

pub(crate) use assertions::{assert_errors, assert_parse, assert_tree, one_error_on};
pub(crate) use checked::{Checked, check, check_as_written};
pub(crate) use entry::{EXPORTS, Entry, test_file};
pub(crate) use expected::{
    Diag, at, behind, diag, diag_in_full, mended_comment, minus_below, of_misspelled_word, of_word,
    place_behind, refused_comment, string_left_open,
};
pub(crate) use printed::format_diags;
use printed::name_diags;

/// Snapshots the source, the complete CST and the complete diagnostic list of `checked`.
pub(crate) fn assert_snapshot(name: &str, input: &str, checked: &Checked) {
    assert_name_is_free(name, input);
    let snap = format_compiler_snapshot(input, &checked.parse.dump_tree(), &name_diags(checked));
    insta::with_settings!({ snapshot_path => "../snapshots" }, {
        insta::assert_snapshot!(name, snap);
    });
}

/// The input that each snapshot name of this run belongs to.
static SNAPSHOT_NAMES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Asserts that no other input has the snapshot `name`: two tests that share one overwrite each
/// other's file, and whichever is accepted last hides what the other one checks.
fn assert_name_is_free(name: &str, input: &str) {
    let first = SNAPSHOT_NAMES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(name.to_owned())
        .or_insert_with(|| input.to_owned())
        .clone();
    assert_eq!(first, input, "two inputs use the snapshot name `{name}`");
}

#[test]
fn one_input_may_use_its_snapshot_name_again() {
    assert_name_is_free("a_name_used_again", "a()\n");
    assert_name_is_free("a_name_used_again", "a()\n");
}

#[test]
#[should_panic(expected = "two inputs use the snapshot name `a_name_used_twice`")]
fn a_second_input_with_a_used_snapshot_name_fails() {
    assert_name_is_free("a_name_used_twice", "a()\n");
    assert_name_is_free("a_name_used_twice", "b()\n");
}
