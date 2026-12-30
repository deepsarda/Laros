//! Patterns that the matched value can never have, and patterns with the wrong number of values. Such a `match` has
//! this one error, and none about cases that it leaves out (Language specification → Patterns → Pattern forms).

use laros_diagnostics::messages::{T010, T012, T014, T015, T022};

use crate::programs::Says;

use super::{In, assert_errors, not_a_case};

fn did_you_mean(target: &'static str, found: &'static str, near: &'static str) -> Says {
    T012::NotMemberNear {
        target,
        found,
        near,
    }
    .into()
}

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    T010::Mismatch { found, expected }.into()
}

/// A case that belongs to a member of the matched union, with the pattern that reaches it.
fn case_of_a_member(case: &'static str, member: &'static str, right: &'static str) -> Says {
    T012::CaseOfAMember {
        case,
        member,
        found: "NoteError",
        right,
    }
    .into()
}

#[test]
fn a_case_or_type_that_the_value_cannot_have() {
    assert_errors(
        In::Function,
        vec![
            (
                "number x = match (plan) {
                  «Fre»        => 1
                  Pro | Team => 2
                }",
                vec![did_you_mean("Fre", "Plan", "Free")],
            ),
            (
                "number x = match (plan) {
                  «Plan.Fre» => 1
                  _        => 2
                }",
                vec![did_you_mean("Fre", "Plan", "Free")],
            ),
            (
                "number x = match (plan) {
                  «Basic» => 1
                  _     => 2
                }",
                vec![not_a_case("Basic", "Plan")],
            ),
            (
                "number x = match (plan) {
                  «Shape.Circle(r)» => r
                  Free            => 2
                }",
                vec![not_a_case("Circle", "Plan")],
            ),
            (
                "string x = match (who) {
                  User u  => u.name
                  «Guest g» => g.nickname ?? \"\"
                }",
                vec![not_a_case("Guest", "Account")],
            ),
            (
                "number x = match (checked) {
                  Ok(_)         => 0
                  Err(«TooLng(m)») => m + 1
                }",
                vec![did_you_mean("TooLng", "TitleError", "TooLong")],
            ),
            // A type without cases.
            (
                "number x = match (count) {
                  «Free» => 1
                  _    => 2
                }",
                vec![not_a_case("Free", "number")],
            ),
            (
                "number x = match (count) {
                  «User u» => 1
                  _      => 2
                }",
                vec![not_a_case("User", "number")],
            ),
        ],
    );
}

#[test]
fn a_test_with_is_names_a_case_that_the_value_can_have() {
    assert_errors(
        In::Function,
        vec![
            (
                "boolean x = «plan is Fre»",
                vec![did_you_mean("Fre", "Plan", "Free")],
            ),
            (
                "boolean x = «plan is Basic»",
                vec![not_a_case("Basic", "Plan")],
            ),
        ],
    );
}

#[test]
fn a_single_value_of_another_type() {
    assert_errors(
        In::Function,
        vec![
            (
                r#"number x = match (count) {
                  «"1"» => 1
                  _   => 2
                }"#,
                vec![mismatch("string", "number")],
            ),
            (
                "number x = match (word) {
                  «1» => 1
                  _ => 2
                }",
                vec![mismatch("number", "string")],
            ),
            (
                "number x = match (plan) {
                  «true» => 1
                  _    => 2
                }",
                vec![mismatch("boolean", "Plan")],
            ),
            (
                r#"number x = match (plan) {
                  «"Free"» => 1
                  _      => 2
                }"#,
                vec![
                    T010::CaseAsText {
                        case: "Free",
                        r#union: "Plan",
                    }
                    .into(),
                ],
            ),
            (
                "number x = match (pause) {
                  «5» => 1
                  _ => 2
                }",
                vec![mismatch("number", "Duration")],
            ),
            (
                "number x = match (count) {
                  «null» => 1
                  _    => 2
                }",
                vec![T010::NullNotTaken { expected: "number" }.into()],
            ),
        ],
    );
}

#[test]
fn a_case_of_a_member_is_reached_through_the_member() {
    assert_errors(
        In::Function,
        vec![
            (
                "number x = match (problem) {
                  «Empty»       => 1
                  SaveError e => 2
                }",
                vec![case_of_a_member("Empty", "TitleError", "TitleError(Empty)")],
            ),
            (
                "number x = match (problem) {
                  «TooLong(m)»  => m
                  SaveError e => 2
                }",
                vec![case_of_a_member(
                    "TooLong",
                    "TitleError",
                    "TitleError(TooLong(m))",
                )],
            ),
            (
                "number x = match (problem) {
                  «SaveError.Full» => 1
                  _              => 2
                }",
                vec![case_of_a_member("Full", "SaveError", "SaveError(Full)")],
            ),
            (
                "number x = match (saved) {
                  Ok(_)      => 0
                  Err(«Empty») => 1
                }",
                vec![case_of_a_member("Empty", "TitleError", "TitleError(Empty)")],
            ),
            // The same mistake where a value is built.
            (
                "NoteError x = «Empty»",
                vec![case_of_a_member("Empty", "TitleError", "TitleError.Empty")],
            ),
        ],
    );
}

#[test]
fn a_pattern_has_one_place_for_each_value_of_its_case() {
    let count = |case, holds, found, example| {
        vec![Says::from(T015::WrongValueCount {
            case,
            holds,
            found,
            example,
        })]
    };
    assert_errors(
        In::Function,
        vec![
            (
                "number x = match (shape) {
                  «Rect(w)»   => w
                  Circle(r) => r
                }",
                count("Rect", "2 values", "1", "Rect(width, height)"),
            ),
            (
                "number x = match (shape) {
                  «Rect(w, h, d)» => w
                  Circle(r)     => r
                }",
                count("Rect", "2 values", "3", "Rect(width, height)"),
            ),
            (
                "number x = match (shape) {
                  «Rect»      => 1
                  Circle(r) => r
                }",
                count("Rect", "2 values", "none", "Rect(width, height)"),
            ),
            (
                "number x = match (shape) {
                  «Circle(r, _)» => r
                  Rect(w, h)   => w
                }",
                count("Circle", "1 value", "2", "Circle(radius)"),
            ),
            (
                "number x = match (who) {
                  «User»    => 1
                  Admin a => 2
                }",
                vec![
                    T015::UnnamedMember {
                        case: "User",
                        found: "none",
                        example: "User value",
                    }
                    .into(),
                ],
            ),
            (
                "number x = match (checked) {
                  «Ok»     => 1
                  Err(_) => 2
                }",
                count("Ok", "1 value", "none", "Ok(value)"),
            ),
        ],
    );
}

#[test]
fn a_case_without_values_takes_no_pattern_in_parentheses() {
    assert_errors(
        In::Function,
        vec![(
            "number x = match (plan) {
                  «Free(p)»    => 1
                  Pro | Team => 2
                }",
            vec![T015::FieldlessCaseCall { case: "Free" }.into()],
        )],
    );
}

#[test]
fn a_missing_value_is_null_and_not_none() {
    assert_errors(
        In::Function,
        vec![(
            "number x = match (text) {
              «Some(t)» => 1
              «None»    => 2
            }",
            vec![T014::UseSomeNull {}.into(), T022::NoneOnNullable {}.into()],
        )],
    );
}
