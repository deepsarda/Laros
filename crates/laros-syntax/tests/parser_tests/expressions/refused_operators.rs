//! JavaScript's shift, bitwise and increment operators: each one refused token, one error with
//! the fix of Language specification → Lexical structure → Operators and punctuation, and the expression still parsed around it.

use laros_diagnostics::{
    NoteId,
    messages::{S014, S055, S057, S058},
};

use crate::{Entry, assert_parse, at, diag};

#[test]
fn shift_bitwise_and_increment_operators_are_each_one_error() {
    let input = "x = a << b\ny = a >> b\nz = a >>> b\nw = a * b | c\nu = ++x\nv = --y\n";
    let shift = |op: &str, function: &str| {
        diag(
            S057 {
                sign: op,
                what: NoteId::Shift,
                instead: format!("math.{function}(a, b)"),
            },
            at(input, op, 0),
            op,
        )
    };
    assert_parse(
        "expressions_refused_ops",
        Entry::Body,
        input,
        &[
            shift("<<", "shiftLeft"),
            shift(">>", "shiftRight"),
            shift(">>>", "shiftRightUnsigned"),
            diag(
                S058 {
                    sign: "|",
                    what: NoteId::Or,
                    fix: NoteId::WriteTheCallOrTheTest.with(["math.bitOr(a * b, c)", "a * b || c"]),
                },
                at(input, "|", 0),
                "|",
            ),
            diag(
                S055 {
                    sign: "++",
                    what: NoteId::Increment,
                    fix: NoteId::AssignOnTheLineAbove.with(["x += 1", "x"]),
                },
                at(input, "++", 0),
                "++",
            ),
            diag(
                S055 {
                    sign: "--",
                    what: NoteId::Decrement,
                    fix: NoteId::AssignOnTheLineAbove.with(["y -= 1", "y"]),
                },
                at(input, "--", 0),
                "--",
            ),
        ],
    );
}

#[test]
fn triple_equals_is_one_error_whose_safe_fix_writes_double_equals() {
    // Compiler → 10. The front end → The lexers → Errors the lexer finds: `if (a === b) { x++ }` gives exactly two errors.
    let input = "if (a === b) {\n  x++\n}\n";
    assert_parse(
        "triple_equals_and_increment",
        Entry::Body,
        input,
        &[
            diag(
                S014 {
                    sign: "===",
                    ours: "==",
                    fix: "a == b",
                },
                at(input, "===", 0),
                "===",
            )
            .safe("=="),
            diag(
                S055 {
                    sign: "++",
                    what: NoteId::Increment,
                    fix: NoteId::WriteTheCode.with(["x += 1"]),
                },
                at(input, "++", 0),
                "++",
            ),
        ],
    );
}
