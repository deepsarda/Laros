//! A test says which case a value is, and nothing else: its label stays, a `null` that it doesn't speak of stays, and so
//! does what an earlier test has ruled out ("Tests add up", Language specification → Expressions → is, rule 4).

use laros_diagnostics::messages::{T010, T025};

use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const SHOP: InProject<'static> = InProject {
    path: "lib/shop.lr",
    item: "work",
    before: "\
record User { string id; string name; string? nick }
record Admin { string id; string name; string? nick }
record Guest { string id; string? nick }
union Visitor = type User | type Admin | type Guest
union Price = type Money<Currency> | OnRequest",
    after: "",
    beside: &[],
    without_a_type: &[],
};

/// "A name … that a test narrows, keeps the label" (Types → Labels, rule 6), also where it's one of two cases.
#[test]
fn a_labeled_visitor_has_a_labeled_name_behind_an_or() {
    SHOP.assert_types(&[(
        "function Pii<string>? work(Pii<Visitor> who) { return if (who is User || who is Admin) who.name else null }",
        &[
            "who: Pii<Visitor>",
            "who is User: boolean",
            "who: Pii<Visitor>",
            "who is Admin: boolean",
            "who is User || who is Admin: boolean",
            "who: Pii<Visitor>",
            "who.name: Pii<string>",
            "null: Pii<string>?",
            "if (who is User || who is Admin) who.name else null: Pii<string>?",
        ],
    )]);
    let labeled = || T010::LabelNeedsReveal { inner: "string" }.into();
    SHOP.assert_mistakes(vec![
        (
            "function string work(Pii<Visitor> who) { return if (who is User || who is Admin) «who.name» else \"\" }",
            labeled(),
            "function string work(Visitor who) { return if (who is User || who is Admin) who.name else \"\" }",
        ),
        // Where it isn't one of the others.
        (
            "function string work(Pii<Visitor> who) {\n  if (who is Guest) { return \"\" }\n  return «who.name»\n}",
            labeled(),
            "function string work(Visitor who) {\n  if (who is Guest) { return \"\" }\n  return who.name\n}",
        ),
    ]);
}

/// Each of the two only passes when there's a value, so it takes the `null` away, and the `Guest` was gone before.
#[test]
fn a_test_for_a_value_brings_no_case_back() {
    SHOP.assert_types(&[
        (
            "function string work(Visitor? who) {\n  if (who is Guest) { return \"\" }\n  return if (who?.nick != null) who.name else \"\"\n}",
            &[
                "who: Visitor?",
                "who is Guest: boolean",
                "\"\": string",
                "who: Visitor?",
                "who?.nick: string?",
                "null: string?",
                "who?.nick != null: boolean",
                "who: Visitor",
                "who.name: string",
                "\"\": string",
                "if (who?.nick != null) who.name else \"\": string",
            ],
        ),
        (
            "function string work(Visitor? who, Visitor me) {\n  if (who is Guest) { return \"\" }\n  return if (who == me) who.name else \"\"\n}",
            &[
                "who: Visitor?",
                "who is Guest: boolean",
                "\"\": string",
                "who: Visitor?",
                "me: Visitor",
                "who == me: boolean",
                "who: Visitor",
                "who.name: string",
                "\"\": string",
                "if (who == me) who.name else \"\": string",
            ],
        ),
    ]);
    SHOP.assert_right(&[
        "function string work(Visitor? who) {\n  if (who is Guest) { return \"\" }\n  return if (who?.nick != null) match (who) { User u => u.name; Admin a => a.name } else \"\"\n}",
        "function string work(Visitor? who, Visitor me) {\n  if (who is Guest) { return \"\" }\n  return if (who == me) match (who) { User u => u.name; Admin a => a.name } else \"\"\n}",
    ]);
}

/// "For a nullable, `null` counts as one" of the cases that are left where a test is false.
#[test]
fn a_price_that_isnt_in_dollars_may_still_be_null() {
    SHOP.assert_mistakes(vec![(
        "function string work(Price? price) {\n  if (price is Money<Usd>) { return \"dollars\" }\n  return «match (price) { Money<Currency> sum => sum.decimal; OnRequest => \"\" }»\n}",
        T025::LeftOut {
            cases: "`null`",
            example: "null",
        }
        .into(),
        "function string work(Price? price) {\n  if (price is Money<Usd>) { return \"dollars\" }\n  return match (price) { null => \"\"; Money<Currency> sum => sum.decimal; OnRequest => \"\" }\n}",
    )]);
}

/// Both sides of the `||` only pass for an amount, so there's one where it's true.
#[test]
fn a_price_in_dollars_or_in_euros_isnt_null() {
    SHOP.assert_types(&[(
        "function Price work(Price? price) { return if (price is Money<Usd> || price is Money<Eur>) price else OnRequest }",
        &[
            "price: Price?",
            "price is Money<Usd>: boolean",
            "price: Price?",
            "price is Money<Eur>: boolean",
            "price is Money<Usd> || price is Money<Eur>: boolean",
            "price: Price",
            "OnRequest: Price",
            "if (price is Money<Usd> || price is Money<Eur>) price else OnRequest: Price",
        ],
    )]);
    SHOP.assert_mistakes(vec![(
        "function Price work(Price? price, boolean isOpen) { return if (price is Money<Usd> || isOpen) «price» else OnRequest }",
        T010::MaybeNull { found: "Price?" }.into(),
        "function Price work(Price? price, boolean isOpen) { return if (price is Money<Usd> && isOpen) price else OnRequest }",
    )]);
}
