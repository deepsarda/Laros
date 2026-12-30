//! Wherever a type is written, "`Money`'s type argument is one currency, or `Currency` when the currency is known only
//! while the app runs" (Language specification → Types → Money and Currency, rule 1), and a name that only stands in
//! front of a dot, like `Optimistic`, is no type.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T002, T010};

use crate::marked_rows::{Around, assert_one_error_each, assert_rows};

const LIBRARY: &str = "lib/a.lr";
const COMPONENT: &str = "ui/a.component.lr";

/// Each place, with a `§` for its type.
const PLACES: [(&str, &str); 14] = [
    (LIBRARY, "function void show(§ value) {}"),
    (LIBRARY, "function § read() { panic(\"closed\") }"),
    (LIBRARY, "interface Shop { function § read() }"),
    (LIBRARY, "record Order { § value }"),
    (LIBRARY, "union Paid = Full(§ value) | Open"),
    (LIBRARY, "union Paid = type § | Open"),
    (LIBRARY, "newtype Price(§)"),
    (LIBRARY, "function void show(List<§> values) {}"),
    (LIBRARY, "function void show(Map<string, §> values) {}"),
    (LIBRARY, "function void show(§? value) {}"),
    (LIBRARY, "function void show(string label(§ value)) {}"),
    (
        LIBRARY,
        "function number count() { List<§> values = []; return values.length }",
    ),
    (
        LIBRARY,
        "function void show() { log.info(\"seen\", first: firstOf<§>([]) == null) }",
    ),
    (COMPONENT, "component Price(§ value) { <p>Open</p> }"),
];

fn in_file(path: &str) -> Around<'_> {
    Around {
        path,
        above: "function T? firstOf<T>(List<T> values) { return values.first }\n",
        beside: &[],
    }
}

/// Asserts that `ty` has the errors `says` at its marks, and no others, in each of [`PLACES`].
#[track_caller]
fn assert_everywhere(ty: &str, says: &[Message]) {
    for path in [LIBRARY, COMPONENT] {
        let places = PLACES.iter().filter(|(of, _)| *of == path);
        let rows: Vec<String> = places.map(|(_, place)| place.replace('§', ty)).collect();
        assert_rows(
            in_file(path),
            rows.iter()
                .map(|row| (row.as_str(), says.to_vec()))
                .collect(),
        );
    }
}

fn no_currency(found: &str) -> Message {
    T010::Mismatch {
        found,
        expected: "Currency",
    }
    .into()
}

/// The error of a name that only stands in front of a dot.
fn no_type(name: &str) -> Message {
    let kind = "a module";
    T002::AnythingElse { name, kind }.into()
}

#[test]
fn an_amount_is_in_a_currency_wherever_its_type_is_written() {
    assert_everywhere("Money<«string»>", &[no_currency("string")]);
    for right in ["Money<Usd>", "Money<Currency>"] {
        assert_everywhere(right, &[]);
    }
}

#[test]
fn a_name_that_only_stands_in_front_of_a_dot_is_no_type_anywhere() {
    for name in ["Idempotency", "Optimistic"] {
        assert_everywhere(&format!("«{name}»"), &[no_type(name)]);
    }
}

#[test]
fn nothing_but_a_currency_is_what_an_amount_is_in() {
    let found = [
        "() => void",
        "Currency?",
        "List<Currency>",
        "Markup",
        "Money<Usd>",
        "Order",
        "Pii<Currency>",
        "never",
        "number",
        "void",
    ];
    let rows = found.map(|found| {
        let row = format!("function void show(Money<«{found}»> value) {{}}");
        (row, no_currency(found))
    });
    let around = Around {
        above: "record Order { string id }\n",
        ..in_file(LIBRARY)
    };
    assert_one_error_each(around, &rows);
}

/// What's no type at all has its own error and no second one.
#[test]
fn a_type_with_an_error_of_its_own_has_only_that_one_in_an_amount() {
    let (name, near) = ("Curency", "Currency");
    let rows = vec![
        (
            "function void show(Money<«Curency»> value) {}",
            vec![F034::Near { name, near }.into()],
        ),
        (
            "function void show(Money<«NoSuch»> value) {}",
            vec![F034::Unknown { name: "NoSuch" }.into()],
        ),
        (
            "function void show(Money<List<«NoSuch»>> value) {}",
            vec![F034::Unknown { name: "NoSuch" }.into()],
        ),
        (
            "function void show(Money<«Comparable»> value) {}",
            vec![T002::Interface { name: "Comparable" }.into()],
        ),
        (
            "function void show(Money<«Optimistic»> value) {}",
            vec![no_type("Optimistic")],
        ),
    ];
    assert_rows(in_file(LIBRARY), rows);
}

/// The caller says which currency it is.
#[test]
fn the_currency_of_an_amount_may_be_a_type_parameter() {
    let library = vec![
        (
            "function Money<C> larger<C>(Money<C> one, C currency) { return one }",
            vec![],
        ),
        (
            "record Price<C> { Money<C> amount; List<Money<C>> parts }",
            vec![],
        ),
        (
            "union Paid<C> = Full(Money<C> amount) | type Money<C> | Open",
            vec![],
        ),
        (
            "record Price<C> { Money<C> amount }\nfunction void show(Price<Currency> value) {}",
            vec![],
        ),
    ];
    assert_rows(in_file(LIBRARY), library);
    assert_rows(
        in_file(COMPONENT),
        vec![("component Price<C>(Money<C> value) { <p>Open</p> }", vec![])],
    );
}

#[test]
fn an_amount_in_a_list_or_in_what_may_be_null_isnt_one_of_a_type_parameter() {
    let rows = ["List<C>", "C?"].map(|found| {
        let row = format!("function void show<C>(Money<«{found}»> value) {{}}");
        (row, no_currency(found))
    });
    assert_one_error_each(in_file(LIBRARY), &rows);
}

#[test]
fn nothing_follows_from_a_type_that_is_none() {
    let rows = vec![
        (
            "function string show(Money<«string»> value) { return \"@{value + value} @{value.minor} @{format.money(value)}\" }",
            vec![no_currency("string")],
        ),
        (
            "function void show(Money<«string»> value) {}\nfunction void open() { show(Money(500, Usd)) }",
            vec![no_currency("string")],
        ),
        (
            "function string show(«Optimistic» value) { return \"@{value.create(1)} @{value.title}\" }",
            vec![no_type("Optimistic")],
        ),
        (
            "function string show(Money<Usd> value) { return \"@{format.money(value + value)} @{value.minor} @{format.money(value)}\" }",
            vec![],
        ),
    ];
    assert_rows(in_file(LIBRARY), rows);
}
