//! An `else if` of code without its `if`: `else (b) { … }`. `IfStmt = "if" "(" Expression ")" Block
//! [ "else" ( IfStmt | Block ) ]` (Language specification → Statements), so behind an `else` stands an
//! `if` or a block. Parentheses with a block behind them are a condition, and the block is its own.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error of `else (…) {`, at the `(` that starts at `start`. `condition` is what the advice
/// writes between the parentheses, and `more` what it says behind that.
fn no_if(start: usize, condition: &str, more: &str) -> Diag {
    diag(
        Code::S020,
        start..start + 1,
        "(",
        "expected `if`, found `(`",
        &format!("Write `else if ({condition}) {{ … }}`.{more}"),
    )
}

/// Statements with `§` for the parentheses behind an `else`, or for an `if` and its own.
const STATEMENTS: [(Entry, &str); 14] = [
    (Entry::Body, "if (a) { g() } else § { h() }\nz = 1\n"),
    (
        Entry::Body,
        "if (a) {\n  g()\n} else § {\n  h()\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "if (a)\n{\n  g()\n}\nelse §\n{\n  h()\n}\nz = 1\n",
    ),
    (Entry::Body, "if (a) { g() } else\n§ { h() }\nz = 1\n"),
    (
        Entry::Body,
        "if (a) { g() } else <!-- c --> § <!-- d --> { h() }\nz = 1\n",
    ),
    (Entry::Body, "if (a) { } else §{ }"),
    (
        Entry::Body,
        "if (a) { g() } else § { h() } else { i() }\nz = 1\n",
    ),
    (
        Entry::Body,
        "if (a) { g() } else § { h() } else if (c) { i() } else { j() }\nz = 1\n",
    ),
    (
        Entry::Body,
        "if (a) { g() } else if (c) { h() } else § { i() }\nz = 1\n",
    ),
    (
        Entry::Body,
        "for (T t of ts) {\n  if (a) { g() } else § { h() }\n  i()\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "f(() => {\n  if (a) { g() } else § { h() }\n  i()\n}, 1)\nz = 1\n",
    ),
    (
        Entry::File,
        "function number f() {\n  if (a) { return 1 } else § { return 2 }\n  return 3\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component C() {\n  if (a) { <p>x</p> } else § { <p>y</p> }\n  <b>c</b>\n}\nrecord R { string s }\n",
    ),
    (
        Entry::Content,
        "<p on:click=@{() => { if (a) { g() } else § { h() } }}>x</p>\n<b>c</b>\n",
    ),
];

#[test]
fn an_else_with_a_condition_and_a_block_is_one_error_and_the_block_is_an_else_ifs() {
    let conditions = [
        "b",
        "!b",
        "b.c == 1",
        "f(b)[0] > 1 && !c",
        "(b || c) && d",
        "b is Admin",
        "l.has(\"b\")",
        "if (b) c else (d)",
    ];
    let mut wrong = Vec::new();
    for statement in STATEMENTS {
        for condition in conditions {
            let written = format!("({condition})");
            wrong.extend(differs(
                statement,
                &written,
                &format!("if {written}"),
                |start| no_if(start, condition, ""),
            ));
        }
    }
    assert_none(&wrong, STATEMENTS.len() * conditions.len());
}

/// "Some languages write an operator as a word, or with other characters", and the condition in the
/// advice has Laros's own, so it's all told in the one error.
#[test]
fn a_condition_with_another_languages_operator_is_written_in_laros_and_adds_no_error() {
    let conditions = [
        ("b and c", "b && c", ""),
        ("b or c", "b || c", ""),
        ("not b", "!b", ""),
        ("not b and c or d", "!b && c || d", ""),
        ("(b or c) and d", "(b || c) && d", ""),
        ("b === 1", "b == 1", ""),
        ("b !== 1 && c", "b != 1 && c", ""),
        ("b <> c", "b != c", ""),
        ("b instanceof C", "b is C", ""),
        ("b is null", "b == null", ""),
        ("b is not null", "b != null", ""),
        ("b is not C", "!(b is C)", ""),
        ("b is C | D", "b is C || b is D", ""),
        ("b in l", "l.has(b)", " In a text, write l.includes(b)."),
        (
            "b not in l",
            "!l.has(b)",
            " In a text, write !l.includes(b).",
        ),
        ("b in [1, 2]", "[1, 2].has(b)", ""),
    ];
    let mut wrong = Vec::new();
    for statement in STATEMENTS {
        for (condition, in_laros, more) in conditions {
            let written = format!("({condition})");
            let right = format!("if ({in_laros})");
            wrong.extend(differs(statement, &written, &right, |start| {
                no_if(start, in_laros, more)
            }));
        }
    }
    assert_none(&wrong, STATEMENTS.len() * conditions.len());
}

/// An `if` that's a value takes the block of its `else if` the same way.
#[test]
fn an_else_with_a_condition_and_a_block_in_a_value_is_one_error_too() {
    let values = [
        (
            Entry::Body,
            "x = if (a) { 1 } else § { 2 } else { 3 }\nz = 1\n",
        ),
        (Entry::Body, "x = if (a) 1 else § { 2 } else 3\nz = 1\n"),
        (
            Entry::Body,
            "x = if (a) {\n  1\n} else § {\n  2\n} else {\n  3\n}\nz = 1\n",
        ),
        (
            Entry::Body,
            "f(if (a) { 1 } else § { 2 } else { 3 }, 4)\nz = 1\n",
        ),
        (Entry::Body, "return if (a) { 1 } else § { 2 } else { 3 }\n"),
        (
            Entry::Body,
            "string s = \"${if (a) { 1 } else § { 2 } else { 3 }}\"\nz = 1\n",
        ),
        (
            Entry::Content,
            "<p title=@{if (a) { \"x\" } else § { \"y\" } else { \"z\" }}>c</p>\n<b>c</b>\n",
        ),
    ];
    let conditions = [("b", "b"), ("b and c", "b && c"), ("b === 1", "b == 1")];
    let mut wrong = Vec::new();
    for value in values {
        for (condition, in_laros) in conditions {
            let written = format!("({condition})");
            let right = format!("if ({in_laros})");
            wrong.extend(differs(value, &written, &right, |start| {
                no_if(start, in_laros, "")
            }));
        }
    }
    assert_none(&wrong, values.len() * conditions.len());
}

#[test]
fn each_else_of_a_chain_without_its_if_is_an_error_of_its_own() {
    let input = concat!(
        "if (a) {\n",
        "  g()\n",
        "} else (b and c) {\n",
        "  h()\n",
        "} else (d) {\n",
        "  i()\n",
        "} else {\n",
        "  j()\n",
        "}\n",
        "z = 1\n",
    );
    let first = at(input, "(b", 0).start;
    let second = at(input, "(d", 0).start;
    let checked = assert_parse(
        "elses_without_their_if",
        Entry::Body,
        input,
        &[no_if(first, "b && c", ""), no_if(second, "d", "")],
    );
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 3);
}

/// The `@` is a mistake of its own in code, as before any `else`, and comes first.
#[test]
fn an_at_before_such_an_else_is_a_second_mistake() {
    let input = "if (a) { g() } @else (b) { h() }\nz = 1\n";
    let sign = at(input, "@", 0);
    let found = [
        diag(
            Code::S034,
            sign,
            "@",
            "@ only switches to code inside markup, and here you're in code already",
            "Write `else` without the `@`.",
        )
        .safe(""),
        no_if(at(input, "(b", 0).start, "b", ""),
    ];
    let checked = check(Entry::Body, input);
    assert_eq!(checked.found, found);
    assert_eq!(checked.diags, found[..1]);
}

/// "`else`" is missing behind the last branch too, which is a mistake of its own: the block that's an
/// `else if`'s leaves the value with none. It stands where the `if` goes, so the missing `if` is shown
/// first.
#[test]
fn a_value_with_such_an_else_and_no_other_lacks_its_else_too() {
    for input in [
        "x = if (a) { 1 } else (b) { 2 }\nz = 1\n",
        "x = if (a) 1 else (b) { 2 }\nz = 1\n",
    ] {
        let start = at(input, "(b", 0).start;
        let found = [
            no_if(start, "b", ""),
            diag(
                Code::S094,
                start..start + 1,
                "(",
                "this `if` is a value, so it needs an `else`",
                "Add the `else`, like: else \"\".",
            ),
        ];
        let checked = check(Entry::Body, input);
        assert_eq!(checked.found, found, "{input:?}");
        assert_eq!(checked.diags, found[..1], "{input:?}");
    }
}
