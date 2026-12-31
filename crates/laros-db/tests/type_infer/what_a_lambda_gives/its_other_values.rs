//! Values that can't say their own type, like `null`, `[]` and `Err(Refused)`, are read by the type of the lambda's
//! others, and a `null` among them makes it a `T?`.

use laros_diagnostics::messages::{T010, T019};

use super::OF_A_LIST;
use crate::programs::{assert_rows, does_not_fit};

/// "So `items.map((Item i) => if (i.done) null else i.name)` is a `List<string?>`."
#[test]
fn a_null_among_the_values_of_a_lambda_makes_the_type_nullable() {
    assert_rows(
        OF_A_LIST,
        &[
            (
                "number many = items.map((Item i) => if (i.count == 0) null else i.name).length",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "null: string?",
                    "i: Item",
                    "i.name: string",
                    "if (i.count == 0) null else i.name: string?",
                    "(Item i) => if (i.count == 0) null else i.name: (Item) => string?",
                    "items.map((Item i) => if (i.count == 0) null else i.name): List<string?>",
                    "items.map((Item i) => if (i.count == 0) null else i.name).length: number",
                ],
            ),
            (
                "number many = items.map((Item i) => {\nif (i.count == 0) { return i.name }\nnull\n}).length",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "i: Item",
                    "i.name: string",
                    "null: string?",
                    "(Item i) => { if (i.count == 0) { return i.name } null }: (Item) => string?",
                    "items.map((Item i) => { if (i.count == 0) { return i.name } null }): List<string?>",
                    "items.map((Item i) => { if (i.count == 0) { return i.name } null }).length: number",
                ],
            ),
            // What it's mostly for.
            (
                "List<string> names = items.map((Item i) => if (i.count == 0) null else i.name).withoutNulls()",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "null: string?",
                    "i: Item",
                    "i.name: string",
                    "if (i.count == 0) null else i.name: string?",
                    "(Item i) => if (i.count == 0) null else i.name: (Item) => string?",
                    "items.map((Item i) => if (i.count == 0) null else i.name): List<string?>",
                    "items.map((Item i) => if (i.count == 0) null else i.name).withoutNulls(): List<string>",
                ],
            ),
            (
                "items.map((Item i) => match (i.count) {\n0 => null\n_ => check(i)\n})",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "null: Result<Line, LineError>?",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "match (i.count) { 0 => null _ => check(i) }: Result<Line, LineError>?",
                    "(Item i) => match (i.count) { 0 => null _ => check(i) }: (Item) => Result<Line, LineError>?",
                    "items.map((Item i) => match (i.count) { 0 => null _ => check(i) }): List<Result<Line, LineError>?>",
                ],
            ),
        ],
        vec![],
    );
}

#[test]
fn a_value_that_cannot_say_its_own_type_takes_that_of_the_lambdas_other_values() {
    assert_rows(
        OF_A_LIST,
        &[
            (
                "items.map((Item i) => if (i.count == 0) Err(Refused) else check(i))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "Refused: LineError",
                    "Err(Refused): Result<Line, LineError>",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "if (i.count == 0) Err(Refused) else check(i): Result<Line, LineError>",
                    "(Item i) => if (i.count == 0) Err(Refused) else check(i): (Item) => Result<Line, LineError>",
                    "items.map((Item i) => if (i.count == 0) Err(Refused) else check(i)): List<Result<Line, LineError>>",
                ],
            ),
            (
                "number many = items.map((Item i) => {\nif (i.count == 0) { return [] }\n[i.name]\n}).length",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "[]: List<string>",
                    "i: Item",
                    "i.name: string",
                    "[i.name]: List<string>",
                    "(Item i) => { if (i.count == 0) { return [] } [i.name] }: (Item) => List<string>",
                    "items.map((Item i) => { if (i.count == 0) { return [] } [i.name] }): List<List<string>>",
                    "items.map((Item i) => { if (i.count == 0) { return [] } [i.name] }).length: number",
                ],
            ),
            (
                "number many = items.map((Item i) => if (i.count == 0) [] else [i.name]).length",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "[]: List<string>",
                    "i: Item",
                    "i.name: string",
                    "[i.name]: List<string>",
                    "if (i.count == 0) [] else [i.name]: List<string>",
                    "(Item i) => if (i.count == 0) [] else [i.name]: (Item) => List<string>",
                    "items.map((Item i) => if (i.count == 0) [] else [i.name]): List<List<string>>",
                    "items.map((Item i) => if (i.count == 0) [] else [i.name]).length: number",
                ],
            ),
            (
                "number many = items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(i)).length",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "LineError: no type",
                    "LineError.Empty: LineError",
                    "Err(LineError.Empty): Result<Item, LineError>",
                    "i: Item",
                    "Ok(i): Result<Item, LineError>",
                    "if (i.count == 0) Err(LineError.Empty) else Ok(i): Result<Item, LineError>",
                    "(Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(i): (Item) => Result<Item, LineError>",
                    "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(i)): List<Result<Item, LineError>>",
                    "items.map((Item i) => if (i.count == 0) Err(LineError.Empty) else Ok(i)).length: number",
                ],
            ),
            // What the declared type says counts for all of them.
            (
                "List<Result<Item, LineError>> found = items.map((Item i) => if (i.count == 0) Err(Empty) else Ok(i))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "Empty: LineError",
                    "Err(Empty): Result<Item, LineError>",
                    "i: Item",
                    "Ok(i): Result<Item, LineError>",
                    "if (i.count == 0) Err(Empty) else Ok(i): Result<Item, LineError>",
                    "(Item i) => if (i.count == 0) Err(Empty) else Ok(i): (Item) => Result<Item, LineError>",
                    "items.map((Item i) => if (i.count == 0) Err(Empty) else Ok(i)): List<Result<Item, LineError>>",
                ],
            ),
            (
                "List<Result<Line, LineError>?> found = items.map((Item i) => if (i.count == 0) null else check(i))",
                &[
                    "items: List<Item>",
                    "i: Item",
                    "i.count: number",
                    "0: number",
                    "i.count == 0: boolean",
                    "null: Result<Line, LineError>?",
                    "i: Item",
                    "check(i): Result<Line, LineError>",
                    "if (i.count == 0) null else check(i): Result<Line, LineError>?",
                    "(Item i) => if (i.count == 0) null else check(i): (Item) => Result<Line, LineError>?",
                    "items.map((Item i) => if (i.count == 0) null else check(i)): List<Result<Line, LineError>?>",
                ],
            ),
        ],
        vec![
            // The `null` makes it a `Result?`, and a `?` needs a `Result`.
            (
                "items.map(«(Item i) => if (i.count == 0) null else Ok(check(i)?)»)",
                vec![T019::LambdaMixedResult { ok: "Result?" }.into()],
            ),
            (
                "items.map((Item i) => {\nif (i.count == 0) { return Ok(«null») }\nOk(check(i)?)\n})",
                vec![does_not_fit("null", "Line").into()],
            ),
            (
                "items.map(«(Item i) => {\nif (i.count == 0) { return 1 }\ni.name\n}»)",
                vec![
                    T010::BranchJoinMismatch {
                        first: "number",
                        second: "string",
                    }
                    .into(),
                ],
            ),
        ],
    );
}
