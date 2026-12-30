//! "A record with no fields is written by its name alone. `NotFound` means `NotFound {}`" (Language specification →
//! Types → Records, rule 4). It has the record's type, for the library's own as for a project's.

use laros_diagnostics::messages::{T010, T015};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Full {}
record Closed {}
union SaveError = type Full | type Closed
union GetError = NotFound | Late(string why)
function void show() {
  ",
    after: "\n}\n",
};

fn mismatch(expected: &str, found: &str) -> Vec<Says> {
    vec![T010::Mismatch { found, expected }.into()]
}

#[test]
fn a_record_of_the_project_is_checked_by_its_type() {
    assert_rows(
        IN_SHOW,
        &[
            ("Full got = Full", &["Full: Full"]),
            (
                "Result<string, Full> got = Err(Full)",
                &["Full: Full", "Err(Full): Result<string, Full>"],
            ),
        ],
        vec![
            ("SaveError got = Full", vec![]),
            ("Closed got = «Full»", mismatch("Closed", "Full")),
            ("string got = «Full»", mismatch("string", "Full")),
            (
                "Result<string, Closed> got = Err(«Full»)",
                mismatch("Closed", "Full"),
            ),
        ],
    );
}

#[test]
fn a_record_of_the_library_is_checked_by_its_type() {
    assert_rows(
        IN_SHOW,
        &[
            ("NotFound got = NotFound", &["NotFound: NotFound"]),
            (
                "Result<string, NotFound> got = Err(NotFound)",
                &[
                    "NotFound: NotFound",
                    "Err(NotFound): Result<string, NotFound>",
                ],
            ),
        ],
        vec![
            ("HttpError got = NotFound", vec![]),
            ("Result<string, HttpError> got = Err(NotFound)", vec![]),
            ("Gone got = «NotFound»", mismatch("Gone", "NotFound")),
            ("string got = «NotFound»", mismatch("string", "NotFound")),
            (
                "Result<string, Gone> got = Err(«NotFound»)",
                mismatch("Gone", "NotFound"),
            ),
            (
                "Result<string, SaveError> got = Err(«NotFound»)",
                mismatch("SaveError", "NotFound"),
            ),
        ],
    );
}

/// "Each is a record with no fields, so it's written by its name" (Guide → Errors that come with the language).
#[test]
fn parentheses_behind_a_record_of_the_library_are_an_error() {
    let no_parentheses = || vec![T015::FieldlessCaseCall { case: "NotFound" }.into()];
    assert_rows(
        IN_SHOW,
        &[],
        vec![
            ("NotFound got = «NotFound()»", no_parentheses()),
            (
                "Result<string, NotFound> got = Err(«NotFound()»)",
                no_parentheses(),
            ),
            (
                "Result<string, GetError> got = Err(«NotFound(\"no order\")»)",
                no_parentheses(),
            ),
            ("Result<string, GetError> got = Err(NotFound)", vec![]),
            (
                "Result<string, GetError> got = Err(Late(\"no order\"))",
                vec![],
            ),
        ],
    );
}
