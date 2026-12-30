//! What a class or an interface has from the one that it extends: of the same file, of another binding file, of a
//! package, or JavaScript's `Error` (Compiler → 11. Type checking → At a package's and a binding file's boundary).

use laros_diagnostics::messages::T015;

use crate::programs::{Says, does_not_fit};

use super::REFUSALS;
use super::classes_of_a_binding_file::no_member;

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

/// "And the `message` of every `Error`."
#[test]
fn an_error_has_the_fields_of_every_error_of_javascript() {
    REFUSALS.assert_types(&[(
        "function string show(PayError failed) { return \"@{failed.kind} @{failed.message} @{failed.stack ?? failed.name}\" }",
        &[
            "failed: PayError",
            "failed.kind: string",
            "failed: PayError",
            "failed.message: string",
            "failed: PayError",
            "failed.stack: string?",
            "failed: PayError",
            "failed.name: string",
            "failed.stack ?? failed.name: string",
            "\"@{failed.kind} @{failed.message} @{failed.stack ?? failed.name}\": string",
        ],
    )]);
    // "`undefined` and an optional property are `null`", and what caused an error is anything.
    REFUSALS.assert_types(&[(
        "function JsValue? show(PayError failed) { return failed.cause }",
        &["failed: PayError", "failed.cause: JsValue?"],
    )]);
    REFUSALS.assert_mistakes(vec![
        (
            "function number show(PayError failed) { return «failed.message» }",
            mismatch("string", "number"),
            "function number show(PayError failed) { return failed.message.length }",
        ),
        (
            "function string show(PayError failed) { return «failed.reason» }",
            no_member("PayError", "reason"),
            "function string show(PayError failed) { return failed.message }",
        ),
    ]);
}

#[test]
fn a_class_has_what_the_one_that_it_extends_has() {
    REFUSALS.assert_types(&[
        // In the same file, two steps up to `Error`.
        (
            "function string show(OldSlug old) { return \"@{old.year} @{old.slug} @{old.message}\" }",
            &[
                "old: OldSlug",
                "old.year: number",
                "old: OldSlug",
                "old.slug: string",
                "old: OldSlug",
                "old.message: string",
                "\"@{old.year} @{old.slug} @{old.message}\": string",
            ],
        ),
        // In another file, with a field that the constructor declares there, and `Error` behind it.
        (
            "function string show(OutOfStock out) { return \"@{out.left} @{out.code} @{out.detail ?? out.message}\" }",
            &[
                "out: OutOfStock",
                "out.left: number",
                "out: OutOfStock",
                "out.code: string",
                "out: OutOfStock",
                "out.detail: string?",
                "out: OutOfStock",
                "out.message: string",
                "out.detail ?? out.message: string",
                "\"@{out.left} @{out.code} @{out.detail ?? out.message}\": string",
            ],
        ),
        // "A method that returns `this` returns the class."
        (
            "function Result<OutOfStock, JsError> show(OutOfStock out) { return out.again() }",
            &["out: OutOfStock", "out.again(): Result<OutOfStock, JsError>"],
        ),
        // `extends base.ShopError`, of a file that's imported whole.
        (
            "function number show(Returned back) { return back.status }",
            &["back: Returned", "back.status: number"],
        ),
        // It says anew what `detail` is, which is a `string?` in the other file.
        (
            "function string show(Returned back) { return back.detail }",
            &["back: Returned", "back.detail: string"],
        ),
        // Two steps up in the other file.
        (
            "function string show(Lost lost) { return \"@{lost.place} @{lost.days} @{lost.code}\" }",
            &[
                "lost: Lost",
                "lost.place: string",
                "lost: Lost",
                "lost.days: number",
                "lost: Lost",
                "lost.code: string",
                "\"@{lost.place} @{lost.days} @{lost.code}\": string",
            ],
        ),
        // Of a package.
        (
            "function Result<Sales, JsError> show(Sales sales) { return sales.resize(sales.width + sales.year) }",
            &[
                "sales: Sales",
                "sales: Sales",
                "sales.width: number",
                "sales: Sales",
                "sales.year: number",
                "sales.width + sales.year: number",
                "sales.resize(sales.width + sales.year): Result<Sales, JsError>",
            ],
        ),
        // An interface that extends one of another file.
        (
            "function Result<string, JsError> show(Printed print) { return if (print.name == \"\") Ok(\"@{print.size}\") else print.print() }",
            &[
                "print: Printed",
                "print.name: string",
                "\"\": string",
                "print.name == \"\": boolean",
                "print: Printed",
                "print.size: number",
                "\"@{print.size}\": string",
                "Ok(\"@{print.size}\"): Result<string, JsError>",
                "print: Printed",
                "print.print(): Result<string, JsError>",
                "if (print.name == \"\") Ok(\"@{print.size}\") else print.print(): Result<string, JsError>",
            ],
        ),
        // The one of the other file may have any name: `[more: string]: unknown`.
        (
            "function JsValue show(Luggage luggage) { return luggage.colour }",
            &["luggage: Luggage", "luggage.colour: JsValue"],
        ),
    ]);
}

/// `Shelf extends Pages<string>`, and `Rows<Item> extends Pages<Item[]>`.
#[test]
fn a_class_of_another_file_is_given_its_type_arguments() {
    REFUSALS.assert_types(&[
        (
            "function List<string> show(Shelf shelf) { return shelf.items }",
            &["shelf: Shelf", "shelf.items: List<string>"],
        ),
        (
            "function Result<List<number>?, JsError> show(Rows<number> rows) { return rows.first() }",
            &[
                "rows: Rows<number>",
                "rows.first(): Result<List<number>?, JsError>",
            ],
        ),
        // `beside<U>` has a type parameter of its own behind the one of its class.
        (
            "function Result<string, JsError> show(Rows<number> rows) { return rows.beside(\"tea\").right }",
            &[
                "rows: Rows<number>",
                "\"tea\": string",
                "rows.beside(\"tea\"): Both<List<number>, string>",
                "rows.beside(\"tea\").right: Result<string, JsError>",
            ],
        ),
    ]);
    REFUSALS.assert_right(&[
        "function void show(Shelf shelf) { for (string title of shelf) { string same = title } }",
        "function Result<void, JsError> show(Shelf shelf) { return shelf.add(\"tea\", \"milk\") }",
    ]);
    REFUSALS.assert_mistakes(vec![
        (
            "function List<number> show(Shelf shelf) { return «shelf.items» }",
            mismatch("List<string>", "List<number>"),
            "function List<string> show(Shelf shelf) { return shelf.items }",
        ),
        (
            "function Result<number?, JsError> show(Rows<number> rows) { return «rows.first()» }",
            mismatch("Result<List<number>?, JsError>", "Result<number?, JsError>"),
            "function number show(Rows<number> rows) { return rows.widest }",
        ),
        (
            "function Result<void, JsError> show(Shelf shelf) { return shelf.add(«5») }",
            mismatch("number", "string"),
            "function Result<void, JsError> show(Shelf shelf) { return shelf.add(\"5\") }",
        ),
    ]);
}

#[test]
fn a_name_that_neither_a_class_nor_the_one_that_it_extends_has_is_an_error() {
    REFUSALS.assert_mistakes(vec![
        (
            "function string show(OldSlug old) { return «old.reason» }",
            no_member("OldSlug", "reason"),
            "function string show(OldSlug old) { return old.slug }",
        ),
        (
            "function string show(OutOfStock out) { return «out.nope» }",
            no_member("OutOfStock", "nope"),
            "function string show(OutOfStock out) { return out.code }",
        ),
        // `private` and `protected` in the other file.
        (
            "function string show(OutOfStock out) { return «out.secret» }",
            no_member("OutOfStock", "secret"),
            "function string? show(OutOfStock out) { return out.detail }",
        ),
        (
            "function Result<void, JsError> show(OutOfStock out) { return «out.log»() }",
            no_member("OutOfStock", "log"),
            "function Result<string, JsError> show(OutOfStock out) { return out.explain() }",
        ),
        (
            "function string show(Returned back) { return «back.nope» }",
            no_member("Returned", "nope"),
            "function string show(Returned back) { return back.code }",
        ),
        (
            "function string show(Sales sales) { return «sales.nope» }",
            no_member("Sales", "nope"),
            "function number show(Sales sales) { return sales.year }",
        ),
        (
            "function string show(Printed print) { return «print.nope» }",
            no_member("Printed", "nope"),
            "function string show(Printed print) { return print.name }",
        ),
        // What's there has its type.
        (
            "function number show(OutOfStock out) { return «out.code» }",
            mismatch("string", "number"),
            "function number show(OutOfStock out) { return out.left }",
        ),
        (
            "function number show(Printed print) { return «print.name» }",
            mismatch("string", "number"),
            "function number show(Printed print) { return print.size }",
        ),
    ]);
}

/// "Its own constructor", or that of the class above it. JavaScript's `Error` takes a message.
#[test]
fn a_class_without_a_constructor_is_made_as_the_one_that_it_extends() {
    REFUSALS.assert_types(&[
        (
            "function Result<OldSlug, JsError> show() { return OldSlug(\"tea\") }",
            &[
                "\"tea\": string",
                "OldSlug(\"tea\"): Result<OldSlug, JsError>",
            ],
        ),
        (
            "function Result<PayError, JsError> show() { return PayError(\"No money\") }",
            &[
                "\"No money\": string",
                "PayError(\"No money\"): Result<PayError, JsError>",
            ],
        ),
    ]);
    REFUSALS.assert_right(&[
        "function Result<PayError, JsError> show() { return PayError() }",
        "function Result<OutOfStock, JsError> show() { return OutOfStock(\"tea\") }",
        "function Result<Shelf, JsError> show() { return Shelf(\"tea\") }",
        // What's on the class above is on this one too.
        "function Result<SlugTaken, JsError> show() { return OldSlug.of(\"tea\") }",
    ]);
    REFUSALS.assert_mistakes(vec![
        (
            "function Result<OldSlug, JsError> show() { return OldSlug(«5») }",
            mismatch("number", "string"),
            "function Result<OldSlug, JsError> show() { return OldSlug(\"5\") }",
        ),
        (
            "function Result<OldSlug, JsError> show() { return «OldSlug()» }",
            T015::MissingArg {
                callee: "OldSlug",
                name: "slug",
            }
            .into(),
            "function Result<OldSlug, JsError> show() { return OldSlug(\"tea\") }",
        ),
        (
            "function Result<PayError, JsError> show() { return PayError(«5») }",
            mismatch("number", "string?"),
            "function Result<PayError, JsError> show() { return PayError(\"5\") }",
        ),
    ]);
}

/// "A subclass fits where its parent is expected", and a class fits a record of yours by its fields.
#[test]
fn a_class_goes_where_the_one_that_it_extends_is_expected() {
    REFUSALS.assert_right(&[
        "function Result<void, JsError> show(OldSlug old) { return report(old) }",
        "function Result<void, JsError> show(OutOfStock out) { return log(out) }",
        "function Result<void, JsError> show(Returned back) { return log(back) }",
        "function Result<number, JsError> show(Square square) { return area(square) }",
        "function Chart show(Sales sales) { return sales }",
        "function Pages<string> show(Shelf shelf) { return shelf }",
        "function List<ShopError> show(OutOfStock out, Returned back) { return [out, back] }",
        "function Taken show(SlugTaken taken) { return taken }",
    ]);
    REFUSALS.assert_mistakes(vec![
        (
            "function Result<void, JsError> show(PayError failed) { return report(«failed») }",
            mismatch("PayError", "SlugTaken"),
            "function Result<void, JsError> show(SlugTaken taken) { return report(taken) }",
        ),
        // The other way round.
        (
            "function OldSlug show(SlugTaken taken) { return «taken» }",
            mismatch("SlugTaken", "OldSlug"),
            "function SlugTaken show(OldSlug old) { return old }",
        ),
        (
            "function Result<void, JsError> show(SlugTaken taken) { return log(«taken») }",
            mismatch("SlugTaken", "ShopError"),
            "function Result<void, JsError> show(OutOfStock out) { return log(out) }",
        ),
        (
            "function Pages<number> show(Shelf shelf) { return «shelf» }",
            mismatch("Shelf", "Pages<number>"),
            "function Pages<string> show(Shelf shelf) { return shelf }",
        ),
    ]);
}

/// `extends mix(ShopError)`: only TypeScript knows what that is, so any name may be there. Two classes that extend each
/// other are refused by TypeScript, and Laros comes to an end with them.
#[test]
fn a_class_whose_parent_nobody_knows_keeps_what_it_writes() {
    REFUSALS.assert_types(&[
        (
            "function string show(Mixed mixed) { return mixed.own }",
            &["mixed: Mixed", "mixed.own: string"],
        ),
        (
            "function string show(Mixed mixed) { return mixed.code }",
            &["mixed: Mixed", "mixed.code: Unknown"],
        ),
        // Its parent is in the other file, and that one's is anybody's guess.
        (
            "function string show(Retried retried) { return retried.trace }",
            &["retried: Retried", "retried.trace: string"],
        ),
        (
            "function string show(Retried retried) { return retried.code }",
            &["retried: Retried", "retried.code: Unknown"],
        ),
        (
            "function string show(Right right) { return right.there }",
            &["right: Right", "right.there: string"],
        ),
        (
            "function string show(Right right) { return right.here }",
            &["right: Right", "right.here: string"],
        ),
    ]);
    REFUSALS.assert_mistakes(vec![(
        "function number show(Mixed mixed) { return «mixed.own» }",
        mismatch("string", "number"),
        "function string show(Mixed mixed) { return mixed.own }",
    )]);
}
