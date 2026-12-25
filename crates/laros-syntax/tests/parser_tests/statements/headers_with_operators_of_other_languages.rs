//! `if a === b { … }`: the parentheses that lack are the one error, whose advice is the person's own
//! condition in them (Language specification → Statements → Statements of other languages). "What the
//! advice already writes is no error of its own", so it has Laros's operator in place of each that
//! Laros has another for (Lexical structure → Operators and punctuation, both tables). Where Laros has
//! none that stands in the same place, the advice shows the form alone, and the operator has its own
//! error, which shows once the parentheses are there.

use laros_diagnostics::{
    Code, NoteId,
    messages::{S020, S025, S065, S149},
};

use crate::around::{around, assert_none, differs};
use crate::table_rows::strings_in;
use crate::{Diag, Entry, assert_parse, at, check, diag, diag_in_full};

/// The word whose header lacks its parentheses, and texts with `§` for that header.
const HEADERS: [(&str, Entry, &str); 6] = [
    ("if", Entry::Body, "if § { g() }\ny = 2\n"),
    (
        "if",
        Entry::Body,
        "if (z) { g() } else if § {\n  h()\n} else { k() }\ny = 2\n",
    ),
    ("if", Entry::Body, "x = if § { 1 } else { 2 }\ny = 2\n"),
    (
        "if",
        Entry::File,
        "component A() {\n  if § { <p>a</p> }\n  <p>b</p>\n}\nnumber n = 1\n",
    ),
    ("while", Entry::Body, "while § {\n  g()\n}\ny = 2\n"),
    ("match", Entry::Body, "match § { 1 => 2; _ => 3 }\ny = 2\n"),
];

/// The error over `written`, a header that starts with the word `first`, whose advice writes `condition`.
fn no_paren(start: usize, word: &str, written: &str, first: &str, condition: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with([first]),
            fix: NoteId::WriteInstead.with([format!("{word} ({condition}) {{ … }}")]),
        },
        start..start + written.len(),
        written,
    )
}

/// Asserts that each condition, with its first word, is one error whose advice writes the other one.
#[track_caller]
fn assert_written(rows: &[(String, String, &str)]) {
    assert_written_in(&HEADERS, rows);
}

/// [`assert_written`], in some of the headers.
#[track_caller]
fn assert_written_in(headers: &[(&str, Entry, &str)], rows: &[(String, String, &str)]) {
    let mut wrong = Vec::new();
    for &(word, entry, text) in headers {
        for (written, laros, first) in rows {
            let right = format!("({laros})");
            wrong.extend(differs((entry, text), written, &right, |start| {
                no_paren(start, word, written, first, laros)
            }));
        }
    }
    assert_none(&wrong, headers.len() * rows.len());
}

/// Another language's operators between two values, with Laros's.
const OPERATORS: [(&[&str], &str); 6] = [
    (&["==="], "=="),
    (&["!==", "<>"], "!="),
    (&["and"], "&&"),
    (&["or"], "||"),
    (&["instanceof"], "is"),
    (&["?:"], "??"),
];

#[test]
fn every_operator_that_the_parser_writes_in_laros_has_a_case_here() {
    let source = include_str!("../../../src/parser/loop_text/operators.rs");
    let rows: Vec<&str> = OPERATORS
        .iter()
        .flat_map(|(theirs, laros)| theirs.iter().chain([laros]).copied())
        .collect();
    assert_eq!(strings_in(source, "operator_in_laros"), rows);
}

/// What stands on the right of Laros's `operator`.
fn right_of(operator: &str) -> &'static str {
    if operator == "is" { "Todo" } else { "c.d(1)" }
}

#[test]
fn a_header_with_an_operator_of_another_language_is_one_error_that_writes_laros_own() {
    let mut rows = Vec::new();
    // A `:` ends a header that has no parentheses, as in Python, and so does the one of `?:`.
    for (theirs, laros) in OPERATORS.iter().filter(|(_, laros)| *laros != "??") {
        for operator in *theirs {
            for (form, first) in [
                ("a ¤ ¶", "a"),
                ("a.b[0] ¤ ¶ && z", "a"),
                ("z || f(1) ¤ ¶", "z"),
                ("f(a ¤ ¶, z)", "f"),
            ] {
                let form = form.replace('¶', right_of(laros));
                rows.push((form.replace('¤', operator), form.replace('¤', laros), first));
            }
        }
    }
    assert_written(&rows);
}

/// "The parentheses go around the whole condition", so one that has them around a part is told so at
/// what follows the part.
#[test]
fn a_part_in_parentheses_with_an_operator_of_another_language_is_written_with_laros_own() {
    let mut parts = Vec::new();
    for (theirs, laros) in OPERATORS {
        let part = format!("(a ¤ {})", right_of(laros));
        for operator in theirs {
            parts.push((part.replace('¤', operator), part.replace('¤', laros)));
        }
    }
    assert_part_written(&parts);
}

/// A `{` in the header is no body in a part in parentheses.
#[test]
fn a_part_in_parentheses_with_a_not_and_braces_is_written_with_a_bang() {
    let parts = [
        ("(not f({ \"a\": 1 }) == b)", "(!(f({ \"a\": 1 }) == b))"),
        ("(f({ \"a\": not b == c }))", "(f({ \"a\": !(b == c) }))"),
        ("(not Todo { a: 1 }.b)", "(!Todo { a: 1 }.b)"),
        (
            "(f(() => { x = not a == b; g() }))",
            "(f(() => { x = !(a == b); g() }))",
        ),
        (
            "(f((Todo t) => not t.a == b))",
            "(f((Todo t) => !(t.a == b)))",
        ),
        ("(not a == b ?? c)", "(!(a == b) ?? c)"),
    ];
    assert_part_written(&parts.map(|(part, laros)| (part.to_owned(), laros.to_owned())));
}

/// Asserts that each part with a test after it is one error there, whose advice writes the other part.
#[track_caller]
fn assert_part_written(parts: &[(String, String)]) {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for (part, laros) in parts {
            let (written, condition) = (format!("{part} && z"), format!("{laros} && z"));
            let right = format!("({condition})");
            wrong.extend(differs((entry, text), &written, &right, |start| {
                let start = start + part.len() + 1;
                diag(
                    S020 {
                        expected: NoteId::Quoted.with(["{"]),
                        found: NoteId::Quoted.with(["&&"]),
                        fix: NoteId::WriteInstead.with([format!("{word} ({condition}) {{ … }}")]),
                    },
                    start..start + "&&".len(),
                    "&&",
                )
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * parts.len());
}

/// Python's `not` binds looser than what compares, and a `!` binds tighter, so what a `not` tests is in
/// parentheses where that's more than one value.
#[test]
fn a_header_with_a_not_is_one_error_that_writes_what_it_tests_after_a_bang() {
    let rows = [
        ("not a", "!a"),
        ("not a.b", "!a.b"),
        ("not a?.b", "!a?.b"),
        ("not a[0]", "!a[0]"),
        ("not f(a, b)", "!f(a, b)"),
        ("not f(a).b", "!f(a).b"),
        ("not f(a)?", "!f(a)?"),
        ("not (a)", "!(a)"),
        ("not (a or b)", "!(a || b)"),
        ("not a == b", "!(a == b)"),
        ("not a === b", "!(a == b)"),
        ("not a < b", "!(a < b)"),
        ("not a + 1 > b", "!(a + 1 > b)"),
        ("not a is Todo", "!(a is Todo)"),
        ("not a instanceof Todo", "!(a is Todo)"),
        ("not f(a) == b", "!(f(a) == b)"),
        ("not a[0] == b", "!(a[0] == b)"),
        // It tests all up to an operator that joins two tests, or to the bracket around it.
        ("not a == b and c", "!(a == b) && c"),
        ("not a == b or c", "!(a == b) || c"),
        ("not a == b && c", "!(a == b) && c"),
        ("not a == b || c", "!(a == b) || c"),
        ("not (a or b) and c", "!(a || b) && c"),
        ("not a and not b", "!a && !b"),
        ("not not a", "!!a"),
    ];
    let of_nots = rows.map(|(written, laros)| (written.to_owned(), laros.to_owned(), "not"));
    let rows = [
        ("f(not a == b, c)", "f(!(a == b), c)", "f"),
        ("f(c, not a)", "f(c, !a)", "f"),
        ("f(c, not a == b)", "f(c, !(a == b))", "f"),
        ("f(not a == b).c", "f(!(a == b)).c", "f"),
        ("f(not a) == b", "f(!a) == b", "f"),
        ("[c, not a == b][0]", "[c, !(a == b)][0]", "["),
        ("[not a, b][0]", "[!a, b][0]", "["),
        ("a.b((Todo t) => not t.c)", "a.b((Todo t) => !t.c)", "a"),
        ("a == not b", "a == !b", "a"),
    ];
    let in_a_value =
        rows.map(|(written, laros, first)| (written.to_owned(), laros.to_owned(), first));
    assert_written(&of_nots);
    assert_written(&in_a_value);
}

/// A name of yours may be one of the words, and stands in the advice as it is.
#[test]
fn a_header_with_a_value_named_like_an_operator_is_written_as_it_is() {
    let rows = [
        ("and", "and"),
        ("or && a", "or"),
        ("not", "not"),
        ("not == a", "not"),
        ("a == not", "a"),
        ("a.and", "a"),
        ("a.in(or)", "a"),
        ("instanceof(a)", "instanceof"),
        ("as[0]", "as"),
    ];
    let rows = rows.map(|(written, first)| (written.to_owned(), written.to_owned(), first));
    assert_written(&rows);
}

/// "`x is not null`, and with `None`, `undefined` or `nil`, is `x != null`; and `x is not Admin` is `!(x
/// is Admin)`" (Expressions → is, rule 1), so the advice writes the whole condition. A `match` takes no
/// condition.
#[test]
fn a_header_with_is_not_is_one_error_that_writes_the_test_of_laros() {
    let rows = [
        ("a is not null", "a != null", "a"),
        ("a is not None", "a != null", "a"),
        ("a is not undefined", "a != null", "a"),
        ("a is not nil", "a != null", "a"),
        ("a.b[0] is not null", "a.b[0] != null", "a"),
        ("a is not Todo", "!(a is Todo)", "a"),
        ("a is not Todo and b", "!(a is Todo) && b", "a"),
        ("b or a is not Todo", "b || !(a is Todo)", "b"),
        (
            "a is not null || a is not Todo",
            "a != null || !(a is Todo)",
            "a",
        ),
    ];
    let rows = rows.map(|(written, laros, first)| (written.to_owned(), laros.to_owned(), first));
    assert_written_in(&HEADERS[..5], &rows);
}

/// Laros has a function in `math` for some of these, and for `as` a test that depends on the types, so
/// the advice can't write the condition. What's wrong in it is found too, and shows once the
/// parentheses are there.
#[test]
fn a_header_with_an_operator_that_laros_has_none_for_is_shown_the_form_alone() {
    let math = |code: Code, op: &str, message: &str, function: &str| {
        let message = format!("`{op}` is JavaScript's{message}");
        diag_in_full(
            code,
            2..2 + op.len(),
            op,
            &message,
            &format!("Write {function}."),
        )
    };
    let cast = || {
        diag(
            S149 {
                word: "as",
                fix: NoteId::NoCast.with(["as Todo"]),
            },
            2..4,
            "as",
        )
    };
    let missing = |behind: usize, op: &str| {
        diag(
            S065 {
                sign: op,
                what: NoteId::MissingValue,
            },
            behind..behind,
            "",
        )
    };
    let borrowed = |word: &str, laros: &str| {
        let behind = 2 + word.len();
        vec![
            diag(
                S149 {
                    word,
                    fix: NoteId::WriteInstead.with([laros]),
                },
                2..behind,
                word,
            )
            .safe(laros),
            missing(behind, laros),
        ]
    };
    // Each condition with what's found in it, counted from where it starts.
    let rows = [
        (
            "a & 4",
            vec![math(
                Code::S058,
                "&",
                " bitwise AND operator, which Laros doesn't have",
                "math.bitAnd(a, 4)",
            )],
        ),
        (
            "a | 4",
            vec![math(
                Code::S058,
                "|",
                " bitwise OR operator, which Laros doesn't have",
                "math.bitOr(a, 4)",
            )],
        ),
        (
            "a ^ 4",
            vec![math(
                Code::S057,
                "^",
                " bitwise XOR operator, which Laros doesn't have",
                "math.bitXor(a, 4)",
            )],
        ),
        (
            "a << 2",
            vec![math(
                Code::S057,
                "<<",
                " shift operator, which Laros doesn't have",
                "math.shiftLeft(a, 2)",
            )],
        ),
        (
            "a ** 2",
            vec![math(
                Code::S056,
                "**",
                ", and Laros has no exponent operator",
                "math.pow(a, 2)",
            )],
        ),
        ("a as Todo", vec![cast()]),
        ("a as Todo == b", vec![cast()]),
        ("a and", borrowed("and", "&&")),
        ("a or", borrowed("or", "||")),
        (
            "a in",
            vec![
                diag(
                    S149 {
                        word: "in",
                        fix: NoteId::TestWhatHasIt.with(["…", "a"]),
                    },
                    2..4,
                    "in",
                ),
                missing(4, "in"),
            ],
        ),
        (
            "f<>(1)",
            vec![diag(
                S020 {
                    expected: NoteId::AType,
                    found: NoteId::Quoted.with([">"]),
                    fix: NoteId::AddHere.with([NoteId::AType]),
                },
                2..2,
                "",
            )],
        ),
    ];
    let mut wrong = Vec::new();
    for (word, entry, text) in &HEADERS[..5] {
        for (written, inside) in &rows {
            let start = text.find('§').expect("a header");
            let input = text.replace('§', written);
            let shown = no_paren(start, word, written, &written[..1], "…");
            let inside = inside.iter().cloned().map(|error| Diag {
                at: start + error.at.start..start + error.at.end,
                ..error
            });
            let found: Vec<Diag> = [shown.clone()].into_iter().chain(inside).collect();
            let read = check(*entry, &input);
            let meant = check(*entry, &text.replace('§', "(c)"));
            let same = around(&read.root(), &(start..start + written.len()))
                == around(&meant.root(), &(start..start + "(c)".len()));
            if read.diags != [shown] || read.found != found || !same {
                wrong.push(format!("{input:?}, same: {same}\n  {:?}", read.found));
            }
        }
    }
    assert_none(&wrong, 5 * rows.len());
}

/// In markup the keyword has its `@`.
#[test]
fn an_if_in_markup_with_operators_of_other_languages_is_one_error_that_writes_laros_own() {
    let texts = [
        "<p>§ { <b>x</b> }</p>\n<i>z</i>\n",
        "<div>\n  § {\n    <b>x</b>\n  } else {\n    <b>y</b>\n  }\n</div>\n<i>z</i>\n",
    ];
    let rows = [
        ("a === b", "a == b"),
        ("a !== b && c", "a != b && c"),
        ("a <> b", "a != b"),
        ("a instanceof Todo", "a is Todo"),
        ("not a == b and c", "!(a == b) && c"),
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for (written, laros) in rows {
            let (slip, right) = (format!("@if {written}"), format!("@if ({laros})"));
            wrong.extend(differs((Entry::Content, text), &slip, &right, |start| {
                diag(
                    S025 {
                        found: format!("{slip} {{"),
                        word: "an @if",
                        missing: NoteId::ParensAroundCondition,
                        fix: NoteId::WriteIt.with([format!("{right} {{")]),
                        text: "@if",
                        escaped: "\\@if",
                    },
                    start..start + "@if".len(),
                    "@if",
                )
            }));
        }
    }
    assert_none(&wrong, texts.len() * rows.len());
}

#[test]
fn the_trees_of_headers_with_operators_of_other_languages() {
    let input = concat!(
        "if a !== b {\n",
        "  g()\n",
        "} else if not a.b instanceof Todo {\n",
        "  h()\n",
        "}\n",
        "while a <> b or c {\n",
        "  g()\n",
        "}\n",
        "y = 2\n",
    );
    let error = |word: &str, header: &str, first: &str, laros: &str| {
        no_paren(at(input, header, 0).start, word, header, first, laros)
    };
    let checked = assert_parse(
        "headers_with_operators_of_other_languages",
        Entry::Body,
        input,
        &[
            error("if", "a !== b", "a", "a != b"),
            error("if", "not a.b instanceof Todo", "not", "!(a.b is Todo)"),
            error("while", "a <> b or c", "a", "a != b || c"),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
