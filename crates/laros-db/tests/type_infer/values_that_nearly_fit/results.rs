//! A value or an error that's missing its `Ok( )` or `Err( )`, and a `Result` used as if it were its value.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T019};

use super::far_off;
use crate::programs::{Around, Says, assert_rows};

fn says(message: impl Into<Message>) -> Vec<Says> {
    vec![Says::Sentence(message.into())]
}

#[test]
fn what_a_function_returns_for_a_result_stands_in_ok_or_err() {
    const COUNT: Around = Around {
        path: "lib/a.lr",
        item: "count",
        before: "\
union CountError = Missing | Closed
function Result<number, CountError> again() { return Ok(1) }
function Result<number, CountError> count(number n, CountError why, boolean ready) {
  ",
        after: "\n}\n",
    };
    let missing_ok = || says(T010::MissingOk {});
    let missing_err = || says(T010::MissingErr {});
    assert_rows(
        COUNT,
        &[],
        vec![
            ("return «1»", missing_ok()),
            ("return «n + 1»", missing_ok()),
            ("return if (ready) «n» else Err(Missing)", missing_ok()),
            // The type that needs a `?` for it is the one in the `Ok`.
            (
                "return «null»",
                says(T010::NullNotTaken { expected: "number" }),
            ),
            ("return «Missing»", missing_err()),
            ("return «why»", missing_err()),
            (
                "return «ready»",
                far_off("boolean", "Result<number, CountError>"),
            ),
            ("return Ok(n + 1)", vec![]),
            ("return if (ready) Ok(n) else Err(Missing)", vec![]),
            ("return Err(why)", vec![]),
            ("return again()", vec![]),
        ],
    );
    let with_a_text = Around {
        before: "function Result<number, string> count(number n) {\n  ",
        ..COUNT
    };
    assert_rows(
        with_a_text,
        &[],
        vec![
            ("return «n»", missing_ok()),
            ("return «\"too short\"»", missing_err()),
            ("return Err(\"too short\")", vec![]),
        ],
    );
}

#[test]
fn a_result_is_unpacked_before_a_sum_or_a_test() {
    const TOTAL: Around = Around {
        path: "lib/a.lr",
        item: "total",
        before: "\
function Result<number, string> count() { return Ok(1) }
function Result<boolean, string> isOpen() { return Ok(true) }
function Result<number, string> total() {
  ",
        after: "\n  return Ok(1)\n}\n",
    };
    assert_rows(
        TOTAL,
        &[],
        vec![
            (
                "number sum = «count()» + 1",
                says(T019::StillInResult { value: "number" }),
            ),
            (
                "if («isOpen()») {}",
                says(T019::StillInResult { value: "boolean" }),
            ),
            // What's in it is no `boolean` either, and nothing can be compared with it before the `?`.
            (
                "if («count()») {}",
                says(T019::StillInResult { value: "number" }),
            ),
            ("number sum = count()? + 1", vec![]),
            ("if (isOpen()?) {}", vec![]),
            ("if (count()? > 0) {}", vec![]),
        ],
    );
}

/// `??` is for what may be `null`. Each way that the help names is right.
#[test]
fn a_result_in_front_of_two_question_marks_is_no_null() {
    const TOTAL: Around = Around {
        path: "lib/a.lr",
        item: "total",
        before: "\
union TotalError = type DecodeError | type CurrencyMismatch
function Result<void, TotalError> total(List<Money<Currency>> amounts, string text, string? word, Result<number, DecodeError>? last) {
  ",
        after: "\n  return Ok()\n}\n",
    };
    let still_in_result = |value| says(T019::StillInResult { value });
    let neither_fits = |first, second| says(T010::BranchJoinMismatch { first, second });
    assert_rows(
        TOTAL,
        &[],
        vec![
            (
                "Money<Currency> sum = «amounts.sumIn(Usd)» ?? Money(0, Usd)",
                still_in_result("Money<Currency>"),
            ),
            (
                "number n = «json.parse<number>(text)» ?? 0",
                still_in_result("number"),
            ),
            ("Money<Currency> sum = amounts.sumIn(Usd)?", vec![]),
            ("number n = json.parse<number>(text)?", vec![]),
            (
                "Money<Currency> sum = match (amounts.sumIn(Usd)) { Ok(value) => value; Err(e) => Money(0, Usd) }",
                vec![],
            ),
            (
                "number n = json.parse<number>(text).orBug(\"we wrote it ourselves\")",
                vec![],
            ),
            // Where nothing says which type is wanted.
            (
                "log.info(\"seen\", sum: «amounts.sumIn(Usd)» ?? Money(0, Usd))",
                still_in_result("Money<Currency>"),
            ),
            (
                "log.info(\"seen\", n: «json.parse<number>(text)» ?? 0)",
                still_in_result("number"),
            ),
            (
                "log.info(\"seen\", sum: amounts.sumIn(Usd)?, n: json.parse<number>(text)?)",
                vec![],
            ),
            (
                "log.info(\"seen\", n: match (json.parse<number>(text)) { Ok(value) => value; Err(e) => 0 })",
                vec![],
            ),
            // One that may be `null`, and is of another type.
            ("number n = «word» ?? 0", far_off("string?", "number?")),
            (
                "log.info(\"seen\", n: «word ?? 1»)",
                neither_fits("string", "number"),
            ),
            (
                "log.info(\"seen\", n: «last ?? 0»)",
                neither_fits("Result<number, DecodeError>", "number"),
            ),
            ("log.info(\"seen\", ok: (last ?? Ok(0)) is Ok)", vec![]),
        ],
    );
}
