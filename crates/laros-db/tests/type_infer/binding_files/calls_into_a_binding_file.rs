//! How a binding file's functions are called, by each form of import, what they take, and what they give: a `Result`,
//! "except … for a binding function marked `@nothrow`" (Compiler → 11. Type checking → At a package's and a binding
//! file's boundary; Language specification → Modules → Binding files, rule 2).

use laros_diagnostics::messages::{T014, T015, T019};

use crate::programs::{Says, does_not_fit};

use super::{DB, LIB};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn missing(callee: &'static str, name: &'static str) -> Says {
    T015::MissingArg { callee, name }.into()
}

#[test]
fn an_argument_has_to_fit_its_parameter() {
    DB.assert_types(&[
        // `note?: string` may be left out, and goes by its place where it's given.
        (
            "@reads(Shop) function string load(List<Line> lines) { return addOrder(conn, \"c1\", [{ product: \"tea\", count: 2 }])? }",
            &[
                "conn: Database",
                "\"c1\": string",
                "\"tea\": string",
                "2: number",
                "{ product: \"tea\", count: 2 }: LineRow",
                "[{ product: \"tea\", count: 2 }]: List<LineRow>",
                "addOrder(conn, \"c1\", [{ product: \"tea\", count: 2 }]): Result<string, JsError>",
                "addOrder(conn, \"c1\", [{ product: \"tea\", count: 2 }])?: string",
            ],
        ),
        (
            "@reads(Shop) function string load() { return addOrder(conn, \"c1\", [], \"by post\")? }",
            &[
                "conn: Database",
                "\"c1\": string",
                "[]: List<LineRow>",
                "\"by post\": string",
                "addOrder(conn, \"c1\", [], \"by post\"): Result<string, JsError>",
                "addOrder(conn, \"c1\", [], \"by post\")?: string",
            ],
        ),
        // An amount goes in by its parts.
        (
            "@writes(Shop) function void load(Money<Inr> by) { setCredit(conn, \"c1\", { minor: by.minor, currency: by.currency.code })? }",
            &[
                "conn: Database",
                "\"c1\": string",
                "by: Money<Inr>",
                "by.minor: number",
                "by: Money<Inr>",
                "by.currency: Inr",
                "by.currency.code: string",
                "{ minor: by.minor, currency: by.currency.code }: Amount",
                "setCredit(conn, \"c1\", { minor: by.minor, currency: by.currency.code }): Result<void, JsError>",
                "setCredit(conn, \"c1\", { minor: by.minor, currency: by.currency.code })?: void",
            ],
        ),
    ]);
    DB.assert_mistakes(vec![
        (
            "@reads(Shop) function List<CustomerRow> load() { return «customers()»? }",
            missing("customers", "db"),
            "@reads(Shop) function List<CustomerRow> load() { return customers(conn)? }",
        ),
        (
            "@reads(Shop) function string load() { return «addOrder(conn, \"c1\")»? }",
            missing("addOrder", "lines"),
            "@reads(Shop) function string load() { return addOrder(conn, \"c1\", [])? }",
        ),
        (
            "@reads(Shop) function Customer? load(number id) { return customer(conn, «id»)? }",
            mismatch("number", "string"),
            "@reads(Shop) function Customer? load(number id) { return customer(conn, \"@{id}\")? }",
        ),
        (
            "@reads(Shop) function Customer? load(string id) { return customer(«\"shop.db\"», id)? }",
            mismatch("string", "Database"),
            "@reads(Shop) function Customer? load(string id) { return customer(connect(\"shop.db\")?, id)? }",
        ),
    ]);
}

#[test]
fn a_member_that_is_not_there_is_an_error() {
    let near = |ty, name, near| -> Says { T014::Near { ty, name, near }.into() };
    LIB.assert_mistakes(vec![
        (
            "function string show(CustomerRow row) { return «row.nmae» }",
            near("CustomerRow", "nmae", "name"),
            "function string show(CustomerRow row) { return row.name }",
        ),
        (
            "function string show(CustomerRow row) { return «row.phone» }",
            T014::NoSuchMember {
                ty: "CustomerRow",
                name: "phone",
            }
            .into(),
            "function string show(CustomerRow row) { return row.id }",
        ),
        // One of all that `import * as store` brings in.
        (
            "function string show() { return «store.slgu»(\"Green tea\") }",
            near("bindings/store.ts", "slgu", "slug"),
            "function string show() { return store.slug(\"Green tea\") }",
        ),
    ]);
}

#[test]
fn each_form_of_import_brings_in_the_same_functions() {
    LIB.assert_types(&[
        (
            "function Result<string, JsError> show() { return shout(\"tea\") }",
            &["\"tea\": string", "shout(\"tea\"): Result<string, JsError>"],
        ),
        // `import * as store`.
        (
            "function Result<string, JsError> show() { return store.shout(\"tea\") }",
            &[
                "store: bindings/store.ts",
                "\"tea\": string",
                "store.shout(\"tea\"): Result<string, JsError>",
            ],
        ),
        // `import total from …`.
        (
            "function Result<number, JsError> show(List<OrderRow> rows) { return total(rows) }",
            &[
                "rows: List<OrderRow>",
                "total(rows): Result<number, JsError>",
            ],
        ),
        // A value that's no function.
        (
            "function number show() { return limit + store.limit }",
            &[
                "limit: number",
                "store: bindings/store.ts",
                "store.limit: number",
                "limit + store.limit: number",
            ],
        ),
    ]);
}

/// "Its calls then return `T`, and a throw from it becomes a panic."
#[test]
fn a_function_marked_nothrow_gives_its_value_and_every_other_one_a_result() {
    LIB.assert_types(&[
        (
            "function string show() { return slug(\"Green tea\") }",
            &["\"Green tea\": string", "slug(\"Green tea\"): string"],
        ),
        (
            "function string show() { return store.slug(\"Green tea\").toUpperCase() }",
            &[
                "store: bindings/store.ts",
                "\"Green tea\": string",
                "store.slug(\"Green tea\"): string",
                "store.slug(\"Green tea\").toUpperCase(): string",
            ],
        ),
        (
            "function Result<string, JsError> show() { return Ok(shout(\"tea\")?) }",
            &[
                "\"tea\": string",
                "shout(\"tea\"): Result<string, JsError>",
                "shout(\"tea\")?: string",
                "Ok(shout(\"tea\")?): Result<string, JsError>",
            ],
        ),
    ]);
    LIB.assert_mistakes(vec![
        (
            "function string show() { return «shout(\"tea\")» }",
            T019::StillInResult { value: "string" }.into(),
            "function string show() { return slug(\"tea\") }",
        ),
        (
            "function Result<string, JsError> show() { return Ok(«slug(\"tea\")?») }",
            T019::OnPlainValue { found: "string" }.into(),
            "function Result<string, JsError> show() { return Ok(shout(\"tea\")?) }",
        ),
    ]);
}
