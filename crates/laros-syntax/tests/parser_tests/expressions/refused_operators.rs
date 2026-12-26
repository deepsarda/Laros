//! JavaScript's shift, bitwise and increment operators: each one refused token and one error (Language
//! specification → Lexical structure → Operators and punctuation), and the expression still parsed around it.

use laros_diagnostics::words::Place::{Behind, Between};

use crate::{Entry, assert_parse, at, of_word};

#[test]
fn shift_bitwise_and_increment_operators_are_each_one_error() {
    let input = "x = a << b\ny = a >> b\nz = a >>> b\nw = a * b | c\nu = ++x\nv = --y\n";
    let sign = |op: &str, place| of_word(op, place, at(input, op, 0));
    assert_parse(
        "expressions_refused_ops",
        Entry::Body,
        input,
        &[
            sign("<<", Between),
            sign(">>", Between),
            sign(">>>", Between),
            sign("|", Between),
            sign("++", Behind),
            sign("--", Behind),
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
            of_word("===", Between, at(input, "===", 0)).safe("=="),
            of_word("++", Behind, at(input, "++", 0)).safe(" += 1"),
        ],
    );
}
