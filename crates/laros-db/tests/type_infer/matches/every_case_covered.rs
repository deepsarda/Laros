//! The arms of a `match` cover every value: each case of a union, `null`, `true` and `false`, and all other numbers
//! and texts after single ones (Language specification → Patterns → Exhaustiveness).

use laros_base::Name;
use laros_diagnostics::messages::T025;
use laros_diagnostics::{Arg, Message, NoSource, NoteId};

use crate::programs::{Program, assert_no_row_is_wrong, wrong_errors};

use super::{In, assert_errors, assert_right, left_out};

#[test]
fn the_matches_that_the_design_shows_are_complete() {
    assert_right(
        In::Function,
        &[
            r#"string label = match (plan) {
              Free       => "Free"
              Pro | Team => "Paid"
            }"#,
            r#"string label = match (who) {
              User u  => u.username
              Admin a => "Admin"
            }"#,
            r#"string label = match (who) {
              User u  => "Hi @{u.name}"
              Admin a => "Hi @{a.name}. You have @{a.permissions.length} permissions."
            }"#,
            "number area = match (shape) {
              Circle(r)  => math.pi * r * r
              Rect(w, h) => w * h
            }",
            r#"match (checked) {
              Ok(title)         => save(title)
              Err(Empty)        => warn("The title can't be empty.")
              Err(TooLong(max)) => warn("Titles can be @{max} characters at most.")
            }"#,
            r#"match (saved) {
              Ok(note)                    => open(note)
              Err(TitleError(Empty))      => warn("The title can't be empty.")
              Err(TitleError(TooLong(m))) => warn("Titles can be @{m} characters at most.")
              Err(SaveError e)            => warn("Your note couldn't be saved.")
            }"#,
            "number length = match (text) {
              null => 0
              t    => t.length
            }",
            "number wide = match (width) {
              number n => n
              Auto     => 0
            }",
            r#"string label = match (actor) {
              User u  => u.name
              Admin m => m.name
              Guest g => g.nickname ?? "Guest"
            }"#,
        ],
    );
}

#[test]
fn a_match_that_names_every_value_or_ends_with_a_catch_all_is_complete() {
    assert_right(
        In::Function,
        &[
            // Both values of a `boolean`, `null`, and the case of a union with its name in front.
            "number x = match (ready) {
              true  => 1
              false => 2
            }",
            "number x = match (count > 1) {
              true | false => 1
            }",
            "number x = match (choice) {
              null | Free => 1
              Pro | Team  => 2
            }",
            "number x = match (choice) {
              null   => 1
              Plan p => 2
            }",
            "number x = match (shape) {
              Shape.Circle(r) => r
              Rect(_, h)      => h
            }",
            // Single numbers, texts and lengths of time, and then all others.
            "number x = match (count) {
              1 | -1 => 1
              1.5    => 2
              _      => 3
            }",
            r#"string x = match (word) {
              "a" | "" => "short"
              other    => other
            }"#,
            r#"number x = match (text) {
              "a"  => 1
              null => 2
              _    => 3
            }"#,
            "number x = match (pause) {
              5s => 1
              _  => 2
            }",
            r#"number x = match (setting) {
              Label("a") => 1
              Label(_)   => 2
              Amount(n)  => n
            }"#,
            // A catch-all alone, for a value of any type.
            "number x = match (plan) {
              _ => 1
            }",
            "number x = match (author) {
              User u => 1
            }",
            // Two fields are complete together.
            "number x = match (door) {
              Open(true, _)           => 1
              Open(false, Free)       => 2
              Open(false, Pro | Team) => 3
              Closed                  => 4
            }",
            // A member that is a union, as a whole or by its cases.
            "number x = match (actor) {
              Account a => 1
              Guest g   => 2
            }",
            "number x = match (problem) {
              TitleError(Empty | TooLong(_)) => 1
              SaveError(Full)                => 2
              SaveError(Stale)               => 3
            }",
            // As a statement, an arm may do nothing.
            r#"match (checked) {
              Ok(_)  => {}
              Err(e) => warn("That title doesn't work.")
            }"#,
        ],
    );
}

#[test]
fn a_match_says_which_cases_have_no_arm() {
    assert_errors(
        In::Function,
        vec![
            // The design's own two.
            (
                "string label = «match (who) {
                  User u => u.name
                }»",
                vec![left_out("`Admin`", "Admin(value)")],
            ),
            (
                "number area = «match (shape) {
                  Circle(r) => r
                }»",
                vec![left_out("`Rect`", "Rect(width, height)")],
            ),
            (
                "number x = «match (plan) {
                  Free => 1
                }»",
                vec![left_out("`Pro` and `Team`", "Pro")],
            ),
            (
                "number x = «match (plan) {}»",
                vec![left_out("`Free`, `Pro` and `Team`", "Free")],
            ),
            (
                r#"«match (plan) {
                  Free => warn("Not paid.")
                  Team => warn("Paid.")
                }»"#,
                vec![left_out("`Pro`", "Pro")],
            ),
            // `null`, a value beside `null`, and `false`.
            (
                "string x = «match (text) {
                  string t => t
                }»",
                vec![left_out("`null`", "null")],
            ),
            (
                "number x = «match (text) {
                  null => 0
                }»",
                vec![left_out("`string`", "string value")],
            ),
            (
                "number x = «match (choice) {
                  null | Free => 1
                }»",
                vec![left_out("`Pro` and `Team`", "Pro")],
            ),
            (
                "number x = «match (choice) {
                  Free | Pro | Team => 1
                }»",
                vec![left_out("`null`", "null")],
            ),
            (
                "number x = «match (ready) {
                  true => 1
                }»",
                vec![left_out("`false`", "false")],
            ),
            // Members that are types, and unions in unions.
            (
                "number x = «match (width) {
                  Auto => 0
                }»",
                vec![left_out("`number`", "number value")],
            ),
            (
                "string x = «match (actor) {
                  User u   => u.name
                  Guest(_) => \"Guest\"
                }»",
                vec![left_out("`Admin`", "Account(Admin(value))")],
            ),
            (
                "number x = «match (actor) {
                  Guest g => 1
                }»",
                vec![left_out("`Account`", "Account(value)")],
            ),
            (
                "number x = «match (problem) {
                  TitleError(Empty) => 1
                  SaveError e       => 2
                }»",
                vec![left_out(
                    "`TitleError(TooLong)`",
                    "TitleError(TooLong(max))",
                )],
            ),
            (
                "string x = «match (checked) {
                  Ok(t) => t
                }»",
                vec![left_out("`Err`", "Err(error)")],
            ),
            (
                r#"string x = «match (saved) {
                  Ok(n)                  => n.title
                  Err(TitleError(Empty)) => "The title can't be empty."
                  Err(SaveError(Full))   => "There's no room."
                }»"#,
                vec![left_out(
                    "`Err(TitleError(TooLong))` and `Err(SaveError(Stale))`",
                    "Err(TitleError(TooLong(max)))",
                )],
            ),
            // One field of two is missing a value, so the other one stands as `_`.
            (
                "number x = «match (door) {
                  Open(true, p) => 1
                  Closed        => 2
                }»",
                vec![left_out("`Open(false, _)`", "Open(false, plan)")],
            ),
        ],
    );
}

#[test]
fn single_numbers_and_texts_need_an_arm_for_all_others() {
    assert_errors(
        In::Function,
        vec![
            (
                "number x = «match (count) {
                  1  => 1
                  -1 => 2
                }»",
                vec![left_out("any other `number`", "_")],
            ),
            (
                r#"number x = «match (word) {
                  "a" | "b" => 1
                }»"#,
                vec![left_out("any other `string`", "_")],
            ),
            (
                "number x = «match (pause) {
                  5s => 1
                }»",
                vec![left_out("any other `Duration`", "_")],
            ),
        ],
    );
}

/// A `match` on a union with 268 cases, as many as the longest union of a well-known package has, with an arm for each
/// of its first cases.
fn long_match(arms: usize) -> String {
    let cases: Vec<String> = (1..=268).map(|n| format!("Case{n}")).collect();
    let arms: Vec<String> = cases[..arms]
        .iter()
        .map(|case| format!("    {case} => 1"))
        .collect();
    format!(
        "union Long = {}\nfunction number show(Long long) {{\n  return «match (long) {{\n{}\n  }}»\n}}\n",
        cases.join(" | "),
        arms.join("\n")
    )
}

#[test]
fn a_long_match_is_checked_and_names_ten_missing_cases_at_most() {
    let program = |source| Program {
        path: "lib/a.lr",
        item: "show",
        source,
        beside: &[],
    };
    let complete = long_match(268).replace(['«', '»'], "");
    let one_missing = long_match(267);
    let many_missing = long_match(256);
    let twelve_missing: Message = T025::LeftOut {
        cases: Arg::names(
            NoteId::Names,
            (257..=268).map(|n| Name::new(&format!("Case{n}"))),
        ),
        example: "Case257",
    }
    .into();
    assert_eq!(
        twelve_missing.text(&NoSource),
        "This `match` has no arm for `Case257`, `Case258`, `Case259`, `Case260`, `Case261`, `Case262`, `Case263`, \
         `Case264`, `Case265`, `Case266` and 2 more"
    );
    let wrong: Vec<String> = [
        (&complete, vec![]),
        (&one_missing, vec![left_out("`Case268`", "Case268")]),
        (&many_missing, vec![twelve_missing.into()]),
    ]
    .iter()
    .filter_map(|(source, says)| wrong_errors(program(source), says))
    .collect();
    assert_no_row_is_wrong(3, &wrong);
}
