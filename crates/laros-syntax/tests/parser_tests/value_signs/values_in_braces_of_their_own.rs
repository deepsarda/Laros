//! `@{{ price }}`: the `{{ }}` of Vue, Angular and Handlebars behind the sign of Laros. Braces in an `@{ }`
//! make a map there as they do anywhere else, so what they hold is a key without its value. A name alone in
//! them has the error of JavaScript's `{ id, title }`, which says first to leave them out.

use super::{in_attributes, in_strings};
use crate::around::assert_none;
use crate::markup::braces_in_text;
use crate::{Diag, Entry, at, check, diag, place_behind};

use laros_diagnostics::messages::{S020, S201};

/// Texts with `¤` for a value that they show.
const TEXTS: [(Entry, &str); 4] = [
    (Entry::Content, "<p>a ¤ b</p>\n"),
    (Entry::Content, "<p title=\"a ¤ b\">c</p>\n"),
    (Entry::Body, "x = \"a ¤ b\"\n"),
    (Entry::Body, "x = \"\"\"\n  a ¤ b\n  \"\"\"\n"),
];

#[test]
fn a_name_in_braces_of_its_own_in_an_insertion_is_told_to_leave_them_out() {
    let value = (Entry::Content, "<Card data=¤ />\n<i>z</i>\n");
    for (entry, text) in TEXTS.into_iter().chain([value]) {
        for braces in ["@{{ price }}", "@{{price}}", "@{{ price, tax }}"] {
            let input = text.replace('¤', braces);
            let message = S201::NameAloneInAnInsertion { name: "price" };
            let expected: Diag = diag(message, at(&input, "price", 0), "price");
            assert_eq!(check(entry, &input).diags, [expected], "{input:?}");
        }
    }
}

#[test]
fn another_value_in_braces_of_its_own_in_a_text_is_a_key_without_its_value() {
    for (entry, text) in TEXTS {
        for value in ["format(price)", "price + 1", "user.name"] {
            let input = text.replace('¤', &format!("@{{{{ {value} }}}}"));
            let end = at(&input, value, 0).end;
            let message = S020::Colon {
                place: place_behind(&input, end),
            };
            let expected = diag(message, end..end, "");
            assert_eq!(check(entry, &input).diags, [expected], "{input:?}");
        }
    }
}

/// Values that a text can show. A `:` or a `,` in a value's own brackets, or in a string, is no field's.
const VALUES: [&str; 22] = [
    "price",
    "user.name",
    "a.b.c",
    // A word that Laros gives a meaning only elsewhere.
    "key",
    "price + 1",
    "format(price)",
    "format(price, 2)",
    "f({ a: 1, b: 2 })",
    "user?.name",
    "xs[0]",
    "m[\"a: b\"]",
    "xs.map((T x) => x.name)",
    "price ?? 0",
    "a == b",
    "!open",
    "(a + b)",
    "5",
    "\"a, b: c\"",
    // A hole within the hole.
    "\"a @{b}\"",
    "if (a) b else c",
    "if (a) \"b\" else \"c\"",
    "match (a) { 1 => b; _ => c }",
];

/// Every place for a text of a page, for a quoted value and for a string, and the texts with `¤` for a value
/// that can stand there.
fn places() -> Vec<(Entry, String)> {
    const ON_A_PAGE: [&str; 5] = ["¤", "Hello ¤!", "$¤", "@{a} ¤ @{b}", "<b>a</b>¤<b>b</b>"];
    const IN_QUOTES: [&str; 5] = [
        "\"¤\"",
        "\"Hello ¤!\"",
        "\"$¤\"",
        "\"@{a} ¤ @{b}\"",
        "\"\\{¤\\}\"",
    ];
    const IN_A_STRING: [&str; 7] = [
        "\"¤\"",
        "\"Hello ¤!\"",
        "\"$¤\"",
        "\"@{a} ¤ @{b}\"",
        "\"{¤}\"",
        "sql\"a = ¤\"",
        "\"\"\"\n  Hello ¤!\n  \"\"\"",
    ];
    let of = |places: &[(Entry, &str)], texts: &[&str]| -> Vec<(Entry, String)> {
        places
            .iter()
            .flat_map(|(entry, place)| {
                texts
                    .iter()
                    .map(|text| (*entry, place.replace('§', text)))
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    [
        of(&braces_in_text::PLACES, &ON_A_PAGE),
        of(&in_attributes::PLACES, &IN_QUOTES),
        of(&in_strings::PLACES, &IN_A_STRING),
    ]
    .concat()
}

/// In a string and in page text, so are the braces that stand around a value as text.
#[test]
fn values_with_the_holes_own_braces_have_no_error() {
    let places = places();
    let mut wrong = Vec::new();
    for (entry, text) in &places {
        for value in VALUES {
            let input = text.replace('¤', &format!("@{{{value}}}"));
            let found = check(*entry, &input).found;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, places.len() * VALUES.len());
}

/// Braces that hold something else, a block among them, and a name in no braces but the hole's.
#[test]
fn braces_that_belong_to_a_value_have_no_error() {
    let on_a_page = [
        "@{price}",
        "@{ price }",
        "@{(price)}",
        "@{{ id: 1 }}",
        "@{{ id: id }}",
        "@{{ \"id\": id }}",
        "@{ {} }",
        "@{{}}",
        "@{{ }}",
        "@{{ id: 1 }.id}",
        "@{f({ id: id })}",
        "@{f(() => { price })}",
        "@{f((T x) => { return x })}",
        "@{() => { save() }}",
        "@{if (a) { price } else { b }}",
        "@{match (a) { A => price; _ => b }}",
        "@{\"a @{b}\"}",
        "@{\"{ a } @{f({ id: b })}\"}",
        "@if (a) { price }",
        "\\@\\{\\{ price \\}\\}",
        "\\{@{price}\\}",
    ];
    let in_a_string = [
        "@{price}",
        "@{ price }",
        "@{(price)}",
        "@{{ id: 1 }}",
        "@{{ id: id }}",
        "@{ {} }",
        "@{{ id: 1 }.id}",
        "@{f({ id: id })}",
        "@{f(() => { price })}",
        "@{if (a) { price } else { b }}",
        "@{\"a @{b}\"}",
        "@{\"{ a } @{f({ id: b })}\"}",
        // Text, as every brace with no sign in front.
        "{{ price }}",
        "\\@{{ price }}",
        "$\\{\\{ price \\}\\}",
        "{@{price}}",
    ];
    let mut wrong = Vec::new();
    for (place, texts) in [
        ((Entry::Content, "<p>¤</p>\n<i>below</i>\n"), &on_a_page[..]),
        (
            (Entry::Content, "<p title=\"¤\">c</p>\n"),
            &in_a_string[..12],
        ),
        ((Entry::Content, "<p title=@{\"¤\"}>c</p>\n"), &in_a_string),
        ((Entry::Body, "x = \"¤\"\ny = \"a\"\n"), &in_a_string),
        (
            (Entry::Body, "x = \"\"\"\n  a ¤\n  \"\"\"\ny = \"a\"\n"),
            &in_a_string,
        ),
    ] {
        let (entry, text) = place;
        for value in texts {
            let input = text.replace('¤', value);
            let found = check(entry, &input).found;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    for value in [
        "@{{ id: 1 }}",
        "@{ {} }",
        "@{() => { price }}",
        "@{() => { open = true }}",
    ] {
        let input = format!("<Card data={value} />\n");
        let found = check(Entry::Content, &input).found;
        if !found.is_empty() {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, 21 + 12 + 3 * 16 + 4);
}
