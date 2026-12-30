//! A `match` on a class of a package names the classes that extend it, and ends with the class itself or with `_`
//! (Language specification → Patterns, rule 9, and Exhaustiveness).

use laros_diagnostics::messages::{T010, T012, T014, T025};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::DRAW;

/// `CardError`, `RateError` and `BusyError` extend `PayError`, and `ExpiredError` extends `CardError`. The two that ask to
/// wait have the same fields.
const PAY_KIT: (&str, &str) = (".laros/npm/pay-kit.json", include_str!("pay-kit.json"));

const ERRORS: InProject<'static> = InProject {
    before: "\
import { PayError, CardError, ExpiredError, RateError, BusyError } from \"pay-kit\"
record Order { string id }",
    beside: &[PAY_KIT],
    ..DRAW
};

fn never_matches() -> Says {
    T025::NeverMatches {}.into()
}

#[test]
fn a_match_names_the_classes_that_extend_one_and_then_the_class_itself() {
    ERRORS.assert_types(&[(
        "function string draw(PayError problem) { return match (problem) { CardError card => card.code; RateError limit => \"@{limit.after}\"; PayError other => other.message } }",
        &[
            "problem: PayError",
            "card: CardError",
            "card.code: string",
            "limit: RateError",
            "limit.after: number",
            "\"@{limit.after}\": string",
            "other: PayError",
            "other.message: string",
            "match (problem) { CardError card => card.code; RateError limit => \"@{limit.after}\"; PayError other => other.message }: string",
        ],
    )]);
    ERRORS.assert_right(&[
        "function string draw(PayError problem) { return match (problem) { CardError card => card.code; _ => \"\" } }",
        "function string draw(PayError problem) { return match (problem) { CardError(_) | RateError(_) => \"known\"; PayError other => other.message } }",
        "function string draw(PayError? problem) { return match (problem) { null => \"\"; CardError card => card.code; PayError other => other.message } }",
        "function string draw(PayError problem) { return if (problem is CardError) problem.code else problem.message }",
        // A class that extends one of them stands in front of it.
        "function string draw(PayError problem) { return match (problem) { ExpiredError old => \"@{old.year}\"; CardError card => card.code; PayError other => other.message } }",
        // Two classes with the same fields are two classes.
        "function string draw(PayError problem) { return match (problem) { RateError(_) => \"slower\"; BusyError(_) => \"later\"; PayError other => other.message } }",
        // "A case's name alone … It's also the form … for a package's class" (rule 2).
        "function string draw(PayError problem) { return match (problem) { CardError => \"card\"; RateError | BusyError => \"later\"; PayError => \"\" } }",
        "function string draw(JsError e) { return match (e.thrown) { PayError => \"paying\"; _ => \"\" } }",
        // Inside a case.
        "function string draw(Result<string, PayError> paid) { return match (paid) { Ok(id) => id; Err(CardError) => \"card\"; Err(PayError other) => other.message } }",
        "function string draw(Result<string, PayError> paid) { return match (paid) { Ok(id) => id; Err(CardError card) => card.code; Err(PayError other) => other.message } }",
        // A thrown value may be of any class.
        "function string draw(JsError e) { return match (e.thrown) { CardError card => card.code; _ => \"\" } }",
    ]);
}

/// "A package can add a subclass at any time, so no list of classes is complete."
#[test]
fn a_match_without_the_class_itself_has_an_arm_missing() {
    let left_out = |cases, example| -> Says { T025::LeftOut { cases, example }.into() };
    ERRORS.assert_mistakes(vec![
        (
            "function string draw(PayError problem) { return «match (problem) { CardError card => card.code; RateError(_) => \"later\" }» }",
            left_out("any other `PayError`", "_"),
            "function string draw(PayError problem) { return match (problem) { CardError card => card.code; RateError(_) => \"later\"; _ => \"\" } }",
        ),
        (
            "function string draw(PayError problem) { return «match (problem) { CardError => \"card\"; RateError => \"later\" }» }",
            left_out("any other `PayError`", "_"),
            "function string draw(PayError problem) { return match (problem) { CardError => \"card\"; RateError => \"later\"; PayError => \"\" } }",
        ),
        (
            "function string draw(Result<string, PayError> paid) { return «match (paid) { Ok(id) => id; Err(CardError card) => card.code }» }",
            left_out("`Err(_)`", "Err(error)"),
            "function string draw(Result<string, PayError> paid) { return match (paid) { Ok(id) => id; Err(CardError card) => card.code; Err(error) => error.message } }",
        ),
        // What was thrown may be anything.
        (
            "function string draw(JsError e) { return «match (e.thrown) { PayError problem => problem.message }» }",
            left_out("any other `JsValue`", "_"),
            "function string draw(JsError e) { return match (e.thrown) { PayError problem => problem.message; _ => \"\" } }",
        ),
    ]);
}

/// "A test for a package's class rules nothing out, since a value of another class can be of this one too" (Expressions →
/// is, rule 4).
#[test]
fn a_test_for_a_class_takes_no_arm_away() {
    ERRORS.assert_types(&[(
        "function string draw(PayError problem) {\n  if (problem is CardError) { return problem.code }\n  return match (problem) { CardError card => card.code; PayError other => other.message }\n}",
        &[
            "problem: PayError",
            "problem is CardError: boolean",
            "problem: CardError",
            "problem.code: string",
            "problem: PayError",
            "card: CardError",
            "card.code: string",
            "other: PayError",
            "other.message: string",
            "match (problem) { CardError card => card.code; PayError other => other.message }: string",
        ],
    )]);
    ERRORS.assert_mistakes(vec![(
        "function string draw(PayError problem) {\n  if (problem is CardError) { return problem.code }\n  return «match (problem) { RateError(_) => \"later\"; BusyError(_) => \"later\" }»\n}",
        T025::LeftOut {
            cases: "any other `PayError`",
            example: "_",
        }
        .into(),
        "function string draw(PayError problem) {\n  if (problem is CardError) { return problem.code }\n  return match (problem) { RateError(_) => \"later\"; BusyError(_) => \"later\"; _ => \"\" }\n}",
    )]);
}

/// Both tests hold for no `null`, so behind the two of them there's an error, whichever class it is.
#[test]
fn an_error_that_may_be_null_is_there_where_one_of_two_tests_for_a_class_holds() {
    ERRORS.assert_types(&[(
        "function string draw(PayError? problem) { return if (problem is CardError || problem is RateError) problem.message else \"\" }",
        &[
            "problem: PayError?",
            "problem is CardError: boolean",
            "problem: PayError?",
            "problem is RateError: boolean",
            "problem is CardError || problem is RateError: boolean",
            "problem: PayError",
            "problem.message: string",
            "\"\": string",
            "if (problem is CardError || problem is RateError) problem.message else \"\": string",
        ],
    )]);
    ERRORS.assert_right(&[
        "function string draw(PayError problem) { return if (problem is CardError || problem is RateError) problem.message else \"\" }",
        "function string draw(PayError? problem) { return if (problem is CardError) problem.code else \"\" }",
    ]);
    ERRORS.assert_mistakes(vec![
        // Where both fail, it may be missing, or be of another class.
        (
            "function string draw(PayError? problem) {\n  if (problem is CardError || problem is RateError) { return problem.message }\n  return «problem.message»\n}",
            T014::NullableReceiver {
                inner: "PayError",
                name: "message",
            }
            .into(),
            "function string draw(PayError? problem) {\n  if (problem is CardError || problem is RateError) { return problem.message }\n  return problem?.message ?? \"\"\n}",
        ),
        // Only a `CardError` has a code.
        (
            "function string draw(PayError? problem) { return if (problem is CardError || problem is RateError) «problem.code» else \"\" }",
            T014::NoSuchMember {
                ty: "PayError",
                name: "code",
            }
            .into(),
            "function string draw(PayError? problem) { return if (problem is CardError) problem.code else \"\" }",
        ),
    ]);
}

#[test]
fn a_class_below_one_that_takes_it_never_matches() {
    ERRORS.assert_mistakes(vec![
        (
            "function string draw(PayError problem) { return match (problem) { PayError other => other.message; «CardError card» => card.code } }",
            never_matches(),
            "function string draw(PayError problem) { return match (problem) { CardError card => card.code; PayError other => other.message } }",
        ),
        (
            "function string draw(PayError problem) { return match (problem) { CardError card => card.code; «ExpiredError(_)» => \"old\"; _ => \"\" } }",
            never_matches(),
            "function string draw(PayError problem) { return match (problem) { ExpiredError(_) => \"old\"; CardError card => card.code; _ => \"\" } }",
        ),
        (
            "function string draw(PayError problem) { return match (problem) { CardError => \"card\"; «ExpiredError» => \"old\"; PayError => \"\" } }",
            never_matches(),
            "function string draw(PayError problem) { return match (problem) { ExpiredError => \"old\"; CardError => \"card\"; PayError => \"\" } }",
        ),
    ]);
}

/// Without a name for it, a class stands alone or with a `_`: `RateError` or `RateError(_)`. With one, it's the typed binding.
#[test]
fn a_class_takes_no_name_in_parentheses() {
    ERRORS.assert_mistakes(vec![(
        "function string draw(PayError problem) { return match (problem) { «CardError(card)» => card.code; _ => \"\" } }",
        T012::NotMemberNear {
            near: "CardError value",
            target: "CardError",
            found: "PayError",
        }
        .into(),
        "function string draw(PayError problem) { return match (problem) { CardError card => card.code; _ => \"\" } }",
    )]);
}

#[test]
fn a_type_that_does_not_extend_the_class_is_no_arm() {
    ERRORS.assert_mistakes(vec![(
        "function string draw(PayError problem) { return match (problem) { «Order order» => order.id; _ => \"\" } }",
        T012::NotMember {
            target: "Order",
            found: "PayError",
        }
        .into(),
        "function string draw(PayError problem) { return match (problem) { CardError card => card.code; _ => \"\" } }",
    )]);
}

/// A type inside a default export has a name of two words, in a pattern too: `Chart.Bar(b)` as well as `Chart.Bar b`.
#[test]
fn a_type_of_a_package_is_matched_by_its_whole_name() {
    let shown = InProject {
        before: "\
import Chart from \"chart-kit\"
record Mine { number mine }
union Shown = type Chart.Bar | type Mine | Nothing",
        ..DRAW
    };
    shown.assert_types(&[(
        "function number draw(Shown shown) { return match (shown) { Chart.Bar(bar) => bar.value; Mine(m) => m.mine; Nothing => 0 } }",
        &[
            "shown: Shown",
            "bar: Chart.Bar",
            "bar.value: number",
            "m: Mine",
            "m.mine: number",
            "0: number",
            "match (shown) { Chart.Bar(bar) => bar.value; Mine(m) => m.mine; Nothing => 0 }: number",
        ],
    )]);
    shown.assert_mistakes(vec![
        (
            "function number draw(Shown shown) { return «match (shown) { Chart.Bar(bar) => bar.value }» }",
            T025::LeftOut {
                cases: "`Mine` and `Nothing`",
                example: "Mine(value)",
            }
            .into(),
            "function number draw(Shown shown) { return match (shown) { Chart.Bar bar => bar.value; Mine(_) => 1; Nothing => 0 } }",
        ),
        (
            "function number draw(Shown shown) { return match (shown) { Chart.Bar(_) => 2; «Chart.Bar bar» => 3; Mine(_) => 1; Nothing => 0 } }",
            never_matches(),
            "function number draw(Shown shown) { return match (shown) { Chart.Bar(_) => 2; Mine(_) => 1; Nothing => 0 } }",
        ),
    ]);
}

/// "An arm narrows the matched value as `is` does" (Patterns, rule 11), and behind the arm it may be of the class still.
#[test]
fn an_arm_for_a_class_narrows_the_matched_value_and_rules_nothing_out() {
    let several = [
        "function void draw(PayError problem) { match (problem) { CardError | RateError => { § }; PayError => {} } }",
        "function void draw(PayError problem) { if (problem is CardError || problem is RateError) { § } }",
    ];
    let labeled = [
        "function void draw(Pii<PayError> problem) { match (problem) { CardError => { § }; PayError => {} } }",
        "function void draw(Pii<PayError> problem) { if (problem is CardError) { § } }",
    ];
    ERRORS.assert_types_both_ways(&[
        (
            [
                "function void draw(PayError problem) { match (problem) { CardError => { § }; PayError => {} } }",
                "function void draw(PayError problem) { if (problem is CardError) { § } }",
            ],
            "string code = problem.code",
            &["problem: CardError", "problem.code: string"],
        ),
        (
            [
                "function void draw(JsError e) { match (e.thrown) { CardError card => { § }; _ => {} } }",
                "function void draw(JsError e) { if (e.thrown is CardError) { § } }",
            ],
            "string code = e.thrown.code",
            &["e: JsError", "e.thrown: CardError", "e.thrown.code: string"],
        ),
        // The value keeps its label.
        (
            labeled,
            "Pii<string> code = problem.code",
            &["problem: Pii<CardError>", "problem.code: Pii<string>"],
        ),
        (
            several,
            "string message = problem.message",
            &["problem: PayError", "problem.message: string"],
        ),
        (
            [
                "function void draw(PayError problem) {\n  match (problem) { CardError => { return }; PayError => {} }\n  §\n}",
                "function void draw(PayError problem) {\n  if (problem is CardError) { return }\n  §\n}",
            ],
            "string said = match (problem) { CardError card => card.code; PayError other => other.message }",
            &[
                "problem: PayError",
                "card: CardError",
                "card.code: string",
                "other: PayError",
                "other.message: string",
                "match (problem) { CardError card => card.code; PayError other => other.message }: string",
            ],
        ),
    ]);
    ERRORS.assert_mistakes_both_ways(vec![
        (
            several,
            "string code = «problem.code»",
            T014::NoSuchMember {
                ty: "PayError",
                name: "code",
            }
            .into(),
        ),
        (
            labeled,
            "string code = «problem.code»",
            T010::LabelNeedsReveal { inner: "string" }.into(),
        ),
    ]);
}
