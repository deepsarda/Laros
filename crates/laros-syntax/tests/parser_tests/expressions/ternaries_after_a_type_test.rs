//! `x is Admin ? "a" : "b"`, a ternary whose condition ends in a type. A type may have a `?` of its
//! own, and here the `:` after the first value says that this one is JavaScript's: "`if (c) a else
//! b` for a value", and "as a statement, `if (c) { a } else { b }`" (Language specification → Lexical
//! structure → Operators and punctuation). It's the one error of any other ternary, at the `?`.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Conditions with a type at their end, or before an operator.
const TESTS: [&str; 12] = [
    "x is Admin",
    "x is lib.Admin",
    "x is string",
    "x is Self",
    "x is List<Todo>",
    "x is Map<string, List<Todo>>",
    "a.b is Admin",
    "f(1) is Admin",
    "c && x is Admin",
    "x is Admin && c",
    "(x is Admin)",
    "!(x is Admin)",
];

/// The two values. Each of these could go on after a type, or after a `?`.
const VALUES: [(&str, &str); 11] = [
    ("\"a\"", "\"b\""),
    ("1", "2"),
    ("-1", "1"),
    ("(a)", "(b)"),
    ("[1]", "[2]"),
    ("{ \"a\": 1 }", "{ \"b\": 2 }"),
    ("Free", "Pro"),
    ("a.b", "c.d"),
    ("f(k: 1)", "null"),
    ("x.name", "\"a: ${b}\""),
    ("a == b", "!c"),
];

/// What stands before the first value, and between the two.
const ON_ONE_LINE: [(&str, &str); 3] = [(" ? ", " : "), ("? ", " : "), ("? ", ": ")];
const OVER_LINES: [(&str, &str); 3] = [
    ("\n    ? ", "\n    : "),
    (" ?\n    ", " :\n    "),
    (" ? ", "\n    : "),
];

/// Places for a value that may go on below.
const PLACES: [(Entry, &str); 12] = [
    (Entry::Body, "z = §\ny = 2\n"),
    (Entry::Body, "string z = §\ny = 2\n"),
    (Entry::Body, "z = (§)\ny = 2\n"),
    (Entry::Body, "g(1, §, 2)\ny = 2\n"),
    (Entry::Body, "g(k: §)\ny = 2\n"),
    (Entry::Body, "z = [§, c]\ny = 2\n"),
    (Entry::Body, "g(() => §)\ny = 2\n"),
    (Entry::Body, "if (a) {\n  z = §\n}\ny = 2\n"),
    (
        Entry::File,
        "function string f(Account x) {\n  return §\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "string z = §\nrecord R { string s }\n"),
    (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n"),
    (Entry::Content, "<p class=@{§}>a @{c}</p>\n<i>z</i>\n"),
];

/// A string's `${ }` stands on one line.
const IN_A_STRING: (Entry, &str) = (Entry::Body, "z = \"a ${§} b\"\ny = 2\n");

const STATEMENTS: [(Entry, &str); 5] = [
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "g()\n§;\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (Entry::Body, "g(() => {\n  §\n})\ny = 2\n"),
    (
        Entry::File,
        "function void f(Account x) {\n  §\n  g()\n}\nrecord R { string s }\n",
    ),
];

/// `test` in the parentheses of an `if`: "`if (done) 1 else 2`" for `(done) ? 1 : 2`, without a second pair.
fn in_parentheses(test: &str) -> String {
    if test.starts_with('(') {
        test.to_owned()
    } else {
        format!("({test})")
    }
}

/// A value as a branch of an `if`: "`if (done) 1 else 2`" for `(done) ? 1 : 2`, without the parentheses.
fn branch(value: &str) -> &str {
    let inside = value
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'));
    inside.unwrap_or(value)
}

/// The error at the `?` that starts at `start`, whose advice writes `right`.
fn no_ternary(start: usize, right: &str) -> Diag {
    diag(
        Code::S059,
        start..start + 1,
        "?",
        "`? :` is JavaScript's, and Laros has no such operator",
        &format!("Write {right}."),
    )
}

/// What's wrong with the ternary of `test` and two values in `place`, if anything, where `right` is
/// Laros's form.
fn wrong_with(
    place: (Entry, &str),
    (test, [question, colon], [a, b]): (&str, [&str; 2], [&str; 2]),
    right: &str,
) -> Option<String> {
    let blank = question.find('?').expect("a question mark");
    let written = format!("{test}{question}{a}{colon}{b}");
    differs(place, &written, right, |start| {
        no_ternary(start + test.len() + blank, right)
    })
}

/// Every type and every two values, and every place with a few of them.
#[test]
fn a_ternary_after_a_type_test_is_one_error_at_its_question_mark() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (nth, place) in PLACES.into_iter().chain([IN_A_STRING]).enumerate() {
        let (tests, values) = if nth == 0 {
            (&TESTS[..], &VALUES[..])
        } else {
            (&TESTS[..5], &VALUES[..3])
        };
        for (question, colon) in ON_ONE_LINE.into_iter().chain(OVER_LINES) {
            if place == IN_A_STRING && (question.contains('\n') || colon.contains('\n')) {
                continue;
            }
            for test in tests {
                for (a, b) in values {
                    all += 1;
                    let right = format!(
                        "if {} {} else {}",
                        in_parentheses(test),
                        branch(a),
                        branch(b)
                    );
                    wrong.extend(wrong_with(place, (test, [question, colon], [a, b]), &right));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// What's below a `?` at a line's end is the first value here too: a record's field starts with a
/// name, and none of these is one, and a map's next entry has a `,` before it.
#[test]
fn a_ternary_over_lines_in_a_field_or_an_entry_is_one_error_at_its_question_mark() {
    let places = [
        "z = Todo { a: § }\ny = 2\n",
        "z = Todo { a: §, b: 1 }\ny = 2\n",
        "z = Todo {\n  a: §,\n  b: 1,\n}\ny = 2\n",
        "z = Todo {\n  a: §\n  b: 1\n}\ny = 2\n",
        "z = { \"a\": §, \"b\": 1 }\ny = 2\n",
        "z = {\n  \"a\": §,\n  \"b\": 1,\n}\ny = 2\n",
        "g(a: §, b: 1)\ny = 2\n",
        "g(\n  a: §,\n  b: 1,\n)\ny = 2\n",
    ];
    let tests = ["c", "c == 1", "f(1)", "x is Admin", "x is List<Todo>"];
    let mut wrong = Vec::new();
    for text in places {
        for (question, colon) in OVER_LINES {
            for test in tests {
                for (a, b) in &VALUES[..5] {
                    let right = format!(
                        "if {} {} else {}",
                        in_parentheses(test),
                        branch(a),
                        branch(b)
                    );
                    wrong.extend(wrong_with(
                        (Entry::Body, text),
                        (test, [question, colon], [a, b]),
                        &right,
                    ));
                }
            }
        }
    }
    let all = places.len() * OVER_LINES.len() * tests.len() * 5;
    assert_none(&wrong, all);
}

#[test]
fn a_ternary_after_a_type_test_as_a_statement_is_told_an_if_with_braces() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in STATEMENTS {
        for (question, colon) in ON_ONE_LINE.into_iter().chain(OVER_LINES) {
            for test in TESTS {
                // A statement can't start with a `!`, nor a line with a `(`.
                if test.starts_with(['!', '(']) {
                    continue;
                }
                // A `null` does nothing, so a statement needs no `else` for it.
                for (a, b, rest) in [
                    ("save()", "stop()", " else { stop() }"),
                    ("x.save(k: 1)", "null", ""),
                ] {
                    all += 1;
                    let right = format!("if ({test}) {{ {a} }}{rest}");
                    wrong.extend(wrong_with(place, (test, [question, colon], [a, b]), &right));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// A chain is one mistake, whose advice writes all of it, and beside it so is a test that isn't written as Laros's:
/// "`x is null` … is `x == null`", and "`x is not Admin` is `!(x is Admin)`" (Expressions → is, rule
/// 1).
#[test]
fn the_tree_of_ternaries_after_type_tests() {
    let input = concat!(
        "string a = x is Admin ? \"a\" : \"b\"\n",
        "b = x is Admin ? 1 : x is lib.User ? 2 : 3\n",
        "c = x is List<Todo>\n",
        "  ? 1\n",
        "  : 2\n",
        "d = x is null\n",
        "  ? 1 : 2\n",
        "e = x is not Admin\n",
        "  ? 1 : 2\n",
        "x is Admin ? save() : stop()\n",
        "f = if (x is Admin) 1 else 2\n",
    );
    let question = |nth, right| no_ternary(at(input, "?", nth).start, right);
    let no = |written: &str, fix: &str| {
        diag(
            Code::S149,
            at(input, written, 0),
            written,
            &format!("Laros has no `{written}`"),
            &format!("Write `{fix}`."),
        )
    };
    assert_parse(
        "ternaries_after_type_tests",
        Entry::Body,
        input,
        &[
            question(0, "if (x is Admin) \"a\" else \"b\""),
            question(1, "if (x is Admin) 1 else if (x is lib.User) 2 else 3"),
            question(3, "if (x is List<Todo>) 1 else 2"),
            no("is null", "x == null"),
            question(4, "if (x == null) 1 else 2"),
            no("is not Admin", "!(x is Admin)"),
            question(5, "if (!(x is Admin)) 1 else 2"),
            question(6, "if (x is Admin) { save() } else { stop() }"),
        ],
    );
}
