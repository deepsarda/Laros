//! JavaScript's assignments with an operator that Laros doesn't have, such as `&=` and `??=`: "`=` with the
//! operator: `name = name ?? ""`", and "the same functions, with `=`: `flags = math.bitAnd(flags, 4)`", with
//! the code's own names (Language specification → Lexical structure → Operators and punctuation).

use laros_diagnostics::{Message, NoteId, messages::S149};

use super::operators_of_javascript_with_the_codes_own_names::{IN_A_BODY, Mistake, assert_told};
use crate::Entry;

/// What's said of the operator `op` of an assignment that is `right` in Laros.
fn no_operator(op: &str, right: &str) -> Message {
    let fix = NoteId::WriteTheCode.with([right]);
    S149 { word: op, fix }.into()
}

/// "`=` with the operator", and "the same functions, with `=`".
#[test]
fn an_assignment_operator_is_told_the_whole_assignment_to_its_own_variable() {
    let mut mistakes = Vec::new();
    for (left, right) in [("flags", "4"), ("todo.flags", "2"), ("sizes[0]", "0xff")] {
        for (op, value) in [
            ("&=", format!("math.bitAnd({left}, {right})")),
            ("|=", format!("math.bitOr({left}, {right})")),
            ("^=", format!("math.bitXor({left}, {right})")),
            ("<<=", format!("math.shiftLeft({left}, {right})")),
            (">>=", format!("math.shiftRight({left}, {right})")),
            (">>>=", format!("math.shiftRightUnsigned({left}, {right})")),
            ("**=", format!("math.pow({left}, {right})")),
            ("&&=", format!("{left} && {right}")),
            ("||=", format!("{left} || {right}")),
            ("??=", format!("{left} ?? {right}")),
        ] {
            mistakes.push(Mistake::new(
                format!("{left} {op} {right}"),
                op,
                format!("{left} = {value}"),
                |right| no_operator(op, right),
            ));
        }
    }
    let lambda = (Entry::Body, "listen(() => §)\nclose()\n");
    assert_told(IN_A_BODY.iter().chain([&lambda]), &mistakes);
}

/// "Mixing `??` with `&&` or `||` needs parentheses" (Expressions → Precedence, rule 1), and `&&` binds
/// tighter than `||`, so the right side stays together.
#[test]
fn the_right_side_of_a_logical_assignment_stays_together() {
    let mut mistakes = Vec::new();
    for (written, op, right) in [
        (
            "name ??= first || last",
            "??=",
            "name = name ?? (first || last)",
        ),
        (
            "name ??= first ?? last",
            "??=",
            "name = name ?? (first ?? last)",
        ),
        (
            "open &&= ready || done",
            "&&=",
            "open = open && (ready || done)",
        ),
        (
            "open &&= ready ?? done",
            "&&=",
            "open = open && (ready ?? done)",
        ),
        (
            "open ||= ready ?? done",
            "||=",
            "open = open || (ready ?? done)",
        ),
        (
            "open ||= ready && done",
            "||=",
            "open = open || ready && done",
        ),
        ("open &&= count == 1", "&&=", "open = open && count == 1"),
    ] {
        mistakes.push(Mistake::new(
            written.to_owned(),
            op,
            right.to_owned(),
            |right| no_operator(op, right),
        ));
    }
    assert_told(&IN_A_BODY[..], &mistakes);
}

/// "The same goes for `&=` and `|=`: `flags = math.bitAnd(flags, 4)`, `done = done && ready == 1`, or
/// both." The numbers are above.
#[test]
fn a_bitwise_assignment_of_a_boolean_or_of_a_name_is_told_what_fits() {
    let mut mistakes = Vec::new();
    for (op, logical, function) in [("&=", "&&", "bitAnd"), ("|=", "||", "bitOr")] {
        for right in [
            "ready == 1",
            "count > limit",
            "!open",
            "true",
            "todo is Done",
        ] {
            mistakes.push(Mistake::new(
                format!("done {op} {right}"),
                op,
                format!("done = done {logical} {right}"),
                |right| no_operator(op, right),
            ));
        }
        for (left, right) in [
            ("flags", "mask"),
            ("todo.flags", "MASK"),
            ("sizes[0]", "limit()"),
        ] {
            let number = format!("{left} = math.{function}({left}, {right})");
            let boolean = format!("{left} = {left} {logical} {right}");
            let fix = NoteId::WriteTheCallOrTheTest.with([&number, &boolean]);
            mistakes.push(Mistake::of_forms(
                format!("{left} {op} {right}"),
                op,
                vec![number, boolean],
                S149 { word: op, fix },
            ));
        }
    }
    let lambda = (Entry::Body, "listen(() => §)\nclose()\n");
    assert_told(IN_A_BODY.iter().chain([&lambda]), &mistakes);
}
