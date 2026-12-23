//! JavaScript's `c ? a : b` with markup in it, as React shows one of two: "`if (c) a else b`, and
//! for markup `if (c) { <p>a</p> } else { <b>b</b> }`, which stands in a body too" (Language
//! specification → Lexical structure → Operators and punctuation). It's one error at the `?`.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Places for a value, whose text goes on below. The first ones are statements.
const PLACES: [(Entry, &str); 21] = [
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "g();\n§;\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (
        Entry::File,
        "component A(boolean done) {\n  §\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component A(boolean done) {\n  <p>x</p>\n  §\n  <p>y</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "page Home(boolean done) {\n  g()\n  §\n}\n"),
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Body, "Markup m = §\ny = 2\n"),
    (Entry::Body, "x = (§)\ny = 2\n"),
    (Entry::Body, "x = [§, 1]\ny = 2\n"),
    (Entry::Body, "l.map((Todo t) => §)\ny = 2\n"),
    (Entry::File, "Markup m = §\nrecord R { string s }\n"),
    (
        Entry::File,
        "function Markup f(boolean done) {\n  return §\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "f(§)\ny = 2\n"),
    (Entry::Body, "f(a, §, b)\ny = 2\n"),
    (Entry::Body, "f(a, icon: §)\ny = 2\n"),
    (Entry::Content, "<p>@{§}</p>\n<p>y</p>\n"),
    (Entry::Content, "<div>x @{ § } y</div>\n<p>y</p>\n"),
    (Entry::Content, "<Card icon=@{§} />\n<p>y</p>\n"),
    (
        Entry::Content,
        "<Card icon=@{§} title=\"a\">x</Card>\n<p>y</p>\n",
    ),
    (
        Entry::Content,
        "<ul>@if (a) { <li>@{§}</li> }</ul>\n<p>y</p>\n",
    ),
];

/// What's written, up to its `?` and after it.
const TERNARIES: [(&str, &str); 19] = [
    ("done ", " <p>a</p> : <b>b</b>"),
    ("done ", " (<p>a</p>) : (<b>b</b>)"),
    ("done ", " (<p>a</p>) : <b>b</b>"),
    ("done ", " (\n  <p>a</p>\n) : (\n  <b>b</b>\n)"),
    ("done ", " (\n  <p>\n    a\n  </p>\n) : null"),
    ("done\n    ", " <p>a</p>\n    : <b>b</b>"),
    ("done\n    ", " (<p>a</p>)\n    : (<b>b</b>)"),
    ("done ", " <p>a</p> :\n    <b>b</b>"),
    // One side with markup is enough.
    ("done ", " <p>a</p> : null"),
    ("done ", " null : <b>b</b>"),
    ("done ", " \"a\" : <b>b</b>"),
    ("done ", " <Card title=\"a\" /> : <b>b</b>"),
    ("done ", " <img src=\"/a.png\" alt=\"\"> : null"),
    // The `?` and the `:` of the text are no operators.
    ("done ", " <p>a ? b : c</p> : <b title=\"a ? b : c\">b</b>"),
    ("done ", " <p>@{a}: @{b}</p> : <b>b</b>"),
    ("!done ", " <p>a</p> : <b>b</b>"),
    ("n > 1 && done ", " <p>a</p> : <b>b</b>"),
    ("l.any((Todo t) => t.done) ", " <p>a</p> : <b>b</b>"),
    ("a is Admin ", " <p>a</p> : <b>b</b>"),
];

/// The error at the `?` that starts at `start`.
fn no_ternary(start: usize, fix: &str) -> Diag {
    diag(
        Code::S059,
        start..start + 1,
        "?",
        "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
        fix,
    )
}

const FOR_MARKUP: &str = "Write if (c) { <p>a</p> } else { <b>b</b> }.";

/// The right text in each place is what's advised, so it's checked to be valid there too.
#[test]
fn a_ternary_of_markup_is_one_error_whose_advice_is_an_if_with_braces() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (condition, values) in TERNARIES {
            let written = format!("{condition}?{values}");
            let right = "if (done) { <p>a</p> } else { <b>b</b> }";
            wrong.extend(differs(place, &written, right, |start| {
                no_ternary(start + condition.len(), FOR_MARKUP)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * TERNARIES.len());
}

/// Markup in the condition is none of the two values.
#[test]
fn a_ternary_of_other_values_keeps_the_advice_with_no_braces() {
    let mut wrong = Vec::new();
    let values = PLACES.iter().skip(6);
    let rows = [
        ("done ", " a : b"),
        ("done ", " \"<p>a</p>\" : \"\""),
        ("done ", " (a) : (b)"),
        ("done ", " a < b : c > d"),
        ("f(<p>a</p>) ", " a : b"),
    ];
    for place in values.clone() {
        for (condition, both) in rows {
            let written = format!("{condition}?{both}");
            wrong.extend(differs(*place, &written, "if (done) a else b", |start| {
                no_ternary(start + condition.len(), "Write if (c) a else b.")
            }));
        }
    }
    assert_none(&wrong, values.count() * rows.len());
}

/// Each `?` is a mistake of its own, so a ternary in the other one's place has its own error.
#[test]
fn each_ternary_of_a_chain_has_the_advice_for_its_own_values() {
    let input = concat!(
        "component A(number n) {\n",
        "  n == 0 ? <p>none</p> : n == 1 ? <p>one</p> : <b>@{n > 9 ? \"many\" : \"some\"}</b>\n",
        "  <p>y</p>\n",
        "}\n",
    );
    let question = |nth| at(input, "?", nth).start;
    assert_parse(
        "ternaries_of_markup_in_a_chain",
        Entry::File,
        input,
        &[
            no_ternary(question(0), FOR_MARKUP),
            no_ternary(question(1), FOR_MARKUP),
            no_ternary(question(2), "Write if (c) a else b."),
        ],
    );
}
