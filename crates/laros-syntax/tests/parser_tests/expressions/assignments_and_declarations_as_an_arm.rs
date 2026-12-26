//! An arm without braces is "an expression, or an `if` or a `for` statement. … Anything else goes in
//! braces" (Language specification → Patterns → Arms, rule 3). So the advice for a declaration or an
//! assignment there has them, with JavaScript's `let` too: `number x = 2` alone would be refused in turn.

use laros_diagnostics::words::Place::Between;
use laros_diagnostics::{
    NoteId,
    messages::{S104, S146, S156},
};

use crate::around::{assert_none, differs};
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

/// A word of JavaScript's, what's written with it, and the statement in Laros.
const WITH_A_WORD: [(&str, &str, &str); 3] = [
    ("let", "let x = 2", "mut number x = 2"),
    ("var", "var x = 2", "mut number x = 2"),
    ("const", "const x = 2", "number x = 2"),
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

/// The error at `word`, which starts at `start`.
fn no_word(start: usize, word: &str, statement: &str) -> Diag {
    let fix = NoteId::PutInBracesWithType.with([statement]);
    diag(S156 { word, fix }, start..start + word.len(), word)
}

#[test]
fn a_declaration_with_a_word_of_javascript_as_an_arm_is_one_error_that_writes_braces() {
    let mut wrong = Vec::new();
    for place in ARMS {
        for (word, written, statement) in WITH_A_WORD {
            wrong.extend(differs(place, written, "{ g() }", |start| {
                no_word(start, word, statement)
            }));
        }
    }
    assert_none(&wrong, ARMS.len() * WITH_A_WORD.len());
}

#[test]
fn a_colon_equals_as_an_arm_is_one_error() {
    let mut wrong = Vec::new();
    for place in ARMS {
        for written in WITH_A_COLON_EQUALS {
            wrong.extend(differs(place, written, "{ g() }", |start| {
                let start = start + at(written, ":=", 0).start;
                of_word(":=", Between, start..start + 2)
            }));
        }
    }
    assert_none(&wrong, ARMS.len() * WITH_A_COLON_EQUALS.len());
}

/// A type after its name is TypeScript's order, so the braces hold it in Laros's.
#[test]
fn a_declaration_with_its_type_after_its_name_as_an_arm_is_one_error_that_writes_braces() {
    let mut wrong = Vec::new();
    let declarations = [
        ("x: number", " = 2", "number x = 2"),
        ("x: string", " = \"b\"", "string x = \"b\""),
        ("x: string[]", " = f(2)", "List<string> x = …"),
    ];
    for place in ARMS {
        for (typed, value, statement) in declarations {
            wrong.extend(differs(
                place,
                &format!("{typed}{value}"),
                "{ g() }",
                |start| {
                    diag(
                        S104 {
                            found: typed,
                            fix: NoteId::PutInBraces.with([statement]),
                        },
                        start..start + typed.len(),
                        typed,
                    )
                },
            ));
        }
    }
    assert_none(&wrong, ARMS.len() * declarations.len());
}

/// The error over `written`, a statement of Laros that starts at `start`.
fn needs_braces(start: usize, written: &str) -> Diag {
    diag(
        S146 { statement: written },
        start..start + written.len(),
        written,
    )
}

#[test]
fn an_assignment_or_a_declaration_as_an_arm_is_one_error_over_it() {
    let statements = [
        "x = 2",
        "x += 2",
        "a.b = 2",
        "l[0] = 2",
        "l[0] += 2",
        "l[0][1] = f(2)",
        "l[l[0]].b = \"c\"",
        "number x = 2",
        "mut number x = 2",
        "List<string> x = f(2)",
    ];
    let mut wrong = Vec::new();
    for place in ARMS {
        for written in statements {
            wrong.extend(differs(place, written, "{ g() }", |start| {
                needs_braces(start, written)
            }));
        }
    }
    assert_none(&wrong, ARMS.len() * statements.len());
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
            no_sign(1),
            needs_braces(start("l[0] = 2"), "l[0] = 2"),
            no_word(start("let"), "let", "mut number x = 2"),
        ],
    );
}
