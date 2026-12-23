//! One broken fragment for each parser entry, with its exact errors. The same mistake stands in all
//! five, since each entry must find what's wrong in what it reads: under the content entry the
//! arms and the config entries here are words of a text, with no error at all.

use laros_docs::Entry;

use crate::check::{ExampleCheck, check_example};
use crate::tests::{clean, example, single_quotes};

/// Asserts that `code` is parsed under `entry`, and that its one error is the single-quoted
/// `'Saved'`.
fn assert_only_error(entry: Entry, code: &str) {
    let check = check_example(&example(code));
    assert_eq!(
        check,
        ExampleCheck {
            unexpected: vec![single_quotes(code, "'Saved'")],
            ..clean(entry)
        }
    );
    // The rest of it is right: with the string's own quotes, nothing is left.
    assert_eq!(
        check_example(&example(&code.replace('\'', "\""))),
        clean(entry)
    );
}

#[test]
fn a_broken_file_is_refused_at_its_error() {
    assert_only_error(
        Entry::File,
        "import { label } from \"~/label\"\n\nfunction string saved() {\n  return 'Saved'\n}",
    );
}

#[test]
fn a_broken_body_is_refused_at_its_error() {
    assert_only_error(
        Entry::Body,
        "mut number count = 0\nstring label = 'Saved'\n<p>@{label}</p>",
    );
}

#[test]
fn broken_match_arms_are_refused_at_their_error() {
    assert_only_error(Entry::MatchArms, "Failed(e) => e.message\nDone => 'Saved'");
}

#[test]
fn broken_content_is_refused_at_its_error() {
    assert_only_error(
        Entry::Content,
        "@if (saved) {\n  <p>@{'Saved'}</p>\n} else {\n  <p>It's \"open\"</p>\n}",
    );
}

#[test]
fn broken_config_entries_are_refused_at_their_error() {
    assert_only_error(Entry::ConfigEntries, "target: Node\nappName: 'Saved'");
}
