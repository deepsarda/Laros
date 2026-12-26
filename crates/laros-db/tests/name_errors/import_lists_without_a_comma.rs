//! The names beside a missing `,` in an import are imported all the same, so nothing else is said where they're
//! used ("One mistake gives one message", Compiler → 12. Diagnostics → What stops a flood of follow-on errors).

use crate::{Expected, assert_errors, error, imported, leftover, no_type_parameter};
use laros_diagnostics::{NoteId, messages::S020};

const TYPES: (&str, &str) = (
    "lib/b.lr",
    "record A { string id }\nrecord B { string id }\n",
);

/// The `,` that's missing behind the name `A`.
fn no_comma() -> Expected {
    let place = NoteId::AfterWord.with(["A"]);
    error(S020::Comma { place }).rewritten_as(",")
}

#[test]
fn a_shared_name_beside_a_missing_comma_is_imported() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                concat!(
                    "import { A«» B } from \"./b\"\n",
                    "function void f(A a, B b, «C» c) { }\n",
                    "record «B» { string id }\n",
                ),
            ),
        ],
        &[no_comma(), no_type_parameter("C"), imported("B", "1")],
    );
}

/// What it was going to be is unknown, so every name may be the one it brings in.
#[test]
fn a_keyword_beside_a_missing_comma_may_be_any_name() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                "import { A «if» } from \"./b\"\nfunction void f(A a, C c) { d() }\n",
            ),
        ],
        &[leftover("if")],
    );
}
