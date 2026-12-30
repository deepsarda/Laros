//! "A typed binding names a type case" (Language specification → Patterns, rule 4), so no name goes behind any other
//! case. The error shows how the arm is written.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F007, F034, T002};

use super::{PATH, TYPES};
use crate::rows_in_a_project::{assert_files, assert_shown};

/// A function whose arms each stand on a line of their own, so that each has its own error.
fn matching(value: &str, arms: &str) -> String {
    format!(
        "{TYPES}\
record User {{ string name }}
union Shape = Circle(number radius) | Rect(number width, number height)
union Named = type User | Nobody
function string show(
  OrderError one, OrderError? maybe, PayError pay, LoadError load, LoadError? later, Shape shape, User user,
  Named named, Result<string, OrderError> read,
) {{
  return match ({value}) {{
    {arms}
  }}
}}
"
    )
}

fn a_case(case: &str, pattern: &str) -> Message {
    T002::CaseInAPattern { case, pattern }.into()
}

/// Of each row, the arms with the case in place of the `HERE`, and with what the error says to write there.
type Row<'a> = (&'a str, &'a str, &'a str, &'a str);

/// Each row with its error, and the same arms with the pattern that the error shows, which have none.
fn wrong_and_right(rows: &[Row<'_>]) -> Vec<(String, Vec<Message>)> {
    let rows = rows.iter().flat_map(|(value, arms, written, pattern)| {
        let (case, _) = written.rsplit_once(' ').expect("a name behind the case");
        let wrong = arms.replace("HERE", &format!("«{written}»"));
        [
            (matching(value, &wrong), vec![a_case(case, pattern)]),
            (matching(value, &arms.replace("HERE", pattern)), vec![]),
        ]
    });
    rows.collect()
}

fn files(rows: &[(String, Vec<Message>)]) -> Vec<(&str, &str, Vec<Message>)> {
    let rows = rows.iter();
    rows.map(|(text, says)| (PATH, text.as_str(), says.clone()))
        .collect()
}

#[test]
fn a_case_behind_its_unions_name_has_no_name_behind_it() {
    let expired = "OrderError.Expired x";
    let rows = wrong_and_right(&[
        (
            "one",
            "HERE => \"a\"\n    Lost => \"b\"",
            expired,
            "Expired",
        ),
        (
            "maybe",
            "HERE => \"a\"\n    Lost => \"b\"\n    null => \"c\"",
            expired,
            "Expired",
        ),
        (
            "read",
            "Ok(text) => text\n    Err(HERE) => \"a\"\n    Err(Lost) => \"b\"",
            expired,
            "Expired",
        ),
        (
            "load",
            "HERE => \"@{x}\"\n    Broken => \"b\"",
            "LoadError.Slow x",
            "Slow(x)",
        ),
    ]);
    assert_files(&[], files(&rows));
    // A case of a member is written inside the member's name (rule 8).
    let of_a_member = |arm: &str| {
        matching(
            "pay",
            &format!("{arm} => \"a\"\n    OrderError(Lost) => \"b\"\n    LoadError l => \"c\""),
        )
    };
    assert_files(
        &[],
        files(&[
            (
                of_a_member("«OrderError.Expired x»"),
                vec![a_case("OrderError.Expired", "Expired")],
            ),
            (of_a_member("OrderError(Expired)"), vec![]),
        ]),
    );
}

/// The one error that people see on the line. That there's no type called `Slow` isn't said.
#[test]
fn a_case_of_the_matched_union_has_no_name_behind_it() {
    let rows = wrong_and_right(&[
        // What the case holds takes the name that's written.
        (
            "load",
            "HERE => \"@{x}\"\n    Broken => \"b\"",
            "Slow x",
            "Slow(x)",
        ),
        (
            "later",
            "HERE => \"@{x}\"\n    Broken => \"b\"\n    null => \"c\"",
            "Slow x",
            "Slow(x)",
        ),
        (
            "load",
            "Slow(ms) => \"@{ms}\"\n    HERE => \"b\"",
            "Broken x",
            "Broken",
        ),
        (
            "shape",
            "Circle(radius) => \"a\"\n    HERE => \"b\"",
            "Rect r",
            "Rect(width, height)",
        ),
        (
            "read",
            "HERE => text\n    Err(e) => \"b\"",
            "Ok text",
            "Ok(text)",
        ),
        (
            "read",
            "Ok(text) => text\n    HERE => \"b\"",
            "Err e",
            "Err(e)",
        ),
        (
            "read",
            "Ok(text) => text\n    Err(HERE) => \"a\"\n    Err(Lost) => \"b\"",
            "Expired x",
            "Expired",
        ),
        // The member that's a type has a name behind it, and the case beside it has none.
        (
            "named",
            "User u => u.name\n    HERE => \"b\"",
            "Nobody n",
            "Nobody",
        ),
    ]);
    assert_shown(&[], files(&rows));
}

#[test]
fn a_union_that_the_file_does_not_import_is_no_different() {
    let beside =
        "union LoadError = Slow(number ms) | Broken\nfunction LoadError load() { return Broken }\n";
    let show = |imports: &str, arm: &str| {
        format!(
            "import {{ load }} from \"./load\"\n{imports}function string show() {{\n  return match (load()) {{\n    {arm} => \"a\"\n    Broken => \"b\"\n  }}\n}}\n"
        )
    };
    assert_shown(
        &[("lib/load.lr", beside)],
        files(&[
            (show("", "«Slow x»"), vec![a_case("Slow", "Slow(x)")]),
            (show("", "Slow(x)"), vec![]),
            // A type of this file with the name of the case changes nothing for the right arm.
            (show("record Slow { string why }\n", "Slow(x)"), vec![]),
        ]),
    );
}

/// "Never a case of one of its members" (rule 8), so there `Slow` is the name of no type, as it's anywhere else.
#[test]
fn a_name_that_is_no_case_of_what_is_matched_is_an_unknown_type() {
    let no_type = || Message::from(F034::Unknown { name: "Slow" });
    let arms = "«Slow» x => \"a\"\n    _ => \"b\"";
    let of_a_member =
        "LoadError(Slow(x)) => \"a\"\n    LoadError(Broken) => \"b\"\n    OrderError o => \"c\"";
    assert_shown(
        &[],
        files(&[
            (matching("pay", arms), vec![no_type()]),
            (matching("pay", of_a_member), vec![]),
            (matching("user", arms), vec![no_type()]),
            (
                matching("«answer»", arms),
                vec![F007::Unknown { name: "answer" }.into(), no_type()],
            ),
        ]),
    );
}
