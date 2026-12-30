//! `items.map((Item i) => Ok(check(i)?))`: `Ok` and `Err` are `Result`'s where nothing names a union, and the `?`
//! returns an `Err` from the lambda. It "doesn't say whose a bare case is" (Language specification → Expressions →
//! Lambdas, rule 5), so one of the cases of the error names its union.

use laros_diagnostics::messages::{T010, T013, T019};

use super::OF_A_LIST;
use crate::programs::{Says, assert_rows};

/// "items.map((Item i) => Ok(check(i)?))       <!-- the same type: the ? returns the Err from the lambda -->"
#[test]
fn a_lambda_with_a_try_gives_a_result_with_its_error() {
    assert_rows(
        OF_A_LIST,
        &[
            (
                "items.map((Item i) => Ok(check(i)?))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "(Item i) => Ok(check(i)?): (Item) => Result<Line, LineError>",
                    "items.map((Item i) => Ok(check(i)?)): List<Result<Line, LineError>>",
                ],
            ),
            // The order never matters: the `?` stands in the last branch, in the middle one, and in the first.
            (
                "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Err(TooMany(1)) else Ok(check(i)?))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "LineError: no type",
                    "LineError.Empty: LineError",
                    "Err(LineError.Empty): Result<Line, LineError>",
                    "i: Item",
                    "i.count: number",
                    "1: number",
                    "i.count == 1: boolean",
                    "1: number",
                    "TooMany(1): LineError",
                    "Err(TooMany(1)): Result<Line, LineError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "if (i.count == 1) Err(TooMany(1)) else Ok(check(i)?): Result<Line, LineError>",
                    "if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Err(TooMany(1)) else Ok(check(i)?): Result<Line, LineError>",
                    "(Item i) => if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Err(TooMany(1)) else Ok(check(i)?): (Item) => Result<Line, LineError>",
                    "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Err(TooMany(1)) else Ok(check(i)?)): List<Result<Line, LineError>>",
                ],
            ),
            (
                "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Ok(check(i)?) else Err(TooMany(1)))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "LineError: no type",
                    "LineError.Empty: LineError",
                    "Err(LineError.Empty): Result<Line, LineError>",
                    "i: Item",
                    "i.count: number",
                    "1: number",
                    "i.count == 1: boolean",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "1: number",
                    "TooMany(1): LineError",
                    "Err(TooMany(1)): Result<Line, LineError>",
                    "if (i.count == 1) Ok(check(i)?) else Err(TooMany(1)): Result<Line, LineError>",
                    "if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Ok(check(i)?) else Err(TooMany(1)): Result<Line, LineError>",
                    "(Item i) => if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Ok(check(i)?) else Err(TooMany(1)): (Item) => Result<Line, LineError>",
                    "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else if (i.count == 1) Ok(check(i)?) else Err(TooMany(1))): List<Result<Line, LineError>>",
                ],
            ),
            (
                "items.map((Item i) => if (i.count == 0) Ok(check(i)?) else if (i.count == 1) Err(TooMany(1)) else Err(LineError.Empty))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "i: Item",
                    "i.count: number",
                    "1: number",
                    "i.count == 1: boolean",
                    "1: number",
                    "TooMany(1): LineError",
                    "Err(TooMany(1)): Result<Line, LineError>",
                    "LineError: no type",
                    "LineError.Empty: LineError",
                    "Err(LineError.Empty): Result<Line, LineError>",
                    "if (i.count == 1) Err(TooMany(1)) else Err(LineError.Empty): Result<Line, LineError>",
                    "if (i.count == 0) Ok(check(i)?) else if (i.count == 1) Err(TooMany(1)) else Err(LineError.Empty): Result<Line, LineError>",
                    "(Item i) => if (i.count == 0) Ok(check(i)?) else if (i.count == 1) Err(TooMany(1)) else Err(LineError.Empty): (Item) => Result<Line, LineError>",
                    "items.map((Item i) => if (i.count == 0) Ok(check(i)?) else if (i.count == 1) Err(TooMany(1)) else Err(LineError.Empty)): List<Result<Line, LineError>>",
                ],
            ),
            (
                "items.map((Item i) => match (i.count) {\n0 => Err(LineError.Empty)\n1 => Ok(check(i)?)\n_ => Err(TooMany(i.count))\n})",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "LineError: no type",
                    "LineError.Empty: LineError",
                    "Err(LineError.Empty): Result<Line, LineError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "i: Item",
                    "i.count: number",
                    "TooMany(i.count): LineError",
                    "Err(TooMany(i.count)): Result<Line, LineError>",
                    "match (i.count) { 0 => Err(LineError.Empty) 1 => Ok(check(i)?) _ => Err(TooMany(i.count)) }: Result<Line, LineError>",
                    "(Item i) => match (i.count) { 0 => Err(LineError.Empty) 1 => Ok(check(i)?) _ => Err(TooMany(i.count)) }: (Item) => Result<Line, LineError>",
                    "items.map((Item i) => match (i.count) { 0 => Err(LineError.Empty) 1 => Ok(check(i)?) _ => Err(TooMany(i.count)) }): List<Result<Line, LineError>>",
                ],
            ),
            (
                "items.map((Item i) => match (i.count) {\n0 => { return Err(LineError.Refused) }\n_ => Ok(check(i)?)\n})",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "LineError: no type",
                    "LineError.Refused: LineError",
                    "Err(LineError.Refused): Result<Line, LineError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "match (i.count) { 0 => { return Err(LineError.Refused) } _ => Ok(check(i)?) }: Result<Line, LineError>",
                    "(Item i) => match (i.count) { 0 => { return Err(LineError.Refused) } _ => Ok(check(i)?) }: (Item) => Result<Line, LineError>",
                    "items.map((Item i) => match (i.count) { 0 => { return Err(LineError.Refused) } _ => Ok(check(i)?) }): List<Result<Line, LineError>>",
                ],
            ),
            (
                "items.map((Item i) => {\nif (i.count == 0) { return Err(LineError.Refused) }\nOk(check(i)?)\n})",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "LineError: no type",
                    "LineError.Refused: LineError",
                    "Err(LineError.Refused): Result<Line, LineError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "(Item i) => { if (i.count == 0) { return Err(LineError.Refused) } Ok(check(i)?) }: (Item) => Result<Line, LineError>",
                    "items.map((Item i) => { if (i.count == 0) { return Err(LineError.Refused) } Ok(check(i)?) }): List<Result<Line, LineError>>",
                ],
            ),
            (
                "items.map((Item i) => {\nif (i.count == 0) { return Err(LineError.Refused) }\nif (i.count > 9) { return Err(TooMany(9)) }\nOk(check(i)?)\n})",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "LineError: no type",
                    "LineError.Refused: LineError",
                    "Err(LineError.Refused): Result<Line, LineError>",
                    "i: Item",
                    "i.count: number",
                    "9: number",
                    "i.count > 9: boolean",
                    "9: number",
                    "TooMany(9): LineError",
                    "Err(TooMany(9)): Result<Line, LineError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "(Item i) => { if (i.count == 0) { return Err(LineError.Refused) } if (i.count > 9) { return Err(TooMany(9)) } Ok(check(i)?) }: (Item) => Result<Line, LineError>",
                    "items.map((Item i) => { if (i.count == 0) { return Err(LineError.Refused) } if (i.count > 9) { return Err(TooMany(9)) } Ok(check(i)?) }): List<Result<Line, LineError>>",
                ],
            ),
            (
                "items.map((Item i) => {\nif (i.count == 0) { return Ok(check(i)?) }\nErr(LineError.Refused)\n})",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "LineError: no type",
                    "LineError.Refused: LineError",
                    "Err(LineError.Refused): Result<Line, LineError>",
                    "(Item i) => { if (i.count == 0) { return Ok(check(i)?) } Err(LineError.Refused) }: (Item) => Result<Line, LineError>",
                    "items.map((Item i) => { if (i.count == 0) { return Ok(check(i)?) } Err(LineError.Refused) }): List<Result<Line, LineError>>",
                ],
            ),
        ],
        vec![
            (
                "items.map(«(Item i) => check(i)?»)",
                vec![T019::LambdaMixedResult { ok: "Line" }.into()],
            ),
            // Nothing says whose `Empty` is, and one that's written with its union says it for the others.
            (
                "items.map((Item i) => if (i.count == 0) Err(«Refused») else Ok(check(i)?))",
                vec![whose("Refused")],
            ),
            (
                "items.map((Item i) => {\nif (i.count == 0) { return Err(«Refused») }\nOk(check(i)?)\n})",
                vec![whose("Refused")],
            ),
            (
                "items.map((Item i) => if (i.count == 0) Err(«Empty») else Ok(i))",
                vec![whose("Empty")],
            ),
            // Nothing says the type of the error.
            (
                "«items.map((Item i) => Ok(i))»",
                vec![
                    T013::UninferredTypeParam {
                        callee: "map",
                        param: "U",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// A value waits for the others to say the type of the error, and is read with what a test said where it stands.
#[test]
fn a_try_behind_a_test_for_null_reads_the_tested_value() {
    let may_be_null = T010::MaybeNull { found: "string?" }.into();
    assert_rows(
        OF_A_LIST,
        &[(
            "items.map((Item i) => {\nif (i.note != null) { return Ok(short(i.note)?) }\nErr(LineError.Refused)\n})",
            &[
                "items: List<Item>",
                "i: Item",
                "i.note: string?",
                "null: string?",
                "i.note != null: boolean",
                "i: Item",
                "i.note: string",
                "short(i.note): Result<string, LineError>",
                "short(i.note)?: string",
                "Ok(short(i.note)?): Result<string, LineError>",
                "LineError: no type",
                "LineError.Refused: LineError",
                "Err(LineError.Refused): Result<string, LineError>",
                "(Item i) => { if (i.note != null) { return Ok(short(i.note)?) } Err(LineError.Refused) }: (Item) => Result<string, LineError>",
                "items.map((Item i) => { if (i.note != null) { return Ok(short(i.note)?) } Err(LineError.Refused) }): List<Result<string, LineError>>",
            ],
        )],
        vec![(
            "items.map((Item i) => {\nif (i.count == 0) { return Ok(short(«i.note»)?) }\nErr(LineError.Refused)\n})",
            vec![may_be_null],
        )],
    );
}

fn whose(case: &'static str) -> Says {
    T010::UnreadableBareCase { case }.into()
}

/// Where several say a type, it's "the one type among their own types that every one fits" (Types → The expected type,
/// rule 3).
#[test]
fn each_error_that_leaves_a_lambda_fits_the_one_type_of_its_result() {
    assert_rows(
        OF_A_LIST,
        &[
            // A `LineError` fits a `Broken`.
            (
                "items.map((Item i) => Ok(later(check(i)?)?))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "later(check(i)?): Result<Line, Broken>",
                    "later(check(i)?)?: Line",
                    "Ok(later(check(i)?)?): Result<Line, Broken>",
                    "(Item i) => Ok(later(check(i)?)?): (Item) => Result<Line, Broken>",
                    "items.map((Item i) => Ok(later(check(i)?)?)): List<Result<Line, Broken>>",
                ],
            ),
            (
                "items.map((Item i) => if (i.count == 0) (if (i.name == \"\") Ok(check(i)?) else Err(LineError.Empty)) else Ok(check(i)?))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "i: Item",
                    "i.name: string",
                    "\"\": string",
                    "i.name == \"\": boolean",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "LineError: no type",
                    "LineError.Empty: LineError",
                    "Err(LineError.Empty): Result<Line, LineError>",
                    "if (i.name == \"\") Ok(check(i)?) else Err(LineError.Empty): Result<Line, LineError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "Ok(check(i)?): Result<Line, LineError>",
                    "if (i.count == 0) (if (i.name == \"\") Ok(check(i)?) else Err(LineError.Empty)) else Ok(check(i)?): Result<Line, LineError>",
                    "(Item i) => if (i.count == 0) (if (i.name == \"\") Ok(check(i)?) else Err(LineError.Empty)) else Ok(check(i)?): (Item) => Result<Line, LineError>",
                    "items.map((Item i) => if (i.count == 0) (if (i.name == \"\") Ok(check(i)?) else Err(LineError.Empty)) else Ok(check(i)?)): List<Result<Line, LineError>>",
                ],
            ),
            // Neither error of the two `?` has a place for the other, and an `AppError` has one for both.
            (
                "items.map((Item i) => {\nif (i.count == 0) { return Err(AppError.Closed) }\nOk(send(check(i)?)?)\n})",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "AppError: no type",
                    "AppError.Closed: AppError",
                    "Err(AppError.Closed): Result<Line, AppError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "send(check(i)?): Result<Line, SendError>",
                    "send(check(i)?)?: Line",
                    "Ok(send(check(i)?)?): Result<Line, AppError>",
                    "(Item i) => { if (i.count == 0) { return Err(AppError.Closed) } Ok(send(check(i)?)?) }: (Item) => Result<Line, AppError>",
                    "items.map((Item i) => { if (i.count == 0) { return Err(AppError.Closed) } Ok(send(check(i)?)?) }): List<Result<Line, AppError>>",
                ],
            ),
            // The type in front says it for the `Err` and for the `?`.
            (
                "List<Result<Line, Broken>> lines = items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(later(check(i)?)?))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "LineError: no type",
                    "LineError.Empty: LineError",
                    "Err(LineError.Empty): Result<Line, Broken>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "check(i)?: Line",
                    "later(check(i)?): Result<Line, Broken>",
                    "later(check(i)?)?: Line",
                    "Ok(later(check(i)?)?): Result<Line, Broken>",
                    "if (i.count == 0) Err(LineError.Empty) else Ok(later(check(i)?)?): Result<Line, Broken>",
                    "(Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(later(check(i)?)?): (Item) => Result<Line, Broken>",
                    "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(later(check(i)?)?)): List<Result<Line, Broken>>",
                ],
            ),
        ],
        vec![
            (
                "items.map((Item i) => Ok(«send(check(i)?)?»))",
                vec![
                    T019::ErrMismatch {
                        found: "SendError",
                        expected: "LineError",
                    }
                    .into(),
                ],
            ),
            (
                "items.map((Item i) => if (i.count == 0) Ok(check(i)?) else Ok(«send(Line { text: i.name, count: 1 })?»))",
                vec![
                    T019::ErrMismatch {
                        found: "SendError",
                        expected: "LineError",
                    }
                    .into(),
                ],
            ),
            // The `Err` that's written says the error, as beside another `Err`.
            (
                "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(«later(check(i)?)?»))",
                vec![
                    T019::ErrMismatch {
                        found: "Broken",
                        expected: "LineError",
                    }
                    .into(),
                ],
            ),
            // The `Ok`s beside a mistake have no error of their own.
            (
                "items.map((Item i) => if (i.count == 0) (if (i.name == \"\") Ok(check(i)?) else Err(«Empty»)) else Ok(check(i)?))",
                vec![whose("Empty")],
            ),
            // Neither `?` says whose they are.
            (
                "items.map((Item i) => if (i.count == 0) (if (i.name == \"\") Err(«Empty») else Ok(check(i)?)) else if (i.count == 1) Err(«Late») else Ok(later(check(i)?)?))",
                vec![whose("Empty"), whose("Late")],
            ),
        ],
    );
}

#[test]
fn a_try_leaves_the_lambda_it_stands_in_and_not_the_one_around_it() {
    assert_rows(
        OF_A_LIST,
        &[
            (
                "items.map((Item i) => items.map((Item other) => Ok(check(other)?)))",
                &[
                    "items: List<Item>",
                    "items: List<Item>",
                    "other: Item",
                    "check(other): Result<Line, LineError>",
                    "check(other)?: Line",
                    "Ok(check(other)?): Result<Line, LineError>",
                    "(Item other) => Ok(check(other)?): (Item) => Result<Line, LineError>",
                    "items.map((Item other) => Ok(check(other)?)): List<Result<Line, LineError>>",
                    "(Item i) => items.map((Item other) => Ok(check(other)?)): (Item) => List<Result<Line, LineError>>",
                    "items.map((Item i) => items.map((Item other) => Ok(check(other)?))): List<List<Result<Line, LineError>>>",
                ],
            ),
            (
                "items.map((Item i) => items.map((Item other) => Ok(check(other)?)).length)",
                &[
                    "items: List<Item>",
                    "items: List<Item>",
                    "other: Item",
                    "check(other): Result<Line, LineError>",
                    "check(other)?: Line",
                    "Ok(check(other)?): Result<Line, LineError>",
                    "(Item other) => Ok(check(other)?): (Item) => Result<Line, LineError>",
                    "items.map((Item other) => Ok(check(other)?)): List<Result<Line, LineError>>",
                    "items.map((Item other) => Ok(check(other)?)).length: number",
                    "(Item i) => items.map((Item other) => Ok(check(other)?)).length: (Item) => number",
                    "items.map((Item i) => items.map((Item other) => Ok(check(other)?)).length): List<number>",
                ],
            ),
        ],
        vec![(
            "items.map(«(Item i) => items.map((Item other) => Ok(check(other)?)).length + (check(i)?).count»)",
            vec![T019::LambdaMixedResult { ok: "number" }.into()],
        )],
    );
}
