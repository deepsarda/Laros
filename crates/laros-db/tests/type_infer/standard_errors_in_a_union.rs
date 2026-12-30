//! A standard error in a union is that error's type, written bare: "`type NotFound` means the same" (Language
//! specification → Types → Type cases and new cases, rule 3). So a value of it goes in as any member's does, "and it
//! passes up through `?` … with no mapping, because it's a member" (API reference → 2.1 The types).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T019, T034};

use crate::rows_in_a_project::assert_files;

const ABOVE: &str = "\
union GetError = NotFound | Locked
union TypedError = type NotFound | Locked
union PutError = NotFound | Full
union FullError = Full | Locked
function Result<string, NotFound> find() { return Err(NotFound) }
";

/// Checks declarations below those above, each in a file of its own.
#[track_caller]
fn assert_says(rows: Vec<(&str, Vec<Message>)>) {
    let files: Vec<(String, Vec<Message>)> = rows
        .into_iter()
        .map(|(row, says)| (format!("{ABOVE}{row}\n"), says))
        .collect();
    let files = files.iter();
    let files = files.map(|(text, says)| ("lib/a.lr", text.as_str(), says.clone()));
    assert_files(&[], files.collect());
}

#[test]
fn a_question_mark_passes_a_standard_error_on_where_a_union_has_it() {
    let passes_on = |expected| {
        let found = "NotFound";
        vec![T019::ErrMismatch { found, expected }.into()]
    };
    assert_says(vec![
        (
            "function Result<string, GetError> read() { return Ok(find()?) }",
            vec![],
        ),
        (
            "function Result<string, TypedError> read() { return Ok(find()?) }",
            vec![],
        ),
        // "The standard error types, which together make the union `HttpError`" (Server functions).
        (
            "function Result<string, HttpError> read() { return Ok(find()?) }",
            vec![],
        ),
        (
            "function Result<string, FullError> read() { return Ok(«find()?») }",
            passes_on("FullError"),
        ),
        (
            "function Result<string, Conflict> read() { return Ok(«find()?») }",
            passes_on("Conflict"),
        ),
    ]);
}

#[test]
fn a_value_of_a_standard_error_goes_into_a_union_that_has_it() {
    assert_says(vec![
        (
            "function GetError of(NotFound none) { return none }",
            vec![],
        ),
        (
            "function Result<string, GetError> of(NotFound none) { return Err(none) }",
            vec![],
        ),
        (
            "function boolean isGone(GetError e) { return e is NotFound }",
            vec![],
        ),
        (
            "function FullError of(NotFound none) { return «none» }",
            vec![
                T010::Mismatch {
                    found: "NotFound",
                    expected: "FullError",
                }
                .into(),
            ],
        ),
    ]);
}

/// "No value may fit two members" (What can be a member, rule 1), and a standard error in both is a value that does.
#[test]
fn no_union_has_a_standard_error_twice() {
    let fits_both = |union, first, second| {
        let ty = "NotFound";
        vec![
            T034::FitsBoth {
                ty,
                union,
                first,
                second,
            }
            .into(),
        ]
    };
    assert_says(vec![
        (
            "union SaveError = type GetError | type «PutError»",
            fits_both("SaveError", "GetError", "PutError"),
        ),
        (
            "union SaveError = NotFound | type «GetError»",
            fits_both("SaveError", "NotFound", "GetError"),
        ),
        (
            "union SaveError = NotFound | type «HttpError»",
            fits_both("SaveError", "NotFound", "HttpError"),
        ),
        ("union SaveError = Conflict | type GetError", vec![]),
        ("union SaveError = NotFound | type FullError", vec![]),
    ]);
}
