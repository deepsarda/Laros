//! Texts with code of other languages in every combination of its parts, kept from tests of advice that
//! the parser doesn't give any more. A correct one has no error, and a wrong one has any at all: which
//! one, and where, isn't asked. The texts are in `programs/recorded/` of the crate `laros-test-support`,
//! where the module `programs` says how to write them.

use laros_test_support::programs::assert_as_recorded;

use crate::{Entry, check_as_written};

#[test]
fn each_wrong_text_has_an_error_and_no_correct_one_has() {
    assert_as_recorded(|entry, text| {
        let entry = match entry {
            "file" => Entry::File,
            "body" => Entry::Body,
            "content" => Entry::Content,
            _ => panic!("no part of the grammar is called {entry:?}"),
        };
        !check_as_written(entry, text).diags.is_empty()
    });
}
