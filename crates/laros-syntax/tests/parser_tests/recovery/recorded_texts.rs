//! Texts with code of other languages in every combination of its parts, kept from tests of advice that
//! the parser doesn't give any more. Each still has its first error on the line where it's recorded, and
//! a correct one has none. The texts are in `programs/recorded/` of the crate `laros-test-support`,
//! where the module `programs` says how to write them.

use laros_test_support::programs::assert_as_recorded;

use crate::{Entry, check};

#[test]
fn no_text_loses_its_first_error() {
    assert_as_recorded(|entry, text| {
        let entry = match entry {
            "file" => Entry::File,
            "body" => Entry::Body,
            "content" => Entry::Content,
            _ => panic!("no part of the grammar is called {entry:?}"),
        };
        let errors = check(entry, text).diags;
        let first = errors.iter().map(|error| error.at.start).min();
        first.map(|at| text[..at].matches('\n').count() + 1)
    });
}
