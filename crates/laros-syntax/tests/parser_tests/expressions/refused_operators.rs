//! JavaScript's shift, bitwise and increment operators: each one refused token, one error with
//! the fix of Language specification → Lexical structure → Operators and punctuation, and the expression still parsed around it.

use laros_diagnostics::Code;

use crate::{Entry, assert_parse, at, diag};

#[test]
fn shift_bitwise_and_increment_operators_are_each_one_error() {
    let input = "x = a << b\ny = a >> b\nz = a >>> b\nw = a * b | c\nu = ++x\nv = --y\n";
    let shift = |op: &str, function: &str| {
        diag(
            Code::S057,
            at(input, op, 0),
            op,
            &format!("`{op}` is JavaScript's shift operator, which Laros doesn't have"),
            &format!("Write math.{function}(a, b)."),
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
                Code::S058,
                at(input, "|", 0),
                "|",
                "`|` is JavaScript's bitwise OR operator, which Laros doesn't have",
                "Write math.bitOr(a * b, c) for whole numbers, or a * b || c for booleans.",
            ),
            diag(
                Code::S055,
                at(input, "++", 0),
                "++",
                "`++` is JavaScript's, and Laros has no increment",
                "Write x += 1 on a line of its own, above this one, and use `x` here.",
            ),
            diag(
                Code::S055,
                at(input, "--", 0),
                "--",
                "`--` is JavaScript's, and Laros has no decrement",
                "Write y -= 1 on a line of its own, above this one, and use `y` here.",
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
                Code::S014,
                at(input, "===", 0),
                "===",
                "`===` is JavaScript's. Laros's `==` always compares values",
                "Write a == b.",
            )
            .safe("=="),
            diag(
                Code::S055,
                at(input, "++", 0),
                "++",
                "`++` is JavaScript's, and Laros has no increment",
                "Write x += 1.",
            ),
        ],
    );
}
