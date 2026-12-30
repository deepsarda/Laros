//! Two commas in a row (Language specification → How to read this specification → Grammar
//! notation: "Two commas or two `;` in a row are a syntax error: `f(a,,b)`, `f(,)`, `[1,,]`"). In
//! every list the extra ones are one error, however many they are, and the items around them
//! stay. One comma after the last item is allowed.

use laros_diagnostics::{NoteId, messages::S020};

use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_errors, assert_parse, assert_tree, at, diag};

#[test]
fn a_second_comma_in_a_declarations_list_is_one_error() {
    let input = concat!(
        "import { a,, b } from \"pkg\"\n",
        "function void f(number a,, number b) { }\n",
        "function void g<A,, B>(\n  A a, B b,,) { }\n",
        "expose function void h(void done(number a,, number b))\n  requires A,, B { }\n",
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
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 1),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 3),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 5),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 8),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 10),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 12),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 14),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 16),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 18),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 20),
                ",",
            )
            .not_safe(""),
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
    assert_tree("comma_before_the_first_item", Entry::File, input);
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
    let commas = [1, 3, 5, 7, 9, 11, 13, 15, 16].map(|nth| {
        let found = NoteId::Quoted.with([","]);
        diag(S020::Leftover { found }, at(input, ",", nth), ",").with_its_edit(Entry::Body, input)
    });
    assert_errors(Entry::Body, input, &commas);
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
    let run = |start: usize, text: &str| {
        diag(
            S020::Leftover {
                found: NoteId::Quoted.with([text]),
            },
            start..start + text.len(),
            text,
        )
        .with_its_edit(Entry::Body, input)
    };
    let start = |text: &str| at(input, text, 0).start;
    assert_errors(
        Entry::Body,
        input,
        &[
            run(start("a,,,") + 2, ",,"),
            run(start("(,,)") + 1, ",,"),
            run(start("a,,,,") + 2, ",,,"),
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
            S020::Leftover {
                found: NoteId::Quoted.with([",,"]),
            },
            7..9,
            ",,",
        )
        .not_safe("")],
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
        &[diag(
            S020::Leftover {
                found: NoteId::Quoted.with([","]),
            },
            at(input, ",", 1),
            ",",
        )
        .not_safe("")],
    );
}

#[test]
fn a_second_comma_between_the_entries_of_a_map_is_one_error() {
    let input = "x = { \"a\": 1,, \"b\": 2 }\nx = { \"c\": 3,, }\nx = { \"a\": 1, }\n";
    assert_errors(
        Entry::Body,
        input,
        &[
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 1),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 3),
                ",",
            )
            .not_safe(""),
        ],
    );
}

#[test]
fn a_second_comma_between_the_fields_of_a_record_literal_is_one_error() {
    let input = "x = U { a: 1,, b: 2 }\nx = U { a: 1,, }\nx = U { a: 1, }\n";
    assert_errors(
        Entry::Body,
        input,
        &[
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 1),
                ",",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 3),
                ",",
            )
            .not_safe(""),
        ],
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
