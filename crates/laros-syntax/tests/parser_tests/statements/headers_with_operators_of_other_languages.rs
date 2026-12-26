//! `if a === b { … }`: the parentheses that lack are the one error, over the whole condition (Language
//! specification → Statements → Statements of other languages). An operator that Laros has another for, or
//! none, has its own error (Lexical structure → Operators and punctuation, both tables), which shows once the
//! parentheses are there. Between tags the advice writes the condition with Laros's operators.

use laros_diagnostics::words::Place::Between;
use laros_diagnostics::{
    NoteId,
    messages::{S020, S065, S149},
};

use super::{partly_in_parentheses, without_parentheses};
use crate::around::{around, assert_none, differs};
use crate::markup::not_complete;
use crate::table_rows::strings_in;
use crate::{Diag, Entry, assert_parse, at, check, diag, of_word};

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

/// Asserts that each condition is one error over all of it.
#[track_caller]
fn assert_one_error(headers: &[(&str, Entry, &str)], conditions: &[String]) {
    let mut wrong = Vec::new();
    for &(word, entry, text) in headers {
        for written in conditions {
            wrong.extend(differs((entry, text), written, "(c)", |start| {
                without_parentheses(start, word, written)
            }));
        }
    }
    assert_none(&wrong, headers.len() * conditions.len());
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
fn a_header_with_an_operator_of_another_language_is_one_error_about_its_parentheses() {
    let mut conditions = Vec::new();
    // A `:` ends a header that has no parentheses, as in Python, and so does the one of `?:`.
    for (theirs, laros) in OPERATORS.iter().filter(|(_, laros)| *laros != "??") {
        for operator in *theirs {
            for form in ["a ¤ ¶", "a.b[0] ¤ ¶ && z", "z || f(1) ¤ ¶", "f(a ¤ ¶, z)"] {
                conditions.push(form.replace('¶', right_of(laros)).replace('¤', operator));
            }
        }
    }
    assert_one_error(&HEADERS, &conditions);
}

/// "A second pair goes around the whole test."
#[test]
fn a_part_in_parentheses_with_an_operator_of_another_language_is_one_error() {
    let mut parts = Vec::new();
    for (theirs, laros) in OPERATORS {
        let part = |operator| format!("(a {operator} {})", right_of(laros));
        parts.extend(theirs.iter().map(part));
    }
    // A `{` in the header is no body in a part in parentheses.
    let with_braces = [
        "(not f({ \"a\": 1 }) == b)",
        "(f({ \"a\": not b == c }))",
        "(not Todo { a: 1 }.b)",
        "(f(() => { x = not a == b; g() }))",
        "(f((Todo t) => not t.a == b))",
        "(not a == b ?? c)",
    ];
    parts.extend(with_braces.map(str::to_owned));
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for part in &parts {
            let written = format!("{part} && z");
            wrong.extend(differs((entry, text), &written, "(c)", |start| {
                partly_in_parentheses(start, word, &written)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * parts.len());
}

/// Python's `not`, also inside a value. Some are values named like an operator.
#[test]
fn a_header_with_a_not_or_a_name_like_an_operator_is_one_error() {
    let conditions = [
        "not a",
        "not a?.b",
        "not f(a, b)",
        "not f(a)?",
        "not (a or b)",
        "not a === b",
        "not a < b",
        "not a + 1 > b",
        "not a instanceof Todo",
        "not a[0] == b",
        "not a == b and c",
        "not a and not b",
        "not not a",
        "f(not a == b, c)",
        "f(c, not a)",
        "[c, not a == b][0]",
        "a.b((Todo t) => not t.c)",
        "a == not b",
        "and",
        "or && a",
        "not",
        "not == a",
        "a == not",
        "a.and",
        "a.in(or)",
        "instanceof(a)",
        "as[0]",
    ];
    assert_one_error(&HEADERS, &conditions.map(str::to_owned));
}

/// Python's `is not` (Expressions → is, rule 1). A `match` takes no condition.
#[test]
fn a_header_with_is_not_is_one_error() {
    let conditions = [
        "a is not null",
        "a is not None",
        "a.b[0] is not undefined",
        "a is not Todo",
        "a is not Todo and b",
        "b or a is not Todo",
        "a is not null || a is not Todo",
    ];
    assert_one_error(&HEADERS[..5], &conditions.map(str::to_owned));
}

/// Laros has a function in `math` for some of these, and for `as` a test that depends on the types. What's
/// wrong in the condition is found too, and shows once the parentheses are there.
#[test]
fn a_header_with_an_operator_that_laros_has_none_for_has_its_error_beside_the_one_shown() {
    let sign = |op: &str| vec![of_word(op, Between, 2..2 + op.len())];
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
        ("a & 4", sign("&")),
        ("a | 4", sign("|")),
        ("a ^ 4", sign("^")),
        ("a << 2", sign("<<")),
        ("a ** 2", sign("**")),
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
            let shown = without_parentheses(start, word, written);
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

/// In markup it's the error of the `@if`. The operator is a mistake of its own, so parentheses alone wouldn't
/// mend the line, and there's no quick fix.
#[test]
fn an_if_in_markup_with_operators_of_other_languages_and_no_parentheses_is_one_error() {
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
                diag(not_complete("@if"), start..start + "@if".len(), "@if")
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
    let error =
        |word: &str, header: &str| without_parentheses(at(input, header, 0).start, word, header);
    let checked = assert_parse(
        "headers_with_operators_of_other_languages",
        Entry::Body,
        input,
        &[
            error("if", "a !== b"),
            error("if", "not a.b instanceof Todo"),
            error("while", "a <> b or c"),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
