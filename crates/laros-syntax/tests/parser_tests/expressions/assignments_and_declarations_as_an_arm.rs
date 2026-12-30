//! "An arm without braces is one statement. It's never a declaration, since nothing could read what that declares"
//! (Language specification → Patterns → Arms, rule 3), so the advice for one there has braces: `number x = 2` alone
//! would be refused in turn. An assignment is an arm where the `match` is a statement, which `one_statement_as_an_arm`
//! checks. Where the `match` is a value, so is its arm, and an assignment is none.

use laros_diagnostics::{
    messages::{S147, S173},
    words::Place::{Between, Statement},
};

use crate::around::{assert_none, differs};
use crate::type_errors::{no_type_of_laros_behind, type_behind};
use crate::{Entry, assert_parse, at, diag, of_word};

/// Texts with `§` for what stands after an arm's `=>`, where the `match` is a statement.
const ARMS_OF_A_STATEMENT: [(Entry, &str); 5] = [
    (Entry::Body, "match (s) {\n  1 => §\n  _ => 3\n}\ny = 2\n"),
    (Entry::Body, "match (s) { 1 => §; _ => 3 }\ny = 2\n"),
    (Entry::Body, "match (s) {\n  1 => 3\n  _ => §\n}\ny = 2\n"),
    (
        Entry::File,
        "function void f() {\n  match (s) {\n    A(b) => §\n    _ => {}\n  }\n  g()\n}\nnumber n = 1\n",
    ),
    (Entry::MatchArms, "1 => §\n_ => 3\n"),
];

/// The same, where the `match` is a value in a statement.
const ARMS_OF_A_VALUE: [(Entry, &str); 6] = [
    (
        Entry::Body,
        "z = match (s) {\n  1 => §\n  _ => 3\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "number z = match (s) { 1 => §; _ => 3 }\ny = 2\n",
    ),
    (Entry::Body, "return match (s) {\n  1 => 3\n  _ => §\n}\n"),
    (Entry::Body, "g(1, match (s) { 1 => §; _ => 3 })\ny = 2\n"),
    // All that an arm of another one holds.
    (
        Entry::Body,
        "z = match (s) {\n  1 => match (t) {\n    1 => §\n    _ => 3\n  }\n  _ => 3\n}\ny = 2\n",
    ),
    (
        Entry::Content,
        "<p>@{match (s) { 1 => §; _ => 3 }} b</p>\n<i>c</i>",
    ),
];

/// The same, where the `match` shows markup.
const ARMS_OF_MARKUP: [(Entry, &str); 2] = [
    (
        Entry::File,
        "component C(Status s) {\n  match (s) {\n    1 => §\n    _ => <p>a</p>\n  }\n  <p>b</p>\n}\n",
    ),
    (
        Entry::Content,
        "<div>@match (s) { 1 => §; _ => <p>a</p> }</div>\n<i>c</i>",
    ),
];

/// Wherever a `match` with a value for each arm can stand.
fn arms() -> Vec<(Entry, &'static str)> {
    [&ARMS_OF_A_STATEMENT[..], &ARMS_OF_A_VALUE[..]].concat()
}

/// Values given with a `:=`.
const WITH_A_COLON_EQUALS: [&str; 6] = [
    "x := 2",
    "x := \"b\"",
    "a.b := 2",
    "l[0] := 2",
    "l[0].b := true",
    "x := f()",
];

#[test]
fn a_declaration_with_a_word_of_javascript_as_an_arm_is_one_error_at_the_word() {
    let mut wrong = Vec::new();
    let words = ["let", "var", "const"];
    for place in arms() {
        for word in words {
            let written = format!("{word} x = 2");
            wrong.extend(differs(place, &written, "{ g() }", |start| {
                of_word(word, Statement, start..start + word.len())
            }));
        }
    }
    assert_none(&wrong, arms().len() * words.len());
}

#[test]
fn a_colon_equals_as_an_arm_is_one_error() {
    let mut wrong = Vec::new();
    for place in ARMS_OF_A_STATEMENT {
        for written in WITH_A_COLON_EQUALS {
            wrong.extend(differs(place, written, "{ g() }", |start| {
                let start = start + at(written, ":=", 0).start;
                let error = of_word(":=", Between, start..start + 2);
                // Nobody makes a variable called `a.b`, so there it can only be a `=`.
                if written.starts_with("x ") {
                    error
                } else {
                    error.safe("=")
                }
            }));
        }
    }
    assert_none(
        &wrong,
        ARMS_OF_A_STATEMENT.len() * WITH_A_COLON_EQUALS.len(),
    );
}

/// "Changing a variable doesn't give you a value back", in an arm as in any other place of a value. Braces around it
/// wouldn't help, so nothing tells to write them.
#[test]
fn an_assignment_as_an_arm_that_is_a_value_is_one_error_at_its_sign() {
    let assignments = [
        ("x = 2", "="),
        ("x += 2", "+="),
        ("a.b = 2", "="),
        ("l[0] = 2", "="),
        ("l[0] -= 2", "-="),
        ("l[0][1] = f(2)", "="),
        ("l[l[0]].b = \"c\"", "="),
    ];
    let with_a_colon = WITH_A_COLON_EQUALS.map(|written| (written, ":="));
    // In markup, `x := 2` reads as text for the page.
    let places = [
        (&ARMS_OF_A_VALUE[..], &assignments[..]),
        (&ARMS_OF_A_VALUE[..], &with_a_colon[..]),
        (&ARMS_OF_MARKUP[..], &assignments[..]),
    ];
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (places, written) in places {
        for &place in places {
            for &(written, sign) in written {
                all += 1;
                wrong.extend(differs(place, written, "{ g() }", |start| {
                    let at = at(written, sign, 0);
                    let at = start + at.start..start + at.end;
                    diag(S173::InsideAValue {}, at, sign)
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_declaration_with_its_type_after_its_name_as_an_arm_is_one_error() {
    let mut wrong = Vec::new();
    let declarations = [
        ("x: number", " = 2", Some("number x")),
        ("x: List<string>", " = f(2)", Some("List<string> x")),
        ("x: string[]", " = f(2)", None),
    ];
    for place in arms() {
        for (typed, value, right) in declarations {
            wrong.extend(differs(
                place,
                &format!("{typed}{value}"),
                "{ g() }",
                |start| match right {
                    Some(right) => type_behind(start, typed, right),
                    None => no_type_of_laros_behind(start, typed),
                },
            ));
        }
    }
    assert_none(&wrong, arms().len() * declarations.len());
}

#[test]
fn a_declaration_as_an_arm_is_one_error_over_it() {
    let declarations = ["number x = 2", "mut number x = 2", "List<string> x = f(2)"];
    let places = [&arms()[..], &ARMS_OF_MARKUP[..]].concat();
    let mut wrong = Vec::new();
    for &place in &places {
        for written in declarations {
            wrong.extend(differs(place, written, "{ g() }", |start| {
                diag(
                    S147::SeveralThings {},
                    start..start + written.len(),
                    written,
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * declarations.len());
}

/// What starts like an assignment to an item and is a value, or the next arm's pattern.
#[test]
fn an_item_or_a_comparison_of_one_is_an_arms_value() {
    assert_parse(
        "items_as_an_arms_value",
        Entry::Body,
        concat!(
            "x = match (s) {\n",
            "  1 => l[0]\n",
            "  2 => l[0] == 2\n",
            "  3 => l[l[0]].b\n",
            "  4 => l[0].map((number n) => m = n)\n",
            "  _ => [0]\n",
            "}\n",
            "y = 2\n",
        ),
        &[],
    );
}

#[test]
fn the_trees_of_assignments_and_declarations_as_an_arm() {
    let input = concat!(
        "match (s) {\n",
        "  1 => x := 2\n",
        "  2 => a.b := 2\n",
        "  3 => l[0] = 2\n",
        "  4 => let x = 2\n",
        "  _ => {}\n",
        "}\n",
        "y = 2\n",
    );
    let no_sign = |nth| of_word(":=", Between, at(input, ":=", nth));
    assert_parse(
        "assignments_and_declarations_as_an_arm",
        Entry::Body,
        input,
        &[
            no_sign(0),
            no_sign(1).safe("="),
            of_word("let", Statement, at(input, "let", 0)),
        ],
    );
}

#[test]
fn the_tree_of_an_assignment_as_an_arm_that_is_a_value() {
    let input = "x = match (s) {\n  1 => n = 2\n  _ => 3\n}\ny = 2\n";
    let sign = at(input, "=", 2);
    assert_eq!(&input[..sign.end], "x = match (s) {\n  1 => n =");
    assert_parse(
        "assignment_as_an_arm_that_is_a_value",
        Entry::Body,
        input,
        &[diag(S173::InsideAValue {}, sign, "=")],
    );
}
