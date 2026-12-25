//! Two commas in a row (Language specification → How to read this specification → Grammar
//! notation: "Two commas or two `;` in a row are a syntax error: `f(a,,b)`, `f(,)`, `[1,,]`"). In
//! every list the extra ones are one error, however many they are, and the items around them
//! stay. One comma after the last item is allowed.

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the extra comma of the `nth` `,,` of the input, where an `item` was expected.
fn extra(input: &str, nth: usize, item: &str) -> Diag {
    at_comma(at(input, ",,", nth).end - 1, item)
}

fn at_comma(at: usize, item: &str) -> Diag {
    diag(
        Code::S020,
        at..at + 1,
        ",",
        &format!("expected {item}, found `,`"),
        &format!("Remove `,`, or write {item} in its place."),
    )
}

#[test]
fn a_second_comma_in_a_declarations_list_is_one_error() {
    let input = concat!(
        "import { a,, b } from \"pkg\"\n",
        "function void f(number a,, number b) { }\n",
        "function void g<A,, B>(\n  A a, B b,,) { }\n",
        "function void h(void done(number a,, number b))\n  requires A,, B { }\n",
        "record R { string a,, string b }\n",
        "union U = One(number a,, number b) | Two\n",
        "tokens { color { a: \"x\",, b: \"y\" } }\n",
        "config { a: 1,, b: 2 }\n",
    );
    assert_parse(
        "second_comma_in_a_declaration",
        Entry::File,
        input,
        &[
            extra(input, 0, "an imported name"),
            extra(input, 1, "a parameter"),
            extra(input, 2, "a type parameter"),
            extra(input, 3, "a parameter"),
            extra(input, 4, "a parameter"),
            extra(input, 5, "a type"),
            extra(input, 6, "a field"),
            extra(input, 7, "a field"),
            extra(input, 8, "a token entry"),
            extra(input, 9, "a config setting"),
        ],
    );
}

/// A `,` with nothing before it is one too many as well.
#[test]
fn a_comma_before_the_first_item_is_the_same_error() {
    let input = concat!(
        "import { , } from \"pkg\"\n",
        "function void f(, number a) { }\n",
        "function void g<,>() { }\n",
        "record R { , string a }\n",
    );
    let first = |nth, item| at_comma(at(input, ",", nth).start, item);
    assert_parse(
        "comma_before_the_first_item",
        Entry::File,
        input,
        &[
            first(0, "an imported name"),
            first(1, "a parameter"),
            first(2, "a type parameter"),
            first(3, "a field"),
        ],
    );
}

#[test]
fn a_second_comma_among_values_is_one_error() {
    let input = concat!(
        "f(a,, b)\n",
        "f(a,,)\n",
        "f(a: 1,, b: 2)\n",
        "x = [1,, 2]\n",
        "x = [1,,]\n",
        "g((number a,, number b) => a)\n",
        "f(\n  a,\n  ,\n  b,\n)\n",
        "f(,)\n",
        "x = [,]\n",
    );
    let alone = |text: &str| at(input, text, 0).start + text.len() - 1;
    assert_parse(
        "second_comma_among_values",
        Entry::Body,
        input,
        &[
            extra(input, 0, "an argument"),
            extra(input, 1, "an argument"),
            extra(input, 2, "an argument"),
            extra(input, 3, "a list item"),
            extra(input, 4, "a list item"),
            extra(input, 5, "a parameter"),
            at_comma(alone("a,\n  ,"), "an argument"),
            at_comma(alone("f(,"), "an argument"),
            at_comma(alone("x = [,"), "a list item"),
        ],
    );
}

/// "A run of broken text is one error" (Compiler → 10. The front end → The parser → Recovery,
/// item 1).
#[test]
fn a_run_of_commas_is_one_error() {
    let input = concat!(
        "f(a,,, b)\n",
        "f(,,)\n",
        "g((number a,,,, number b) => a)\n",
    );
    let run = |start: usize, text: &str, item: &str, fix: &str| {
        diag(
            Code::S020,
            start..start + text.len(),
            text,
            &format!("expected {item}, found `{text}`"),
            fix,
        )
    };
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "runs_of_commas",
        Entry::Body,
        input,
        &[
            run(
                start("a,,,") + 2,
                ",,",
                "an argument",
                "Remove `,,`, or write an argument in its place.",
            ),
            run(
                start("(,,)") + 1,
                ",,",
                "an argument",
                "Remove `,,`, or write an argument in its place.",
            ),
            run(
                start("a,,,,") + 2,
                ",,,",
                "a parameter",
                "Remove `,,,`, or write a parameter in its place.",
            ),
        ],
    );
}

#[test]
fn a_run_of_commas_in_a_list_is_one_error() {
    let input = "x = [1,,, 2]\n";
    assert_reads_as(
        Entry::Body,
        input,
        "x = [1, 2]\n",
        &[",,"],
        &[diag(
            Code::S020,
            7..9,
            ",,",
            "expected a list item, found `,,`",
            "Remove `,,`, or write a list item in its place.",
        )],
    );
}

#[test]
fn a_second_comma_between_patterns_is_one_error() {
    let input = "match (s) { Circle(a,, b) => f(a) }\n";
    assert_reads_as(
        Entry::Body,
        input,
        "match (s) { Circle(a, b) => f(a) }\n",
        &[","],
        &[extra(input, 0, "a pattern")],
    );
}

#[test]
fn a_second_comma_between_the_entries_of_a_map_is_one_error() {
    let input = "x = { \"a\": 1,, \"b\": 2 }\nx = { \"c\": 3,, }\nx = { \"a\": 1, }\n";
    assert_parse(
        "second_comma_in_a_map",
        Entry::Body,
        input,
        &[
            extra(input, 0, "a map entry"),
            extra(input, 1, "a map entry"),
        ],
    );
}

#[test]
fn a_second_comma_between_the_fields_of_a_record_literal_is_one_error() {
    let input = "x = U { a: 1,, b: 2 }\nx = U { a: 1,, }\nx = U { a: 1, }\n";
    assert_parse(
        "second_comma_in_a_record_literal",
        Entry::Body,
        input,
        &[extra(input, 0, "a field"), extra(input, 1, "a field")],
    );
}

#[test]
fn one_comma_after_the_last_item_is_allowed() {
    assert_parse(
        "comma_after_the_last_item",
        Entry::File,
        concat!(
            "import { a, b, } from \"pkg\"\n",
            "function void f<T,>(number a, number b,) {\n",
            "  f(a, b,)\n",
            "  x = [1, 2,]\n",
            "  g((number a, number b,) => a)\n",
            "  match (s) { Circle(a, b,) => f(a) }\n",
            "  Map<string, number,> z = y\n",
            "}\n",
            "record R { string a, string b, }\n",
            "union U = One(number a, number b,) | Two\n",
            "tokens { color { a: \"x\", b: \"y\", } }\n",
        ),
        &[],
    );
}
