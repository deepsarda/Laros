//! Type arguments stand between a name and its `(`, after a dot too (Language specification →
//! Expressions → Grammar: `Primary` and `Selector` take `[ TypeArgs Call ]`, and no other
//! postfix does). After any other value they're one error, and the call goes on after them.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `nth` `<number>` of `input`.
fn misplaced(input: &str, nth: usize) -> Diag {
    diag(
        Code::S140,
        at(input, "<number>", nth),
        "<number>",
        "`<number>` can't stand here: type arguments go right after a function's name",
        "Call the function by its name, like `name<number>(…)`, or remove `<number>`.",
    )
}

#[test]
fn type_arguments_after_a_value_that_isnt_a_name_are_one_error() {
    let input = concat!(
        "log.info((f)<number>(1))\n",
        "(f)<number>(1)\n",
        "l[0]<number>(1)\n",
        "f(1)<number>(2)\n",
        "f?<number>(2)\n",
        "a = f(1)<number>(2) + 1\n",
    );
    let checked = assert_parse(
        "type_arguments_after_a_value",
        Entry::Body,
        input,
        &(0..6).map(|nth| misplaced(input, nth)).collect::<Vec<_>>(),
    );
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 9);
}

#[test]
fn type_arguments_after_a_name_or_a_member_are_a_calls() {
    let checked = assert_parse(
        "type_arguments_after_a_name",
        Entry::Body,
        concat!(
            "f<number>(1)\n",
            "a.b<number>(1)\n",
            "a?.b<number>(1)\n",
            "a[0].b<number>(1)\n",
            "f(1).b<List<number>, string>(1)\n",
            "a = Some<number>(1)?.b\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::TYPE_ARG_LIST), 7);
}

/// A `<` after such a value that no `>(` answers compares, as anywhere in a value.
#[test]
fn a_comparison_after_a_value_is_no_type_argument() {
    let checked = assert_parse(
        "comparisons_after_a_value",
        Entry::Body,
        concat!(
            "boolean a = (b) < c\n",
            "boolean a = (b) < Max\n",
            "boolean a = l[0] < Max && Min > (d)\n",
            "g((a) < b, c > (d))\n",
            "boolean a = f(b) < Low && High > (d)\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::TYPE_ARG_LIST), 0);
}
