//! `s is Circle | Square`, as TypeScript and C# test for one of several types: "`a is Circle || a is
//! Square`" (Language specification → Lexical structure → Operators and punctuation). Read as an
//! operator, the `|` would lead to `s is Circle || Square`, which tests nothing for the second. So it's
//! one error from the `is` to the last type, whose advice writes every test out.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs, holds_whole};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error of `test`, which starts with its `is` at byte `start`, with `fix`.
fn no_alternatives(start: usize, test: &str, fix: &str) -> Diag {
    let shown: Vec<&str> = test.split_whitespace().collect();
    diag(
        Code::S149,
        start..start + test.len(),
        test,
        &format!("Laros has no `{}`", shown.join(" ")),
        fix,
    )
}

/// What's wrong with `test` after the value `value` in `text`, if anything, where the advice is `laros`.
fn differs_from(place: (Entry, &str), value: &str, test: &str, laros: &str) -> Option<String> {
    let fix = format!("Write `{laros}` instead.");
    differs(place, &format!("{value} {test}"), laros, |start| {
        no_alternatives(start + value.len() + 1, test, &fix)
    })
}

/// Tests, and each as Laros writes it after a value `s`.
const TESTS: [(&str, &str); 15] = [
    ("is Circle | Square", "s is Circle || s is Square"),
    ("is Circle|Square", "s is Circle || s is Square"),
    (
        "is Circle | Square | Line",
        "s is Circle || s is Square || s is Line",
    ),
    (
        "is ui.Circle | ui.Square",
        "s is ui.Circle || s is ui.Square",
    ),
    ("is string | number", "s is string || s is number"),
    (
        "is List<string> | Map<string, number>",
        "s is List<string> || s is Map<string, number>",
    ),
    // Python and C# have a word for it.
    ("is Circle or Square", "s is Circle || s is Square"),
    ("instanceof Circle | Square", "s is Circle || s is Square"),
    // A value is compared: "`x is null` … is `x == null`" (Expressions → is, rule 1).
    ("is Circle | null", "s is Circle || s == null"),
    ("is Circle | undefined", "s is Circle || s == null"),
    ("is Circle | nil", "s is Circle || s == null"),
    ("is null | Square", "s == null || s is Square"),
    ("is Circle | 1", "s is Circle || s == 1"),
    ("is Circle | \"a\"", "s is Circle || s == \"a\""),
    (
        "is Circle | Square | null",
        "s is Circle || s is Square || s == null",
    ),
];

/// Places where nothing beside the test binds tighter than a `||`.
const PLACES: [(Entry, &str); 13] = [
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "if (§) { g() }\nz = 1\n"),
    (Entry::Body, "while (§) { g() }\nz = 1\n"),
    (Entry::Body, "x = if (§) 1 else 2\nz = 1\n"),
    (Entry::Body, "g(§, 1)\nz = 1\n"),
    (Entry::Body, "x = !(§)\nz = 1\n"),
    (Entry::Body, "x = [§, b]\nz = 1\n"),
    (Entry::Body, "x = § || b\nz = 1\n"),
    (Entry::Body, "match (a) {\n  A => §\n  B => c\n}\nz = 1\n"),
    (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n"),
    (Entry::Content, "<p>@if (§) { <b>x</b> }</p>\n<i>z</i>\n"),
    (
        Entry::File,
        "component C(Shape s) {\n  if (§) { <p>a</p> }\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn several_types_after_an_is_are_one_error_that_writes_each_test_out() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (test, laros) in TESTS {
            wrong.extend(differs_from(place, "s", test, laros));
        }
    }
    assert_none(&wrong, PLACES.len() * TESTS.len());
}

/// "From the tightest binding to the loosest" (Expressions → Precedence): `&&`, `==` and the rest take
/// one of the tests alone, and "mixing `??` with `&&` or `||` needs parentheses".
#[test]
fn beside_an_operator_that_would_take_one_test_alone_they_are_in_parentheses() {
    let mut wrong = Vec::new();
    let texts = [
        "x = § && b\nz = 1\n",
        "x = b && §\nz = 1\n",
        "if (§ && b) { g() }\nz = 1\n",
        "x = b != §\nz = 1\n",
        "x = § ?? b\nz = 1\n",
        "x = b ?? §\nz = 1\n",
    ];
    for text in texts {
        for (test, laros) in TESTS {
            let laros_in_parens = format!("({laros})");
            wrong.extend(differs_from(
                (Entry::Body, text),
                "s",
                test,
                &laros_in_parens,
            ));
            let written = check(Entry::Body, &text.replace('§', &laros_in_parens));
            assert!(holds_whole(&written.root(), laros), "{laros:?} in {text:?}");
        }
    }
    assert_none(&wrong, texts.len() * TESTS.len());
}

/// `(b || s is Circle) || s is Square` is true where `b || (s is Circle || s is Square)` is, and
/// computes the same, so one more `||` in front of the tests needs no parentheses.
#[test]
fn behind_another_or_they_need_no_parentheses() {
    for (test, laros) in TESTS {
        let input = format!("x = b || s {test}\nz = 1\n");
        let error = no_alternatives(
            "x = b || s ".len(),
            test,
            &format!("Write `{laros}` instead."),
        );
        assert_eq!(check(Entry::Body, &input).diags, [error], "{input:?}");
        let written = check(Entry::Body, &format!("x = b || {laros}\nz = 1\n"));
        assert_eq!(written.diags, [], "{laros:?}");
    }
}

/// "`x is not Admin` is `!(x is Admin)`", so with more types it's none of them.
#[test]
fn several_types_after_an_is_not_are_one_error_that_writes_none_of_them() {
    let rows = [
        ("is not Circle | Square", "!(s is Circle || s is Square)"),
        ("is not Circle or Square", "!(s is Circle || s is Square)"),
        ("is not Circle | null", "!(s is Circle || s == null)"),
        ("is not null | Square", "!(s == null || s is Square)"),
        // A name or fields there are part of the one mistake.
        ("is not Circle c | Square", "!(s is Circle || s is Square)"),
        ("is not Circle | Square c", "!(s is Circle || s is Square)"),
        ("is not Circle(r) | Square", "!(s is Circle || s is Square)"),
    ];
    let texts = [
        "x = §\nz = 1\n",
        "x = § && b\nz = 1\n",
        "if (§) { g() }\nz = 1\n",
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for (test, laros) in rows {
            wrong.extend(differs_from((Entry::Body, text), "s", test, laros));
        }
    }
    assert_none(&wrong, texts.len() * rows.len());
}

/// "Only a name or a field path narrows … bind the result to a name first" (Expressions → is, rule 5).
/// Written out, any other value would be computed once for each test too.
#[test]
fn a_tested_value_that_is_no_path_gets_a_name_first() {
    let mut wrong = Vec::new();
    for value in ["a.b", "a.b.kind", "self.kind"] {
        let laros = format!("{value} is Circle || {value} is Square");
        let place = (Entry::Body, "x = §\nz = 1\n");
        wrong.extend(differs_from(place, value, "is Circle | Square", &laros));
    }
    for value in [
        "f(s)", "a.f()", "s[0]", "a?.b", "(s)", "a + b", "-s", "await s",
    ] {
        for (text, tests) in [
            ("x = §\nz = 1\n", "value is Circle || value is Square"),
            (
                "x = § && b\nz = 1\n",
                "(value is Circle || value is Square)",
            ),
        ] {
            let written = format!("{value} is Circle | Square");
            wrong.extend(differs((Entry::Body, text), &written, "(c)", |start| {
                let fix = format!("Give it a name first, like `value`, and write `{tests}`.");
                no_alternatives(start + value.len() + 1, "is Circle | Square", &fix)
            }));
        }
    }
    assert_none(&wrong, 3 + 8 * 2);
}

/// "An operator at a line's end or start" goes on over it (Lexical structure → Statements and line
/// breaks), in brackets or not.
#[test]
fn alternatives_over_lines_are_one_error_with_its_advice_on_one_line() {
    let laros = "s is Circle || s is Square";
    let mut wrong = Vec::new();
    for (text, test) in [
        ("if (§) { g() }\nz = 1\n", "is Circle\n  | Square"),
        ("if (§) { g() }\nz = 1\n", "is Circle |\n  Square"),
        ("if (§) { g() }\nz = 1\n", "is Circle\r\n  | Square"),
        ("x = §\n", "is Circle |\n  Square"),
        ("if (b) {\n  x = §\n}\n", "is Circle |\n    Square"),
        ("g(\n  §\n)\nz = 1\n", "is Circle\n  | Square"),
    ] {
        wrong.extend(differs_from((Entry::Body, text), "s", test, laros));
    }
    assert_none(&wrong, 6);
}

/// A name or fields behind one of the types are a pattern's, and that's the one error.
#[test]
fn a_name_or_fields_behind_one_of_the_types_are_the_one_error() {
    let mut wrong = Vec::new();
    let rows = [
        ("s is Circle | Square c", "c"),
        ("s is Circle(r) | Square", "(r)"),
        ("s is Circle | Square(r)", "(r)"),
        ("s is Circle c | Square", "c"),
    ];
    for (written, pattern) in rows {
        let behind = written.rfind(pattern).expect("a pattern");
        for text in ["if (§) { g() }\nz = 1\n", "x = §\nz = 1\n"] {
            wrong.extend(differs((Entry::Body, text), written, "(d)", |start| {
                diag(
                    Code::S170,
                    start + behind..start + behind + pattern.len(),
                    pattern,
                    "a pattern can't follow `is`",
                    "To look inside a case, use `match`. To compare with a whole value, use `==`.",
                )
            }));
        }
    }
    assert_none(&wrong, rows.len() * 2);
}

/// JavaScript's `|`, at byte `start` between `s is Circle` and `value`: "the logical operator alone where a
/// side can only be a `boolean`, like … an `is`".
fn no_bar(start: usize, value: &str) -> Diag {
    diag(
        Code::S058,
        start..start + 1,
        "|",
        "`|` is JavaScript's bitwise OR operator, which Laros doesn't have",
        &format!("Write s is Circle || {value}."),
    )
}

/// Before a value it's JavaScript's operator, and so it is where another operator or a `.` takes the
/// name behind it.
#[test]
fn a_bar_before_a_value_is_javascripts_operator() {
    let mut wrong = Vec::new();
    let values = [
        "flags",
        "f(1)",
        "a.b",
        "ui.flags",
        "Plan.Free == plan",
        "Square + 1",
        "Square < b",
        "null == b",
        "\"a\".length",
        "\"a\" + b",
    ];
    for value in values {
        let written = format!("s is Circle | {value}");
        let place = (Entry::Body, "x = §\nz = 1\n");
        wrong.extend(differs(place, &written, "(c)", |start| {
            no_bar(start + "s is Circle ".len(), value)
        }));
    }
    assert_none(&wrong, values.len());
}

/// A value is missing behind the `|`, and the type on the line below declares a variable.
#[test]
fn a_declaration_below_a_bar_is_no_second_type() {
    for declaration in ["Todo t = a", "Square square = a", "List<Todo> l = []"] {
        let input = format!("x = s is Circle |\n{declaration}\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [no_bar(at(&input, "|", 0).start, "…")]);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input:?}");
    }
}

#[test]
fn the_trees_of_tests_for_several_types() {
    let input = concat!(
        "if (s is Circle | ui.Square && b) { g() }\n",
        "x = s is not Circle or null\n",
        "x = f(s) instanceof Circle | List<string>\n",
        "z = 1\n",
    );
    let error = |test: &str, fix: &str| no_alternatives(at(input, test, 0).start, test, fix);
    let checked = assert_parse(
        "tests_for_several_types",
        Entry::Body,
        input,
        &[
            error(
                "is Circle | ui.Square",
                "Write `(s is Circle || s is ui.Square)` instead.",
            ),
            error(
                "is not Circle or null",
                "Write `!(s is Circle || s == null)` instead.",
            ),
            error(
                "instanceof Circle | List<string>",
                "Give it a name first, like `value`, and write `value is Circle || value is List<string>`.",
            ),
        ],
    );
    assert_eq!(checked.root().children().count(), 4);
}
