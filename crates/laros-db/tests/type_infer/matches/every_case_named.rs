//! If any arm names a case of a union, every case of it has to be named there, so that a case added later isn't caught
//! by mistake (Language specification → Patterns → Name every case).

use super::{In, also_catches, assert_errors, assert_right};

#[test]
fn a_catch_all_beside_a_named_case_says_which_cases_it_catches() {
    assert_errors(
        In::Function,
        vec![
            // The design's own three.
            (
                r#"string label = match (plan) {
                  Free => "Free"
                  «_»    => "Paid"
                }"#,
                vec![also_catches("`Pro` and `Team`", "Pro")],
            ),
            (
                r#"string label = match (who) {
                  User u => u.username
                  «_»      => "Someone else"
                }"#,
                vec![also_catches("`Admin`", "Admin(value)")],
            ),
            (
                r#"string label = match (checked) {
                  Ok(title) => title
                  «_»         => "No title"
                }"#,
                vec![also_catches("`Err`", "Err(error)")],
            ),
            // A name catches as much as `_` does.
            (
                "Plan x = match (plan) {
                  Free | Pro => Free
                  «other»      => other
                }",
                vec![also_catches("`Team`", "Team")],
            ),
            // `null` isn't a case, so nobody has to name it.
            (
                "number x = match (choice) {
                  Free => 1
                  «_»    => 2
                }",
                vec![also_catches("`Pro` and `Team`", "Pro")],
            ),
            // Naming a member's case asks for the member's other cases too.
            (
                "number x = match (actor) {
                  User u => 1
                  «_»      => 2
                }",
                vec![also_catches("`Admin` and `Guest`", "Account(Admin(value))")],
            ),
            (
                "number x = match (actor) {
                  User u    => 1
                  «Account a» => 2
                  Guest g   => 3
                }",
                vec![also_catches("`Admin`", "Account(Admin(value))")],
            ),
            // A union inside a case.
            (
                "number x = match (checked) {
                  Ok(_)      => 1
                  Err(Empty) => 2
                  «Err(e)»     => 3
                }",
                vec![also_catches("`Err(TooLong)`", "Err(TooLong(max))")],
            ),
            (
                "number x = match (saved) {
                  Ok(_)                  => 1
                  Err(TitleError(Empty)) => 2
                  «Err(_)»                 => 3
                }",
                vec![also_catches(
                    "`Err(TitleError(TooLong))` and `Err(SaveError)`",
                    "Err(TitleError(TooLong(max)))",
                )],
            ),
            (
                "number x = match (door) {
                  Open(_, Free) => 1
                  «Open(_, _)»    => 2
                  Closed        => 3
                }",
                vec![also_catches(
                    "`Open(_, Pro)` and `Open(_, Team)`",
                    "Open(wide, Pro)",
                )],
            ),
            // The library's unions are like yours.
            (
                "boolean x = match (day) {
                  Saturday | Sunday => true
                  «_»                 => false
                }",
                vec![also_catches(
                    "`Monday`, `Tuesday`, `Wednesday`, `Thursday` and `Friday`",
                    "Monday",
                )],
            ),
        ],
    );
}

#[test]
fn a_catch_all_is_fine_where_no_arm_names_a_case_that_it_catches() {
    assert_right(
        In::Function,
        &[
            // The design: `e` takes every case of `SaveError`, and no arm names one of them.
            "number x = match (saved) {
              Ok(note)              => 1
              Err(TitleError title) => 2
              Err(SaveError e)      => 3
            }",
            "number x = match (choice) {
              null => 1
              _    => 2
            }",
            "number x = match (choice) {
              Free | Pro | Team => 1
              _                 => 2
            }",
            "number x = match (door) {
              Open(true, _) => 1
              Open(_, _)    => 2
              Closed        => 3
            }",
            // Every case is named somewhere, so `Open(true, _)` catches nothing that nobody named.
            "number x = match (door) {
              Open(true, _)     => 1
              Open(_, Free)     => 2
              Open(_, Pro)      => 3
              Open(false, Team) => 4
              Closed            => 5
            }",
            // The design's way to look for one value among a case's fields.
            "number x = match (door) {
              Open(wide, paid) => if (wide && paid is Free) 1 else 2
              Closed           => 3
            }",
            // The list of currencies comes from a standard, and the rest may go together.
            r#"string x = match (currency) {
              Inr => "₹"
              _   => "Other"
            }"#,
        ],
    );
}
