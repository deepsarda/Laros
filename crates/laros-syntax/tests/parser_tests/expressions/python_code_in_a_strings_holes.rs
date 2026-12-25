//! The code in the holes of Python's `f'hi {name}'`. `laros fix` writes the string as Laros's only
//! where that's certain to keep its value (Language specification → Lexical structure → Literals →
//! Strings, rule 1): for names, members, calls, numbers, `+ - * /`, and an item by a name or a
//! whole number. Any other code is the writer's to write again, since it's no code in Laros, like
//! `{a if b else c}`, or other code there: `//` starts a comment, and `items[-1]` is no last item.

use laros_diagnostics::{
    NoteId,
    messages::{S006, S045},
};

use crate::{Entry, at, check, diag};

/// Code that Python and Laros read alike.
const SAME: [&str; 29] = [
    "name",
    "a_b2",
    "user.name",
    "user.name.size",
    // A member may have a reserved word's name.
    "user.match",
    "12",
    "1.5",
    "1_000",
    "0xFF",
    "1.5e-3",
    "a + b",
    "a-1",
    "a * b",
    "a/b",
    "-a",
    "a * -b",
    "a - -b",
    "-(a + b)",
    "(a + b) * 2",
    "((a))",
    "total()",
    "total(a)",
    "total(a, b + 1)",
    "total(rate(a), b)",
    "user.total(a).name",
    "items[0]",
    "items[i]",
    "items[0][i].name",
    " name ",
];

/// Code of Python's that Laros doesn't read, or reads as something else.
const OTHER: [&str; 62] = [
    "a // b",
    "a ** b",
    "a % b",
    "a & b",
    "a | b",
    "a ^ b",
    "a << 1",
    "a >> 1",
    "a @ b",
    "~a",
    "+a",
    "--a",
    "a--b",
    "a++b",
    "a == b",
    "a != b",
    "a < b",
    "a < b < c",
    "a >= b",
    "a and b",
    "a or b",
    "not a",
    "not(a)",
    "a in b",
    "a not in b",
    "a is b",
    "a if b else c",
    "lambda: a",
    "lambda x: x",
    "await a",
    "await(a)",
    "None",
    "True",
    "False",
    "\"x\"",
    "'x'",
    "[]",
    "[a, b]",
    "[x for x in a]",
    // `{{` is a brace of the text, so a set or a dict in a hole starts after a space.
    " {a, b}",
    " {a: b}",
    "()",
    "(a,)",
    "(a, b)",
    "items[-1]",
    "items[1:2]",
    "items[:n]",
    "items[a, b]",
    "items[\"a\"]",
    "total(*a)",
    "total(**a)",
    "total(n=1)",
    "items[1.5]",
    // More digits than a number of Laros's holds.
    "12345678901234567",
    "1j",
    "1.",
    ".5",
    // Reserved words of Laros's, which are names in Python.
    "match",
    "match.group(1)",
    "number",
    "string.name",
    "_",
];

/// Where code stands in other code, with `¤` for it.
const AROUND: [&str; 7] = [
    "¤",
    "(¤)",
    "total(¤)",
    "total(1, ¤).name",
    "¤ + n",
    "n * ¤",
    "rate(total(¤) / 2)",
];

/// `x = f'n: {code}!'` with a line below it, and its string.
fn in_a_string(code: &str) -> (String, String) {
    let string = format!("f'n: {{{code}}}!'");
    (format!("x = {string}\ny = 1"), string)
}

/// Asserts that `code` is no Laros where it stands in a string of Python's, so that has no edit.
#[track_caller]
fn assert_no_edit(code: &str) {
    println!("{code}");
    let (input, found) = in_a_string(code);
    let message = S045 {
        found: &found,
        words: NoteId::SingleQuotes,
    };
    let expected = diag(message, at(&input, &found, 0), &found);
    assert_eq!(check(Entry::Body, &input).diags, [expected]);
}

#[test]
fn code_that_python_and_laros_read_alike_is_rewritten_and_parses_with_no_error() {
    for code in SAME {
        for around in AROUND {
            let code = around.replace('¤', code);
            println!("{code}");
            let (input, found) = in_a_string(&code);
            let laros = format!("\"n: @{{{code}}}!\"");
            let message = S006 {
                found: &found,
                words: NoteId::SingleQuotes,
                right: &laros,
            };
            let expected = diag(message, at(&input, &found, 0), &found).safe(&laros);
            assert_eq!(check(Entry::Body, &input).diags, [expected]);

            let fixed = format!("x = {laros}\ny = 1");
            assert_eq!(check(Entry::Body, &fixed).diags, []);
        }
    }
}

#[test]
fn code_that_laros_reads_otherwise_or_not_at_all_gets_no_edit() {
    for code in OTHER {
        for around in AROUND {
            assert_no_edit(&around.replace('¤', code));
        }
    }
    // These are only code by themselves.
    for code in [
        "a, b",
        "*a",
        "yield a",
        "total(a",
        "items[i)",
        "a.(b)",
        "a <!-- b -->",
        "a:>10",
        "a!r",
        "a=",
        "",
        " ",
    ] {
        assert_no_edit(code);
    }
}
