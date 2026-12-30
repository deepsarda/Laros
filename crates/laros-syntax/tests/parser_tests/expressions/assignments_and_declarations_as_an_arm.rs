//! An arm without braces is "an expression, or an `if` or a `for` statement. … Anything else goes in
//! braces" (Language specification → Patterns → Arms, rule 3). So the advice for a declaration or an
//! assignment there has them: `number x = 2` alone would be refused in turn.

use laros_diagnostics::{
    messages::S147,
    words::Place::{Between, Statement},
};

use crate::around::{assert_none, differs};
use crate::type_errors::{no_type_of_laros_behind, type_behind};
use crate::{Diag, Entry, assert_parse, at, diag, of_word};

/// Texts with `§` for what stands after an arm's `=>`.
const ARMS: [(Entry, &str); 6] = [
    (Entry::Body, "match (s) {\n  1 => §\n  _ => 3\n}\ny = 2\n"),
    (Entry::Body, "match (s) { 1 => §; _ => 3 }\ny = 2\n"),
    (Entry::Body, "match (s) {\n  1 => 3\n  _ => §\n}\ny = 2\n"),
    (
        Entry::Body,
        "z = match (s) {\n  1 => §\n  _ => 3\n}\ny = 2\n",
    ),
    (
        Entry::File,
        "function void f() {\n  match (s) {\n    A(b) => §\n    _ => {}\n  }\n  g()\n}\nnumber n = 1\n",
    ),
    (Entry::MatchArms, "1 => §\n_ => 3\n"),
];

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
    for place in ARMS {
        for word in words {
            let written = format!("{word} x = 2");
            wrong.extend(differs(place, &written, "{ g() }", |start| {
                of_word(word, Statement, start..start + word.len())
            }));
        }
    }
    assert_none(&wrong, ARMS.len() * words.len());
}

#[test]
fn a_colon_equals_as_an_arm_is_one_error() {
    let mut wrong = Vec::new();
    for place in ARMS {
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
    assert_none(&wrong, ARMS.len() * WITH_A_COLON_EQUALS.len());
}

#[test]
fn a_declaration_with_its_type_after_its_name_as_an_arm_is_one_error() {
    let mut wrong = Vec::new();
    let declarations = [
        ("x: number", " = 2", Some("number x")),
        ("x: List<string>", " = f(2)", Some("List<string> x")),
        ("x: string[]", " = f(2)", None),
    ];
    for place in ARMS {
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
    assert_none(&wrong, ARMS.len() * declarations.len());
}

/// The error over `written`, an assignment of Laros that starts at `start`, with the braces that its quick fix
/// writes.
fn needs_braces(start: usize, written: &str) -> Diag {
    let at = start..start + written.len();
    diag(S147::Assignment {}, at, written).not_safe(&format!("{{ {written} }}"))
}

#[test]
fn an_assignment_as_an_arm_is_one_error_over_it_that_writes_the_braces() {
    let assignments = [
        "x = 2",
        "x += 2",
        "a.b = 2",
        "l[0] = 2",
        "l[0] += 2",
        "l[0][1] = f(2)",
        "l[l[0]].b = \"c\"",
    ];
    let mut wrong = Vec::new();
    for place in ARMS {
        for written in assignments {
            wrong.extend(differs(place, written, "{ g() }", |start| {
                needs_braces(start, written)
            }));
        }
    }
    assert_none(&wrong, ARMS.len() * assignments.len());
}

#[test]
fn a_declaration_as_an_arm_is_one_error_over_it() {
    let declarations = ["number x = 2", "mut number x = 2", "List<string> x = f(2)"];
    let mut wrong = Vec::new();
    for place in ARMS {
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
    assert_none(&wrong, ARMS.len() * declarations.len());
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
    let start = |text: &str| at(input, text, 0).start;
    let no_sign = |nth| of_word(":=", Between, at(input, ":=", nth));
    assert_parse(
        "assignments_and_declarations_as_an_arm",
        Entry::Body,
        input,
        &[
            no_sign(0),
            no_sign(1).safe("="),
            needs_braces(start("l[0] = 2"), "l[0] = 2"),
            of_word("let", Statement, at(input, "let", 0)),
        ],
    );
}
