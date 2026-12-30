//! `Mail { to: "asha@example.com" }` for an object of a package or a binding file: the name of the type may stand in front
//! of the braces, as in front of a record, and changes nothing. "Each field is checked against the field it declares"
//! (Compiler → 11. Type checking → At a package's and a binding file's boundary), above all where personal data goes in.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T015};

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

use super::calls_in_a_database_file::DB;
use super::{CHART_KIT, STRIPE};

const MAIL: &str = r#"
export interface Address { name: string; mail: string }
export interface Mail { to: string; body: string; from?: Address; copies?: Address[]; urgent?: boolean }
export interface Page<T> { items: T[]; next?: string }
export interface Letter { to: string; kind: "plain" | "html"; headers?: { [name: string]: string } }
export function send(mail: Mail): void {}
export function sendAll(mails: Mail[]): void {}
export function print(page: Page<Address>): void {}

export class Price {
  constructor(public amount: number, public currency: string) {}
  plus(other: Price): Price { return this; }
}
export class Box<T> { constructor(public held: T) {} }
export abstract class Figure { name: string = ""; }
export interface PriceInput { amount: number }
export function pay(price: Price): void {}
export function charge(price: Price | PriceInput): void {}
export function swap(it: Price | Box<string>): void {}

export interface OrderCreated { type: "order.created"; id: string }
export interface OrderPaid { type: "order.paid"; id: string; total: number }
export type Event = OrderCreated | OrderPaid;
export function take(event: Event): void {}
"#;

/// A row is a whole function `work`.
const MAILS: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { Mail, Address, Page, Letter, send, sendAll, print } from \"~/bindings/mail.ts\"
import { Price, Box, Figure, pay, charge, swap, OrderCreated, OrderPaid, Event, take } from \"~/bindings/mail.ts\"
import Stripe from \"stripe\"
import Chart from \"chart-kit\"
record User { string id; string name; Pii<string> email; string? nick }
record Login { string name; Password password }
record Draft { string title; Mail mail }",
    after: "",
    beside: &[("bindings/mail.ts", MAIL), STRIPE, CHART_KIT],
    without_a_type: &[],
};

/// The row with each name behind a `§`, and without them: `§Mail { … }` is `Mail { … }` and `{ … }`.
fn with_and_without_the_names(row: &str) -> [String; 2] {
    let mut parts = row.split('§');
    let mut bare = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (_, fields) = part.split_once(" {").expect("braces behind the name");
        bare = bare + "{" + fields;
    }
    [row.replace('§', ""), bare]
}

#[track_caller]
pub(super) fn assert_types_on_both_ways(project: &InProject<'_>, rows: &[(&str, &[&str])]) {
    for (row, types) in rows {
        let types = with_and_without_the_names(&types.join("\n"));
        for (row, types) in with_and_without_the_names(row).into_iter().zip(types) {
            project.assert_types(&[(&row, &types.lines().collect::<Vec<_>>())]);
        }
    }
}

#[track_caller]
pub(super) fn assert_mistakes_on_both_ways(
    project: &InProject<'_>,
    rows: Vec<(&str, Message, &str)>,
) {
    let rows: Vec<_> = rows
        .iter()
        .flat_map(|(wrong, says, right)| {
            let ways = with_and_without_the_names(wrong).into_iter();
            let ways = ways.zip(with_and_without_the_names(right));
            ways.map(move |(wrong, right)| (wrong, says.clone(), right))
        })
        .collect();
    let rows = rows
        .iter()
        .map(|(wrong, says, right)| (wrong.as_str(), says.clone().into(), right.as_str()));
    project.assert_mistakes(rows.collect());
}

fn needs_reveal() -> Message {
    T010::LabelNeedsReveal { inner: "string" }.into()
}

fn misses(record: &str, field: &str) -> Message {
    T015::MissingField { record, field }.into()
}

fn near(record: &str, field: &str, near: &str) -> Message {
    T015::NearField {
        record,
        field,
        near,
    }
    .into()
}

#[test]
fn an_object_has_the_same_types_with_the_name_of_its_type_and_without_it() {
    assert_types_on_both_ways(
        &MAILS,
        &[
            (
                "function Result<void, JsError> work(User who) { return send(§Mail { to: who.id, body: \"Hi\" }) }",
                &[
                    "who: User",
                    "who.id: string",
                    "\"Hi\": string",
                    "§Mail { to: who.id, body: \"Hi\" }: Mail",
                    "send(§Mail { to: who.id, body: \"Hi\" }): Result<void, JsError>",
                ],
            ),
            (
                "function Mail work(Address from) { return §Mail { to: \"a\", body: \"b\", from: from, copies: [§Address { name: \"c\", mail: \"d\" }] } }",
                &[
                    "\"a\": string",
                    "\"b\": string",
                    "from: Address",
                    "\"c\": string",
                    "\"d\": string",
                    "§Address { name: \"c\", mail: \"d\" }: Address",
                    "[§Address { name: \"c\", mail: \"d\" }]: List<Address>",
                    "§Mail { to: \"a\", body: \"b\", from: from, copies: [§Address { name: \"c\", mail: \"d\" }] }: Mail",
                ],
            ),
            // Its type argument comes from what's expected.
            (
                "function Page<Address> work() { return §Page { items: [], next: null } }",
                &[
                    "[]: List<Address>",
                    "null: string?",
                    "§Page { items: [], next: null }: Page<Address>",
                ],
            ),
            // A field that takes any names is a map.
            (
                "function Letter work() { return §Letter { to: \"a\", kind: \"html\", headers: { replyTo: \"b\" } } }",
                &[
                    "\"a\": string",
                    "\"html\": \"plain\" | \"html\"",
                    "\"b\": string",
                    "{ replyTo: \"b\" }: Map<string, string>",
                    "§Letter { to: \"a\", kind: \"html\", headers: { replyTo: \"b\" } }: Letter",
                ],
            ),
            // Of packages with a saved file.
            (
                "function void work(User who) { Stripe.CustomerCreateParams params = §Stripe.CustomerCreateParams { name: who.nick } }",
                &[
                    "who: User",
                    "who.nick: string?",
                    "§Stripe.CustomerCreateParams { name: who.nick }: Stripe.CustomerCreateParams",
                ],
            ),
            (
                "function Chart.Options work() { return §Chart.Options { kind: \"bar\", data: §Chart.Data { labels: [\"tea\"] } } }",
                &[
                    "\"bar\": string",
                    "\"tea\": string",
                    "[\"tea\"]: List<string>",
                    "§Chart.Data { labels: [\"tea\"] }: Chart.Data",
                    "§Chart.Options { kind: \"bar\", data: §Chart.Data { labels: [\"tea\"] } }: Chart.Options",
                ],
            ),
        ],
    );
}

#[test]
fn personal_data_and_a_password_stay_out_of_an_object_with_its_name_too() {
    let password = || -> Message { T010::PasswordLeaves {}.into() };
    let mail = "function Result<void, JsError> work(User who) { return send(§Mail { to: who.email.reveal(\"it's sent there\"), body: \"Hi\" }) }";
    assert_mistakes_on_both_ways(
        &MAILS,
        vec![
            (
                "function Result<void, JsError> work(User who) { return send(§Mail { to: «who.email», body: \"Hi\" }) }",
                needs_reveal(),
                mail,
            ),
            (
                "function Result<void, JsError> work(User who) { return send(§Mail { to: who.id, body: «\"Hi @{who.email}\"» }) }",
                needs_reveal(),
                "function Result<void, JsError> work(User who) { return send(§Mail { to: who.id, body: \"Hi @{who.name}\" }) }",
            ),
            (
                "function Result<void, JsError> work(Login login) { return send(§Mail { to: «login.password», body: \"Hi\" }) }",
                password(),
                "function Result<void, JsError> work(Login login) { return send(§Mail { to: login.name, body: \"Hi\" }) }",
            ),
            // In a variable, as the result, in a record of yours and in a list.
            (
                "function void work(User who) { Mail mail = §Mail { to: «who.email», body: \"Hi\" } }",
                needs_reveal(),
                "function void work(User who) { Mail mail = §Mail { to: who.name, body: \"Hi\" } }",
            ),
            (
                "function Mail work(User who) { return §Mail { to: «who.email», body: \"Hi\" } }",
                needs_reveal(),
                "function Mail work(User who) { return §Mail { to: who.name, body: \"Hi\" } }",
            ),
            (
                "function Draft work(User who) { return Draft { title: \"First\", mail: §Mail { to: «who.email», body: \"Hi\" } } }",
                needs_reveal(),
                "function Draft work(User who) { return Draft { title: \"First\", mail: §Mail { to: who.name, body: \"Hi\" } } }",
            ),
            (
                "function Result<void, JsError> work(User who) { return sendAll([§Mail { to: «who.email», body: \"Hi\" }]) }",
                needs_reveal(),
                "function Result<void, JsError> work(User who) { return sendAll([§Mail { to: who.name, body: \"Hi\" }]) }",
            ),
            // Further in.
            (
                "function Mail work(User who) { return §Mail { to: \"a\", body: \"b\", from: §Address { name: who.name, mail: «who.email» } } }",
                needs_reveal(),
                "function Mail work(User who) { return §Mail { to: \"a\", body: \"b\", from: §Address { name: who.name, mail: \"c\" } } }",
            ),
            (
                "function Mail work(User who) { return §Mail { to: \"a\", body: \"b\", copies: [§Address { name: who.name, mail: «who.email» }] } }",
                needs_reveal(),
                "function Mail work(User who) { return §Mail { to: \"a\", body: \"b\", copies: [§Address { name: who.name, mail: \"c\" }] } }",
            ),
            (
                "function Page<Address> work(User who) { return §Page { items: [§Address { name: \"a\", mail: «who.email» }] } }",
                needs_reveal(),
                "function Page<Address> work(User who) { return §Page { items: [§Address { name: \"a\", mail: \"b\" }] } }",
            ),
            // Of a package with a saved file.
            (
                "function Stripe.CustomerCreateParams work(User who) { return §Stripe.CustomerCreateParams { email: «who.email» } }",
                needs_reveal(),
                "function Stripe.CustomerCreateParams work(User who) { return §Stripe.CustomerCreateParams { email: who.email.reveal(\"receipts\") } }",
            ),
        ],
    );
}

/// "A `Pii` given to a database package or its binding file" needs no `reveal` (API reference → 7.3 → Building a package's
/// object).
#[test]
fn personal_data_goes_into_an_object_for_a_database_with_its_name_too() {
    let add = "\
import Store from \"row-store\";
export interface NewPerson { name: string; email: string }
export function add(store: Store, person: NewPerson): void { store.run(\"insert\", person.name, person.email); }
";
    let mut beside = DB.beside.to_vec();
    beside.push(("bindings/add.ts", add));
    let stored = InProject {
        before: "\
import Store from \"row-store\"
import { NewPerson, add } from \"~/bindings/add.ts\"
tag People
record Person { string name; Pii<string> email; Password password }
Store store = Store(\"people.db\")
@writes(People)",
        beside: &beside,
        ..DB
    };
    assert_mistakes_on_both_ways(
        &stored,
        vec![(
            "function void load(Person who) { add(store, §NewPerson { name: who.name, email: «who.password» })? }",
            T010::PasswordLeaves {}.into(),
            "function void load(Person who) { add(store, §NewPerson { name: who.name, email: who.email })? }",
        )],
    );
}

#[test]
fn a_wrong_field_is_the_same_mistake_with_the_name_of_the_type_and_without_it() {
    let mail = "function Mail work(User who) { return §Mail { to: who.name, body: \"Hi\" } }";
    let customer = "function Stripe.CustomerCreateParams work(User who) { return §Stripe.CustomerCreateParams { email: who.name } }";
    assert_mistakes_on_both_ways(
        &MAILS,
        vec![
            (
                "function Mail work(User who) { return §Mail { «too»: who.name, body: \"Hi\" } }",
                near("Mail", "too", "to"),
                mail,
            ),
            (
                "function Mail work(User who) { return §Mail { to: who.name, body: \"Hi\", «size»: 5 } }",
                T015::UnknownField {
                    record: "Mail",
                    field: "size",
                    fields: "`to`, `body`, `from`, `copies` and `urgent`",
                }
                .into(),
                mail,
            ),
            (
                "function Mail work(User who) { return «§Mail { to: who.name }» }",
                misses("Mail", "body"),
                mail,
            ),
            // The name of the type doesn't say which of the two texts it is.
            (
                "function Letter work() { return «§Letter { to: \"a\" }» }",
                misses("Letter", "kind"),
                "function Letter work() { return §Letter { to: \"a\", kind: \"html\" } }",
            ),
            (
                "function Mail work(User who) { return §Mail { to: «5», body: \"Hi\" } }",
                does_not_fit("number", "string"),
                mail,
            ),
            // Only a field that may be left out may be `null`.
            (
                "function Mail work(User who) { return §Mail { to: «who.nick», body: \"Hi\" } }",
                does_not_fit("string?", "string"),
                "function Mail work(User who) { return §Mail { to: who.nick ?? \"\", body: \"Hi\", urgent: null } }",
            ),
            (
                "function Mail work() { return §Mail { to: \"a\", body: \"b\", from: «§Address { name: \"c\" }» } }",
                misses("Address", "mail"),
                "function Mail work() { return §Mail { to: \"a\", body: \"b\", from: §Address { name: \"c\", mail: \"d\" } } }",
            ),
            (
                "function Mail work() { return §Mail { to: \"a\", body: \"b\", copies: [§Address { name: \"c\", mail: «true» }] } }",
                does_not_fit("boolean", "string"),
                "function Mail work() { return §Mail { to: \"a\", body: \"b\", copies: [§Address { name: \"c\", mail: \"d\" }] } }",
            ),
            (
                "function Result<void, JsError> work() { return print(§Page { items: [«5»] }) }",
                does_not_fit("number", "Address"),
                "function Result<void, JsError> work(Address one) { return print(§Page { items: [one] }) }",
            ),
            (
                "function Stripe.CustomerCreateParams work(User who) { return §Stripe.CustomerCreateParams { «emial»: who.name } }",
                near("Stripe.CustomerCreateParams", "emial", "email"),
                customer,
            ),
            (
                "function Stripe.CustomerCreateParams work(User who) { return §Stripe.CustomerCreateParams { email: «5» } }",
                does_not_fit("number", "string?"),
                customer,
            ),
            (
                "function Chart.Options work() { return §Chart.Options { kind: \"bar\", data: §Chart.Data { labels: [], «titel»: \"Tea\" } } }",
                near("Chart.Data", "titel", "title"),
                "function Chart.Options work() { return §Chart.Options { kind: \"bar\", data: §Chart.Data { labels: [], title: \"Tea\" } } }",
            ),
        ],
    );
}

/// The name alone says what the braces are there.
#[test]
fn an_object_with_its_name_is_checked_where_nothing_is_expected() {
    MAILS.assert_types(&[(
        "function string work(User who) { return Mail { to: who.name, body: \"Hi\" }.to }",
        &[
            "who: User",
            "who.name: string",
            "\"Hi\": string",
            "Mail { to: who.name, body: \"Hi\" }: Mail",
            "Mail { to: who.name, body: \"Hi\" }.to: string",
        ],
    )]);
    MAILS.assert_mistakes(vec![
        (
            "function string work(User who) { return Mail { to: «who.email», body: \"Hi\" }.to }",
            needs_reveal().into(),
            "function string work(User who) { return Mail { to: who.name, body: \"Hi\" }.to }",
        ),
        (
            "function string work(User who) { return «Mail { to: who.name }».to }",
            misses("Mail", "body").into(),
            "function string work(User who) { return Mail { to: who.name, body: \"Hi\" }.to }",
        ),
        // It's a `Mail`, whatever is expected.
        (
            "function Address work() { return «Mail { to: \"a\", body: \"b\" }» }",
            does_not_fit("Mail", "Address").into(),
            "function Address work() { return Address { name: \"a\", mail: \"b\" } }",
        ),
    ]);
}

/// "Called by the class's name": only its constructor makes an object that has the methods too.
#[test]
fn a_class_is_called_and_not_built_with_braces() {
    let is_a_class = |name: &str| -> Message { T015::BracesForCall { name }.into() };
    let price = "function Result<void, JsError> work() { return pay(Price(5, \"INR\")?) }";
    assert_mistakes_on_both_ways(
        &MAILS,
        vec![
            (
                "function Result<void, JsError> work() { return pay(«§Price { amount: 5, currency: \"INR\" }») }",
                is_a_class("Price"),
                price,
            ),
            (
                "function Result<void, JsError> work() { return pay(«§Price {}») }",
                is_a_class("Price"),
                price,
            ),
            // It has no methods, and its name stands without what it holds.
            (
                "function Box<number> work() { return «§Box { held: 5 }» }",
                is_a_class("Box"),
                "function Result<Box<number>, JsError> work() { return Box(5) }",
            ),
            // Of a package with a saved file.
            (
                "function Chart work() { return «§Chart { kind: \"bar\" }» }",
                is_a_class("Chart"),
                "function Result<Chart, JsError> work() { return Chart({ kind: \"bar\" }) }",
            ),
        ],
    );
    // Of two classes, the one with these fields.
    MAILS.assert_mistakes(vec![(
        "function Result<void, JsError> work() { return swap(«{ held: \"a\" }») }",
        is_a_class("Box").into(),
        "function Result<void, JsError> work() { return swap(Box(\"a\")?) }",
    )]);
    // Nobody can call this one, so its fields are all there is.
    assert_types_on_both_ways(
        &MAILS,
        &[(
            "function Figure work() { return §Figure { name: \"a\" } }",
            &["\"a\": string", "§Figure { name: \"a\" }: Figure"],
        )],
    );
    MAILS.assert_types(&[(
        "function Result<void, JsError> work() { return charge({ amount: 5 }) }",
        &[
            "5: number",
            "{ amount: 5 }: PriceInput",
            "charge({ amount: 5 }): Result<void, JsError>",
        ],
    )]);
}

/// "The compiler writes the tag", as for a case. Among the objects of a union, only its name says which one is meant.
#[test]
fn the_name_of_an_object_with_a_tag_stands_for_its_tag() {
    MAILS.assert_right(&[
        "function Result<void, JsError> work() { return take(OrderCreated { id: \"a\" }) }",
        "function OrderPaid work() { return OrderPaid { id: \"a\", total: 5 } }",
        "function OrderCreated work() { return OrderCreated { type: \"order.created\", id: \"a\" } }",
        "function OrderCreated work() { return { id: \"a\" } }",
    ]);
    MAILS.assert_mistakes(vec![
        (
            "function Result<void, JsError> work() { return take(«{ id: \"a\" }») }",
            misses("OrderCreated", "type").into(),
            "function Result<void, JsError> work() { return take(OrderCreated { id: \"a\" }) }",
        ),
        // The name of the union doesn't say it either.
        (
            "function Event work() { return «Event { id: \"a\" }» }",
            misses("OrderCreated", "type").into(),
            "function Event work() { return OrderCreated { id: \"a\" } }",
        ),
        // Its other fields are checked.
        (
            "function Result<void, JsError> work() { return take(«OrderPaid { id: \"a\" }») }",
            misses("OrderPaid", "total").into(),
            "function Result<void, JsError> work() { return take(OrderPaid { id: \"a\", total: 5 }) }",
        ),
        (
            "function Result<void, JsError> work(User who) { return take(OrderCreated { id: «who.email» }) }",
            needs_reveal().into(),
            "function Result<void, JsError> work(User who) { return take(OrderCreated { id: who.id }) }",
        ),
    ]);
}
