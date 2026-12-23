//! An arm without braces is "an expression, or an `if` or a `for` statement. … Anything else goes in
//! braces" (Language specification → Patterns → Arms, rule 3). So the advice for a declaration or an
//! assignment there has them, with another language's `:=` or `let` too: `number x = 2` alone would
//! be refused in turn.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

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

/// A word or a sign of another language, what's written with it, and the statement in Laros.
const OF_OTHER_LANGUAGES: [(&str, &str, &str, &str); 9] = [
    (":=", "x := 2", "with `=`", "number x = 2"),
    (":=", "x := \"b\"", "with `=`", "string x = \"b\""),
    (":=", "a.b := 2", "with `=`", "a.b = 2"),
    (":=", "l[0] := 2", "with `=`", "l[0] = 2"),
    (":=", "l[0].b := true", "with `=`", "l[0].b = true"),
    (":=", "x := f()", "with its type and `=`", "string x = …"),
    ("let", "let x = 2", "with its type", "mut number x = 2"),
    ("var", "var x = 2", "with its type", "mut number x = 2"),
    ("const", "const x = 2", "with its type", "number x = 2"),
];

/// The error at `sign` in `written`, which starts at `start`.
fn no_such(start: usize, (sign, written, how, statement): (&str, &str, &str, &str)) -> Diag {
    let code = if sign == ":=" { Code::S149 } else { Code::S156 };
    let from = start + at(written, sign, 0).start;
    diag(
        code,
        from..from + sign.len(),
        sign,
        &format!("Laros has no `{sign}`"),
        &format!("Put it in braces {how}, like: => {{ {statement} }}"),
    )
}

#[test]
fn a_statement_of_another_language_as_an_arm_is_one_error_that_writes_braces() {
    let mut wrong = Vec::new();
    for place in ARMS {
        for form in OF_OTHER_LANGUAGES {
            wrong.extend(differs(place, form.1, "{ g() }", |start| {
                no_such(start, form)
            }));
        }
    }
    assert_none(&wrong, ARMS.len() * OF_OTHER_LANGUAGES.len());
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
                        Code::S104,
                        start..start + typed.len(),
                        typed,
                        &format!(
                            "`{typed}` is in TypeScript's order: in Laros the type comes first"
                        ),
                        &format!("Put it in braces, like: => {{ {statement} }}"),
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
        Code::S146,
        start..start + written.len(),
        written,
        &format!("`{written}` is a statement, which an arm holds only in braces"),
        &format!("Put it in braces, like: => {{ {written} }}"),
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
    let of = |written: &str| {
        let form = OF_OTHER_LANGUAGES.iter().find(|form| form.1 == written);
        no_such(start(written), *form.expect("a form of the table"))
    };
    assert_parse(
        "assignments_and_declarations_as_an_arm",
        Entry::Body,
        input,
        &[
            of("x := 2"),
            of("a.b := 2"),
            needs_braces(start("l[0] = 2"), "l[0] = 2"),
            of("let x = 2"),
        ],
    );
}
