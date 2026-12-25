//! A name of an import beside a missing `,` may be what's left of another one, like the `type` of
//! `{ type User }`. So one that the file shares is imported, and one it doesn't share is no second
//! error, there or where it's used ("One mistake gives one message", Compiler → 12. Diagnostics →
//! What stops a flood of follow-on errors).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, expected_found, no_type};

const TYPES: (&str, &str) = (
    "lib/b.lr",
    "export record A { string id }\nexport record B { string id }\n",
);

fn no_comma(found: &str) -> Expected {
    expected_found("`,` or `}`", found)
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
        &[
            no_comma("B"),
            no_type("C"),
            error(
                Code::F005,
                "`B` is already declared: it's imported from \"./b\" at lib/a.lr:1",
                "Give this one another name.",
            ),
        ],
    );
}

#[test]
fn a_name_the_file_doesnt_share_beside_a_missing_comma_is_no_second_error() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                concat!(
                    "import { A«» Row } from \"./b\"\n",
                    "function void f(A a, Row r, List<Row> all, «C» c) { }\n",
                ),
            ),
        ],
        &[no_comma("Row"), no_type("C")],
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
                "import { A«» if } from \"./b\"\nfunction void f(A a, C c) { d() }\n",
            ),
        ],
        &[expected_found("`}`", "if")],
    );
}

/// `F051`, "this imported name is empty", is for a name that is one by itself.
#[test]
fn an_empty_name_beside_a_missing_comma_is_no_second_error() {
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                "import { A«» \"\" as x } from \"./b\"\nfunction void f(A a) { x() }\n",
            ),
        ],
        &[no_comma("\"")],
    );
    assert_errors(
        &[
            TYPES,
            (
                "lib/a.lr",
                "import { A, «\"\"» as x } from \"./b\"\nfunction void f(A a) { x() }\n",
            ),
        ],
        &[error(
            Code::F051,
            "this imported name is empty",
            "Write the export's name between the quotes.",
        )],
    );
}
