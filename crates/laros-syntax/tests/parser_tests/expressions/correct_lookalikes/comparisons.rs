//! `<` and `>` beside names that could be types. "In an expression, `<` after a name opens type
//! arguments only when" what's up to the `>` reads as types, each name in it could be a type, and a `(`
//! follows. "Otherwise it's less-than" (Language specification → Markup → Modes → Where a tag can start,
//! rule 3).

use super::{PLACES, assert_correct};
use crate::{Entry, assert_parse};

const COMPARISONS: [&str; 26] = [
    "a < b",
    "a > b",
    "a <= b",
    "a >= b",
    "a<b",
    "a>b",
    "A < b",
    "a < B",
    "A < B",
    "A > B",
    "High < task.priority",
    "task.priority > High",
    "a.b < c.d",
    "a < b + 1",
    "a < -b",
    "a > -b",
    "a - 1 > b",
    "a < (b)",
    "a < f(b)",
    "f(a) < g(b)",
    "l[0] < l[1]",
    "a < b == c > d",
    "(a < b) == (c > d)",
    "a < b && c > d",
    "a < b || c > (d)",
    "f(a) < b && c > (d)",
];

#[test]
fn a_comparison_beside_a_name_that_could_be_a_type_has_no_error() {
    assert_correct(&COMPARISONS, &PLACES);
}

#[test]
fn a_comparison_has_no_error_as_a_condition() {
    let conditions = [
        (Entry::Body, "if (§) { g() }\ny = 1\n"),
        (Entry::Body, "while (§) { g() }\ny = 1\n"),
        (Entry::Body, "x = if (§) a else b\ny = 1\n"),
        (Entry::Body, "x = l.filter((Todo t) => §)\ny = 1\n"),
        (Entry::Content, "<p>@if (§) { <b>x</b> }</p>\n<i>z</i>\n"),
        (Entry::Content, "<p hidden=@{§}>x</p>\n"),
    ];
    assert_correct(&COMPARISONS, &conditions);
}

/// The spec's examples of two arguments that could be one call with type arguments, two whose names are
/// types in other languages, and the calls that are.
#[test]
fn the_trees_of_two_comparisons_as_arguments_and_of_type_arguments() {
    let input = concat!(
        "both(a < b, c > (d))\n",
        "both((a < Low), High > (d))\n",
        "both(A < b, C > (d))\n",
        "x = f(a<int, int>(b), c<num, d>(e))\n",
        "x = [a < b, c > d]\n",
        "firstN<number>(scores, count: 3)\n",
        "x = http.get<Rate>(url)\n",
        "x = Set<string>()\n",
        "x = f<Todo>(a) < b\n",
        "Map<string, List<number>> m = {}\n",
    );
    assert_parse("comparisons_beside_type_arguments", Entry::Body, input, &[]);
}
