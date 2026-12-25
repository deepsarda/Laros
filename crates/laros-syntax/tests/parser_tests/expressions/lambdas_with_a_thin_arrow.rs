//! `(number a) -> a * 2`, as Java, Kotlin and Rust write a lambda: "`(number a) => a * 2`" (Language
//! specification → Lexical structure → Operators and punctuation). It's one error at the `->`, and the
//! lambda reads as it does with a `=>` there. Where no parameters stand before it, a `-` and a `>` stay
//! the two operators.

use laros_diagnostics::{
    NoteId,
    messages::{S103, S145},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error of the `->` at byte `start`, behind `params` and before what the fix writes as `body`.
fn no_thin_arrow(start: usize, params: &str, body: &str) -> Diag {
    diag(
        S145 {
            found: "->",
            parameters: params,
            body,
        },
        start..start + 2,
        "->",
    )
}

/// `n` of `n -> …`, which lacks its type and its parentheses too: one error, which shows the `=>`.
fn no_type(start: usize, name: &str) -> Diag {
    diag(
        S103 {
            name,
            what: NoteId::Type,
            fix: NoteId::WriteItBeforeTheName.with([format!("(string {name}) => …")]),
        },
        start..start + name.len(),
        name,
    )
}

/// Each place of a value, with `§` for the lambda.
const PLACES: [(Entry, &str); 15] = [
    (Entry::Body, "x = §\ny = 1\n"),
    (Entry::Body, "§\ny = 1\n"),
    (Entry::Body, "a()\n§\ny = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "l.map(§)\ny = 1\n"),
    (Entry::Body, "l.map(§).f()\ny = 1\n"),
    (Entry::Body, "f(1, §, b)\ny = 1\n"),
    (Entry::Body, "f(a: §)\ny = 1\n"),
    (Entry::Body, "x = [§, 2]\ny = 1\n"),
    (Entry::Body, "x = Todo { a: § }\ny = 1\n"),
    (Entry::Body, "x = if (a) § else b\ny = 1\n"),
    (Entry::Body, "match (a) { 1 => 5; 2 => § }\ny = 1\n"),
    (Entry::Content, "<p on:click=@{§}>a</p>\n"),
    (Entry::Content, "<p>@{l.map(§)}</p>\n"),
    (Entry::File, "Todo a = §\nrecord Below { string s }\n"),
];

const PARAMS: [&str; 5] = [
    "()",
    "(number a)",
    "(Todo? a, number b)",
    "(ui.Todo a)",
    "(List<string> a, () => void b)",
];

/// Bodies, and each as the fix writes it.
const BODIES: [(&str, &str); 9] = [
    ("a * 2", "a * 2"),
    ("g(a, b)", "g(a, b)"),
    ("-a", "-a"),
    ("[a]", "[a]"),
    ("\"@{a}\"", "\"@{a}\""),
    ("Todo { a: 1 }", "Todo { a: 1 }"),
    ("{ g(a) }", "{ g(a) }"),
    ("{}", "{}"),
    // A block over lines isn't quoted.
    ("{\n    g(a)\n    g(b)\n  }", "{ … }"),
];

#[test]
fn a_thin_arrow_after_a_lambdas_parameters_is_one_error_in_every_place_of_a_value() {
    let mut wrong = Vec::new();
    for (entry, place) in PLACES {
        for params in PARAMS {
            for (body, shown) in BODIES {
                let text = place.replace('§', &format!("{params} § {body}"));
                wrong.extend(differs((entry, &text), "->", "=>", |start| {
                    no_thin_arrow(start, params, shown)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * PARAMS.len() * BODIES.len());
}

#[test]
fn a_name_before_a_thin_arrow_is_one_error_that_shows_the_whole_lambda() {
    let mut wrong = Vec::new();
    for (entry, place) in PLACES {
        for (body, _) in BODIES {
            let text = place.replace('§', &format!("§ {body}"));
            for name in ["a", "todo"] {
                let written = format!("{name} ->");
                let right = format!("(string {name}) =>");
                wrong.extend(differs((entry, &text), &written, &right, |start| {
                    no_type(start, name)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * BODIES.len() * 2);
}

/// A lambda in brackets goes on over lines, before its arrow and behind it.
#[test]
fn a_thin_arrow_at_a_lines_end_or_start_is_the_same_error() {
    let mut wrong = Vec::new();
    for arrow in ["§\n  a * 2", "\n  § a * 2", "§\r\n  a * 2"] {
        let text = format!("x = l.map((number a) {arrow})\ny = 1\n");
        wrong.extend(differs((Entry::Body, &text), "->", "=>", |start| {
            no_thin_arrow(start, "(number a)", "a * 2")
        }));
    }
    assert_none(&wrong, 3);
}

/// Parameters with mistakes of their own aren't repeated as if they were right. The arrow has its error on
/// another line than theirs.
#[test]
fn parameters_with_a_mistake_are_left_out_of_the_fix() {
    let input = concat!(
        "x = l.map((a)\n  -> a * 2)\n",
        "x = l.reduce(0, (a,\n  b)\n  -> { g(a, b) })\n",
    );
    let no_type = |name: &str, nth: usize| {
        diag(
            S103 {
                name,
                what: NoteId::Type,
                fix: NoteId::WriteItBeforeTheName.with([format!("string {name}")]),
            },
            at(input, name, nth),
            name,
        )
    };
    let arrow = |nth: usize| at(input, "->", nth).start;
    // The `a` of `l.map` stands before the first parameter.
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [
            no_type("a", 1),
            no_thin_arrow(arrow(0), "(…)", "a * 2"),
            no_type("a", 3),
            no_type("b", 0),
            no_thin_arrow(arrow(1), "(…)", "{ g(a, b) }"),
        ]
    );
}

#[test]
fn the_trees_of_lambdas_with_a_thin_arrow() {
    let input = concat!(
        "x = l.map((number a) -> a * 2)\n",
        "f(() -> { g() }, 1)\n",
        "x = l.map(b -> b.c)\n",
        "y = 1\n",
    );
    assert_parse(
        "lambdas_with_a_thin_arrow",
        Entry::Body,
        input,
        &[
            no_thin_arrow(at(input, "->", 0).start, "(number a)", "a * 2"),
            no_thin_arrow(at(input, "->", 1).start, "()", "{ g() }"),
            no_type(at(input, "b ->", 0).start, "b"),
        ],
    );
}

/// "`(` then `)`, or `( Type lowercase_name (, | ) | =)` … is a lambda" (Compiler → 10. The front end →
/// The parser → Where the grammar alone can't choose), and these are none.
#[test]
fn a_minus_beside_a_comparison_stays_two_operators() {
    let input = concat!(
        "x = a - b > c\n",
        "x = a -b > c\n",
        "x = a-b>c\n",
        "x = (a) - b > c\n",
        "x = (a) -b > c\n",
        "x = f(a) - b > c\n",
        "x = f(a)-1 > -c\n",
        "x = a > -b\n",
        "x = \"a -> b\" <!-- a -> b -->\n",
    );
    assert_parse("minus_signs_beside_a_comparison", Entry::Body, input, &[]);
    let checked = check(Entry::Content, "<p>a -> b, (number a) -> a</p>\n");
    assert_eq!(checked.diags, []);
}
