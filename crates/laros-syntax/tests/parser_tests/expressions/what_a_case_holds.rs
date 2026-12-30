//! What stands behind the arrow of a case, and in front of it. "An arm without braces is one statement. … Where
//! the `match` stands decides which statements those are", and an arm with braces is a block (Language
//! specification → Patterns → Arms, rule 3). "Arms are tried in order, and the first that matches runs" (rule
//! 1), so an `if` in front of the arrow can't send a value on to the next case. A list has no pattern at all.

use laros_diagnostics::{
    Message,
    messages::{S147, S200, S203},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// Texts with § for a case.
const PLACES: [(Entry, &str); 7] = [
    (Entry::Body, "x = match (s) {\n  §\n  B => 1\n}\ny = 2\n"),
    (Entry::Body, "x = match (s) {\n  B => 1\n  §\n}\ny = 2\n"),
    (Entry::Body, "match (s) {\n  §\n  B(n) => g(n)\n}\ny = 2\n"),
    (Entry::Body, "match (s) {\n  §\n}\ny = 2\n"),
    (Entry::Body, "g(1, match (s) { §; _ => 2 })\ny = 2\n"),
    (
        Entry::File,
        "function void f(Status s) {\n  match (s) {\n    A => g()\n    §\n    _ => g()\n  }\n}\nrecord R { string s }\n",
    ),
    (
        Entry::Content,
        "<p>@{match (s) { §; _ => 2 }} b</p>\n<i>c</i>",
    ),
];

/// Those of them in which the `match` is a value in a statement, so that a case without braces holds a value.
const OF_A_VALUE: [(Entry, &str); 4] = [PLACES[0], PLACES[1], PLACES[4], PLACES[6]];

/// Those in which it's a statement of its own, so that a case without braces holds any but a declaration.
const OF_A_STATEMENT: [(Entry, &str); 3] = [PLACES[2], PLACES[3], PLACES[5]];

/// Puts each wrong case in each place. The first `«…»` of a case is what its one error marks.
#[track_caller]
fn assert_one_error(cases: &[(&str, &str)], places: &[(Entry, &str)], says: impl Fn() -> Message) {
    let mut wrong = Vec::new();
    for (marked, right) in cases {
        let (before, rest) = marked.split_once('«').expect("a mark");
        let (mark, after) = rest.split_once('»').expect("the mark's end");
        for place in places {
            let case = format!("{before}{mark}{after}");
            wrong.extend(differs(*place, &case, right, |start| {
                let start = start + before.len();
                diag(says(), start..start + mark.len(), mark)
            }));
        }
    }
    assert_none(&wrong, cases.len() * places.len());
}

#[test]
fn a_second_thing_behind_an_arrow_is_one_error_at_that_thing() {
    assert_one_error(
        &[
            ("A => a() «b()»", "A => { a(); b() }"),
            ("A => a() «b(1, 2)»", "A => { a(); b(1, 2) }"),
            ("A => \"a\" «b»", "A => { \"a\"; b }"),
            ("1 | 2 => a() «return b»", "1 | 2 => { a(); return b }"),
        ],
        &PLACES,
        || S147::SeveralThings {}.into(),
    );
    assert_one_error(
        &[
            ("A => n = 1 «b(n)»", "A => { n = 1; b(n) }"),
            ("A => n += c «m = n»", "A => { n += c; m = n }"),
            ("A => return b «c()»", "A => { return b; c() }"),
            (
                "A => while (b) { g() } «c()»",
                "A => { while (b) { g() }; c() }",
            ),
        ],
        &OF_A_STATEMENT,
        || S147::SeveralThings {}.into(),
    );
}

/// The first two things stand on lines, as Python and a `switch` have them.
#[test]
fn a_second_thing_on_the_line_below_is_one_error_at_that_thing() {
    assert_one_error(
        &[
            ("A => a()\n  «b()»", "A => { a(); b() }"),
            ("A =>\n    a()\n    «b(1, 2)»", "A => { a(); b(1, 2) }"),
            ("A => a()\n  «n = 1»\n  b(n)", "A => { a(); n = 1; b(n) }"),
        ],
        &PLACES[..4],
        || S147::SeveralThings {}.into(),
    );
    assert_one_error(
        &[
            ("A => n = 1\n  «m = 2»", "A => { n = 1; m = 2 }"),
            (
                "A => n = 1\n    «b(n)»\n    c()",
                "A => { n = 1; b(n); c() }",
            ),
            (
                "A =>\n    n += 1\n    «return n»",
                "A => { n += 1; return n }",
            ),
            ("A => n = 1; «m = 2»", "A => { n = 1; m = 2 }"),
        ],
        &OF_A_STATEMENT[..2],
        || S147::SeveralThings {}.into(),
    );
}

/// Nothing could read what a declaration in an arm of its own declares.
#[test]
fn a_declaration_needs_braces_in_every_case() {
    assert_one_error(
        &[
            ("A => «number n = b / 2»", "A => { number n = b / 2 }"),
            (
                "A => «mut Todo t = f(a, b)»",
                "A => { mut Todo t = f(a, b) }",
            ),
        ],
        &PLACES,
        || S147::SeveralThings {}.into(),
    );
}

#[test]
fn a_statement_without_a_value_needs_braces_in_the_case_of_a_value() {
    assert_one_error(
        &[
            ("A => «break»", "A => { break }"),
            ("A => «continue»", "A => { continue }"),
            ("A => «while (b) { g() }»", "A => { while (b) { g() } }"),
        ],
        &OF_A_VALUE,
        || S147::SeveralThings {}.into(),
    );
}

/// Where the `match` is a value, a `return` may be meant for the function or for the whole `match`. Both are told, and
/// the quick fix, which writes the braces, is for the first of them. So it isn't a safe one.
#[test]
fn a_return_in_the_case_of_a_value_is_one_error_that_writes_the_braces() {
    for returned in [
        "return",
        "return b",
        "return \"b; c\"",
        "return f(b, c)",
        "return f(\n    b,\n    c,\n  )",
        "return { \"b\": 1 }",
        "return if (b) 1 else 2",
        "return match (b) { 1 => 2; _ => 3 }",
    ] {
        for (entry, place) in OF_A_VALUE {
            for pattern in ["A", "1 | 2", "A(b, c)", "_"] {
                let input = place.replace('§', &format!("{pattern} => {returned}"));
                let right = place.replace('§', &format!("{pattern} => {{ {returned} }}"));
                let checked = check(entry, &input);
                let [error] = &checked.diags[..] else {
                    panic!("one error is wanted: {input:?}\n{:?}", checked.diags);
                };
                assert_eq!(checked.found, checked.diags, "{input:?}");

                let start = input.find("=> return").expect("the arrow") + "=> ".len();
                let expected = diag(S147::Return {}, start..start + "return".len(), "return");
                let bare = Diag {
                    not_safe: None,
                    over: None,
                    ..error.clone()
                };
                assert_eq!(bare, expected, "{input:?}");

                let written = error
                    .not_safe
                    .as_deref()
                    .expect("a quick fix, not a safe one");
                let mut mended = input.clone();
                mended.replace_range(error.over.clone().unwrap_or(error.at.clone()), written);
                assert_eq!(mended, right, "{input:?}");
                assert_eq!(check(entry, &right).found, [], "{right:?}");
            }
        }
    }
}

#[test]
fn an_if_in_front_of_an_arrow_is_one_error_at_the_if() {
    assert_one_error(
        &[
            ("number n «if» (n > 1) => \"a\"", "number n => \"a\""),
            ("n «if» (n > 1) => \"a\"", "n => \"a\""),
            ("n «if» n > 1 => \"a\"", "n => \"a\""),
            ("n «if» n > 1 && f(n) => f(n, 1)", "n => f(n, 1)"),
            (
                "Paid(by) «if» by == a => { f(by) }",
                "Paid(by) => { f(by) }",
            ),
            ("1 | 2 «if» (b) => [1, 2]", "1 | 2 => [1, 2]"),
            ("_ «if» (b) => if (c) 1 else 2", "_ => if (c) 1 else 2"),
        ],
        &PLACES,
        || S203 {}.into(),
    );
}

/// `60..=89` of Rust, and `when` of C#.
#[test]
fn a_range_or_a_when_in_front_of_an_arrow_is_one_error_there() {
    assert_one_error(
        &[
            ("60«.».=89 => \"a\"", "60 => \"a\""),
            ("90«.». => f(1)", "90 => f(1)"),
            ("number n «when» n > 5 => f(n)", "number n => f(n)"),
            ("n «when» (n > 5) => { f(n) }", "n => { f(n) }"),
        ],
        &PLACES,
        || S203 {}.into(),
    );
}

/// Below another case without a `,` it goes on with that one's value: `1 >= 90`.
#[test]
fn a_comparison_as_the_first_case_is_one_error_at_its_sign() {
    let places = [PLACES[0], PLACES[2], PLACES[3], PLACES[4], PLACES[6]];
    assert_one_error(
        &[
            ("«>»= 90 => \"a\"", "90 => \"a\""),
            ("«<» 5 => f(1)", "5 => f(1)"),
        ],
        &places,
        || S203 {}.into(),
    );
}

#[test]
fn comparisons_as_cases_on_lines_of_their_own_are_an_error() {
    let input = "x = match (n) {\n  >= 90 => \"A\"\n  >= 80 => \"B\"\n  _ => \"C\"\n}\ny = 2\n";
    assert_ne!(check(Entry::Body, input).diags, []);
}

/// Several cases with an `if` have an error each, and so has each other mistake on a line of its own.
#[test]
fn each_case_with_an_if_in_front_of_its_arrow_has_its_error() {
    let input =
        "x = match (n) {\n  0 => 1\n  a if a > 5 => 2\n  a if a > 3 => 3\n  _ => 4\n}\ny = 2\n";
    let expected = [at(input, "if", 0), at(input, "if", 1)].map(|at| diag(S203 {}, at, "if"));
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, expected);
    assert_eq!(checked.found, expected);
}

#[test]
fn a_list_as_a_case_is_one_error_over_the_list() {
    assert_one_error(
        &[
            ("«[]» => \"a\"", "_ => \"a\""),
            ("«[ ]» => \"a\"", "_ => \"a\""),
            ("«[a]» => f(a)", "_ => f(a)"),
            ("«[1, 2]» => \"a\"", "_ => \"a\""),
            (
                "«[first, second]» => f(first, second)",
                "_ => f(first, second)",
            ),
            ("«[A(b), _]» => { f(b) }", "_ => { f(b) }"),
            ("«[[a], []]» => a", "_ => a"),
            // The rest of a list, as in Rust, JavaScript and Python.
            ("«[first, ..]» => first", "_ => first"),
            ("«[first, ..rest]» => f(rest)", "_ => f(rest)"),
            ("«[first, ...rest]» => f(rest)", "_ => f(rest)"),
            ("«[first, *rest]» => f(rest)", "_ => f(rest)"),
        ],
        &PLACES,
        || S200::ListAsACase {}.into(),
    );
}

#[test]
fn what_a_case_may_hold_and_a_list_as_its_value_are_correct() {
    for input in [
        "match (s) {\n  A => { return b }\n  B => { n = 1 }\n  C => { a(); b() }\n  _ => {}\n}\n",
        "match (s) {\n  A => if (b) { c() }\n  B => for (Todo t of ts) { b(t) }\n  _ => d()\n}\n",
        "match (s) {\n  A => return b\n  B => n = 1\n  _ => while (b) { c() }\n}\n",
        "x = match (s) { A => { return b }; B => { continue }; C => n == 1; _ => 2 }\n",
        "x = match (s) {\n  A => []\n  B(n) => [n, 1]\n  _ => [[1], []]\n}\n",
        "x = match (s) {\n  number n => if (n > 1) \"many\" else \"one\"\n  _ => \"none\"\n}\n",
        "x = match (s) {\n  A =>\n    f(1)\n      .g(2)\n  _ =>\n    [\n      1,\n    ]\n}\n",
        "x = match ([1, 2]) { l => l[0] }\n",
        "x = match (l.length) { 0 => \"none\"; 1 => \"one\"; _ => \"many\" }\n",
        "x = match (s) { A => a[0]; _ => match (b) { 1 => 2; _ => 3 } }\n",
    ] {
        assert_eq!(check(Entry::Body, input).found, [], "{input:?}");
    }
}
