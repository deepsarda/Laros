//! A `Pii` or a `Password` goes to a package only after `reveal`, with one exception: a database gets a `Pii` as it is
//! (API reference → 4.1 `Pii<T>` → Database packages).

use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::DRAW;
use super::calls_in_a_database_file::DB;

const PEOPLE: InProject<'static> = InProject {
    before: "\
import Chart from \"chart-kit\"
import { measure } from \"chart-kit\"
record Person { string name; Pii<string> email }",
    ..DRAW
};

const STORED: InProject<'static> = InProject {
    before: "\
import Store from \"row-store\"
tag Prices
record Person { string name; Pii<string> email }
@reads()
function string plain(string text) { return text }
Store store = Store(\"prices.db\")
@writes(Prices)",
    ..DB
};

fn needs_reveal(inner: &'static str) -> Says {
    T010::LabelNeedsReveal { inner }.into()
}

#[test]
fn a_package_takes_no_personal_data() {
    PEOPLE.assert_mistakes(vec![
        (
            "function Result<number, JsError> draw(Person who) { return measure(«who.email») }",
            needs_reveal("string"),
            "function Result<number, JsError> draw(Person who) { return measure(who.name) }",
        ),
        // Text made with it has the label too.
        (
            "function Result<number, JsError> draw(Person who) { return measure(«\"Hi @{who.email}\"») }",
            needs_reveal("string"),
            "function Result<number, JsError> draw(Person who) { return measure(\"Hi @{who.name}\") }",
        ),
        (
            "function Result<Chart, JsError> draw(Person who) { return Chart({ kind: «who.email» }) }",
            needs_reveal("string"),
            "function Result<Chart, JsError> draw(Person who) { return Chart({ kind: who.name }) }",
        ),
        // Where the package takes anything.
        (
            "function Result<void, JsError> draw(Chart chart, Person who) { return chart.send(«who.email») }",
            needs_reveal("string"),
            "function Result<void, JsError> draw(Chart chart, Person who) { return chart.send(who.name) }",
        ),
    ]);
}

#[test]
fn a_database_takes_personal_data_as_it_is() {
    STORED.assert_types(&[
        (
            "function void load(Person who) { store.run(\"insert\", who.name, who.email)? }",
            &[
                "store: Store",
                "\"insert\": string",
                "who: Person",
                "who.name: string",
                "who: Person",
                "who.email: Pii<string>",
                "store.run(\"insert\", who.name, who.email): Result<Store.Done, JsError>",
                "store.run(\"insert\", who.name, who.email)?: Store.Done",
            ],
        ),
        // Inside of a list or a map too, and in a record in there.
        (
            "function void load(Person who) { store.run(\"insert\", [who.email, null], { \"who\": who, \"at\": 1 })? }",
            &[
                "store: Store",
                "\"insert\": string",
                "who: Person",
                "who.email: Pii<string>",
                "null: JsValue",
                "[who.email, null]: List<JsValue>",
                "\"who\": string",
                "who: Person",
                "\"at\": string",
                "1: number",
                "{ \"who\": who, \"at\": 1 }: Map<string, JsValue>",
                "store.run(\"insert\", [who.email, null], { \"who\": who, \"at\": 1 }): Result<Store.Done, JsError>",
                "store.run(\"insert\", [who.email, null], { \"who\": who, \"at\": 1 })?: Store.Done",
            ],
        ),
        // For a parameter that's a `string` too.
        (
            "function void load(Person who) { store.rename(who.name, who.email)? }",
            &[
                "store: Store",
                "who: Person",
                "who.name: string",
                "who: Person",
                "who.email: Pii<string>",
                "store.rename(who.name, who.email): Result<void, JsError>",
                "store.rename(who.name, who.email)?: void",
            ],
        ),
        // It comes back with its label, as the type says.
        (
            "function Pii<string> load() { return store.one(\"select\")? }",
            &[
                "store: Store",
                "\"select\": string",
                "store.one(\"select\"): Result<JsValue, JsError>",
                "store.one(\"select\")?: JsValue",
            ],
        ),
    ]);
    STORED.assert_mistakes(vec![
        // The label stays on for any other function.
        (
            "function void load(Person who) { store.run(plain(«who.email»)?)? }",
            needs_reveal("string"),
            "function void load(Person who) { store.run(plain(who.name)?, who.email)? }",
        ),
    ]);
}

/// A `Password` stays out of a database too, and its hash goes in without `reveal`.
#[test]
fn a_package_takes_no_password() {
    let password = || Says::from(T010::PasswordLeaves {});
    PEOPLE.assert_mistakes(vec![(
        "function Result<void, JsError> draw(Chart chart, Password secret) { return chart.send(«secret») }",
        password(),
        "function Result<void, JsError> draw(Chart chart, string secret) { return chart.send(secret) }",
    )]);
    STORED.assert_mistakes(vec![
        (
            "function void load(Password secret) { store.run(\"insert\", «secret»)? }",
            password(),
            "function void load(Password secret) { store.run(\"insert\", crypto.hashPassword(secret))? }",
        ),
        (
            "function void load(Password secret) { store.run(\"insert\", [1, «secret»])? }",
            password(),
            "function void load(Password secret) { store.run(\"insert\", [1, crypto.hashPassword(secret)])? }",
        ),
    ]);
}
