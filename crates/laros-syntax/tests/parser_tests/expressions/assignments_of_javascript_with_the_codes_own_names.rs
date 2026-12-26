//! JavaScript's assignments with an operator that Laros doesn't have, such as `&=` and `??=`: "each of them is
//! one compile error" (Language specification → Lexical structure → Operators and punctuation), and what
//! stands around it is read as if Laros's assignment stood there.

use laros_diagnostics::words::Place::Between;

use super::operators_of_javascript_with_the_codes_own_names::{IN_A_BODY, Mistake, assert_told};
use crate::Entry;

/// "`=` with the operator", and "the same functions, with `=`".
#[test]
fn an_assignment_with_another_operator_is_one_error_in_every_place() {
    let mut mistakes = Vec::new();
    for (left, right) in [
        ("flags", "4"),
        ("todo.flags", "MASK"),
        ("sizes[0]", "0xff"),
        ("done", "count == 1"),
        ("name", "first ?? last"),
    ] {
        for (op, value) in [
            ("&=", format!("math.bitAnd({left}, {right})")),
            ("|=", format!("math.bitOr({left}, {right})")),
            ("^=", format!("math.bitXor({left}, {right})")),
            ("<<=", format!("math.shiftLeft({left}, {right})")),
            (">>=", format!("math.shiftRight({left}, {right})")),
            (">>>=", format!("math.shiftRightUnsigned({left}, {right})")),
            ("**=", format!("math.pow({left}, {right})")),
            ("&&=", format!("{left} && ({right})")),
            ("||=", format!("{left} || ({right})")),
            ("??=", format!("{left} ?? ({right})")),
        ] {
            let written = format!("{left} {op} {right}");
            let right = format!("{left} = {value}");
            mistakes.push(Mistake::of_sign(written, op, Between, right));
        }
    }
    let lambda = (Entry::Body, "listen(() => §)\nclose()\n");
    assert_told(IN_A_BODY.iter().chain([&lambda]), &mistakes);
}
