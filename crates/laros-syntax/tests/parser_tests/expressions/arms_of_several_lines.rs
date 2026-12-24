//! An arm with several statements on lines and no braces around them, as Python, Swift and a `switch`
//! have it. "An arm without braces is an expression, or one statement", and "an arm with braces is a
//! block" (Language specification → Patterns → Arms, rule 3). So it's one error, which writes the arm
//! with them: `A => { a(); b() }`.
//!
//! A line below an arm may be the next arm's pattern. It isn't one when it can't start a pattern, or
//! when it's a whole statement with no `=>` after it on its line.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for an arm in code: a value's and a statement's `match`, with the arm as the first
/// one, the last one, between two and alone.
const PLACES: [(Entry, &str); 9] = [
    (Entry::Body, "x = match (s) {\n  §\n  B => 1\n}\ny = 2\n"),
    (Entry::Body, "x = match (s) {\n  B => 1\n  §\n}\ny = 2\n"),
    (Entry::Body, "return match (s) {\n  §\n  _ => 2\n}\n"),
    (Entry::Body, "g(1, match (s) {\n  §\n  n => n\n})\ny = 2\n"),
    (Entry::Body, "match (s) {\n  §\n  B(n) => g(n)\n}\ny = 2\n"),
    (
        Entry::Body,
        "match (s) {\n  B => { g() }\n  §\n  User u => g(u)\n}\ny = 2\n",
    ),
    (Entry::Body, "match (s) {\n  §\n}\ny = 2\n"),
    (
        Entry::Body,
        "match (s) {\n  §\n\n  \"b\" | \"c\" => g()\n}\ny = 2\n",
    ),
    (
        Entry::File,
        "function void f(Status s) {\n  match (s) {\n    §\n    _ => g()\n  }\n}\nrecord R { string s }\n",
    ),
];

/// An arm's statements. An expression stands first, since that alone is an arm with nothing wrong.
const STATEMENTS: [&[&str]; 14] = [
    &["a()", "b()"],
    &["a()", "b(1, 2)"],
    &["a(id: 1)", "cart.items.add(x)"],
    &["a()?", "b()?"],
    &["a()", "b()", "c()"],
    &["a()", "n = 1"],
    &["a()", "n += 1", "b(n)"],
    &["a()", "return"],
    &["a()", "return b"],
    &["a()", "number n = 1", "b(n)"],
    &["a()", "mut Todo t = first", "b(t)"],
    &["a()", "if (b) { c() }"],
    &["a()", "for (Todo t of ts) { b(t) }", "c()"],
    &["a()", "while (b) { c() }"],
];

/// The patterns that the arms have.
const PATTERNS: [&str; 4] = ["A", "A(n)", "\"a\"", "1 | 2"];

/// The error at the statement `second`, which starts at `start` and is one too many for its arm.
fn too_many(start: usize, second: &str, arm: &str) -> Diag {
    diag(
        Code::S147,
        start..start + second.len(),
        second,
        &format!("an arm without braces holds one thing, and `{second}` is left over"),
        &format!("Write `{arm}` instead."),
    )
}

#[test]
fn an_arm_of_several_lines_without_braces_is_one_error_that_writes_them() {
    let mut wrong = Vec::new();
    // The first statement stands on the line of the `=>`, or on one of its own as the others. These
    // may stand left of their arm, or of the whole `match`: "indentation has no meaning in Laros"
    // (Compiler → 10. The front end → The parser → Recovery, rule 4), and nothing here is left open.
    let layouts = [
        (" ", "\n      "),
        ("\n      ", "\n      "),
        (" ", "\n\n  "),
        (" ", "\n"),
    ];
    for place in PLACES {
        for pattern in PATTERNS {
            for statements in STATEMENTS {
                for (before, between) in layouts {
                    let head = format!("{pattern} =>{before}{}{between}", statements[0]);
                    let written = format!("{head}{}", statements[1..].join(between));
                    let arm = format!("{pattern} => {{ {} }}", statements.join("; "));
                    wrong.extend(misleads(place, Slip::whole(&written, &arm), |start| {
                        too_many(start + head.len(), statements[1], &arm)
                    }));
                }
            }
        }
    }
    let all = PLACES.len() * PATTERNS.len() * STATEMENTS.len() * layouts.len();
    assert_none(&wrong, all);
}

#[test]
fn the_tree_of_arms_of_several_lines_keeps_the_arms_and_the_declarations_around_them() {
    let input = concat!(
        "function void f(Status s) {\n",
        "  match (s) {\n",
        "    Paid => save()\n",
        "      close()\n",
        "    Sent(by) =>\n",
        "      save(by)\n",
        "      count = 1\n",
        "      close()\n",
        "    _ => stop()\n",
        "  }\n",
        "  close()\n",
        "}\n",
        "record R { string s }\n",
    );
    let error = |second: &str, arm: &str| {
        too_many(
            at(input, &format!("      {second}\n"), 0).start + 6,
            second,
            arm,
        )
    };
    let checked = assert_parse(
        "arms_of_several_lines",
        Entry::File,
        input,
        &[
            error("close()", "Paid => { save(); close() }"),
            error("count = 1", "Sent(by) => { save(by); count = 1; close() }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// The line below an arm is the next arm's pattern, or goes on with the arm's value.
#[test]
fn a_pattern_or_the_rest_of_a_value_below_an_arm_has_no_error() {
    let input = concat!(
        "x = match (s) {\n",
        "  A => a()\n",
        "  b => b\n",
        "}\n",
        "x = match (s) {\n",
        "  A => a()\n",
        "  B(b) => b\n",
        "  C => a\n",
        "    .b()\n",
        "    .c()\n",
        "  User u => u.name ||\n",
        "    b()\n",
        "  D | E => a\n",
        "    || b()\n",
        "  F =>\n",
        "    a()\n",
        "  G => a(\n",
        "    b(),\n",
        "    c()\n",
        "  )\n",
        "  H => {\n",
        "    a()\n",
        "    b()\n",
        "  }\n",
        "  number n => n\n",
        "}\n",
        "match (s) {\n",
        "  A => if (a) {\n",
        "    b()\n",
        "    c()\n",
        "  }\n",
        "  _ => a()\n",
        "}\n",
        "b()\n",
    );
    let checked = assert_parse("arms_with_a_pattern_below_them", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 13);
}

/// A `=>` on the line below its pattern "only ever continues what came before it" (Language
/// specification → Lexical structure → Statements and line breaks, rule 2), and inside a case's
/// parentheses "a line break never ends a statement" (rule 3).
#[test]
fn a_pattern_over_lines_and_its_arrow_below_it_have_no_error() {
    let input = concat!(
        "match (s) {\n",
        "  A => a()\n",
        "  number n\n",
        "    => n\n",
        "  E(\n",
        "    b,\n",
        "    c,\n",
        "  ) => f(b, c)\n",
        "  B\n",
        "  | C\n",
        "  => 1\n",
        "  _ => for (number i of l) { b(i) }\n",
        "}\n",
    );
    let checked = assert_parse("patterns_over_lines", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 5);
}

/// With a `=>` after it, what looks like a call is a case in lowercase, as it is under any other arm.
#[test]
fn a_lowercase_case_below_an_arm_is_no_call() {
    let input = "x = match (s) {\n  A => a()\n  paid(by) => by\n}\ny = 2\n";
    let expected = diag(
        Code::S142,
        at(input, "paid", 0),
        "paid",
        "`paid` isn't a case: a case's name starts with an uppercase letter",
        "Write it as its union declares it, like `Paid`.",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [expected]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
}

/// A name alone, or a case with its fields, may be the pattern of an arm that isn't whole yet, so
/// nothing says that it's a statement.
#[test]
fn a_pattern_still_being_typed_below_an_arm_lacks_its_arrow() {
    for pattern in ["B", "B(n)", "b", "\"b\"", "User u"] {
        let input = format!("x = match (s) {{\n  A => a()\n  {pattern}\n  C => c()\n}}\ny = 2\n");
        let expected = diag(
            Code::S020,
            at(&input, "C", 0),
            "C",
            "expected `=>`, found `C`",
            "Add `=>` here.",
        );
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}

/// The last one meets the `match`'s `}`, which isn't its to take.
#[test]
fn a_pattern_still_being_typed_as_the_last_arm_lacks_its_arrow() {
    for pattern in ["B", "B(n)", "b", "\"b\"", "User u"] {
        for end in ["\n", " "] {
            let input = format!("x = match (s) {{\n  A => a()\n  {pattern}{end}}}\ny = 2\n");
            let expected = diag(
                Code::S020,
                at(&input, "}", 0),
                "}",
                "expected `=>`, found `}`",
                "Add `=>` here.",
            );
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.diags, [expected], "{input:?}");
            assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input:?}");
        }
    }
}
