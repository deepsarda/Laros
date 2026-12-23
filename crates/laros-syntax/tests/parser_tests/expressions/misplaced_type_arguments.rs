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

/// "Type arguments and type parameters open on the line of the name they belong to, in a header and
/// inside parentheses too" (Language specification → Lexical structure → Statements and line breaks,
/// rule 2).
#[test]
fn type_arguments_on_the_line_below_a_functions_name_are_one_error_inside_brackets() {
    for (name, input) in [
        (
            "type_arguments_below_a_name_in_a_call",
            "x = f(a\n  <number>(b), 1)\ny = 2\n",
        ),
        (
            "type_arguments_below_a_name_in_a_condition",
            "if (a\n    <number>(b)) { c() }\ny = 2\n",
        ),
        (
            "type_arguments_below_a_name_in_a_list",
            "x = [a\n  <number>(b), 1]\ny = 2\n",
        ),
        (
            "type_arguments_below_a_name_in_a_map",
            "x = { \"k\": a\n  <number>(b), \"l\": 1 }\ny = 2\n",
        ),
    ] {
        let expected = [misplaced(input, 0)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::TYPE_ARG_LIST), 1, "{input}");
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}

/// "`List` above `<string> names` is an error, and a line may break anywhere inside the `< >`."
#[test]
fn a_declarations_type_arguments_on_the_line_below_its_type_are_one_error() {
    let input = "List\n<string> names = []\ny = 2\n";
    let expected = [diag(
        Code::S020,
        at(input, "<", 0),
        "<",
        "expected a name, found `<`",
        "Add a name here.",
    )];
    let name = "type_arguments_below_a_declarations_type";
    let checked = assert_parse(name, Entry::Body, input, &expected);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);

    let input = "List<\n  string\n> names = []\nMap<string,\n  number> m = {}\n";
    let name = "line_breaks_inside_type_arguments";
    let checked = assert_parse(name, Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2);
}

/// Between the fields of a record literal a line break ends nothing but a complete field, and
/// between statements a complete statement. No tag has a type's name, so what stands on the line
/// is still a call's type arguments.
#[test]
fn a_calls_type_arguments_on_a_line_of_their_own_are_one_error_and_the_lines_around_stay() {
    let input = "x = Todo {\n  p: a\n  <number>(b)\n  q: 1\n}\ny = 2\n";
    let name = "type_arguments_below_a_field";
    let checked = assert_parse(name, Entry::Body, input, &[misplaced(input, 0)]);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 2);

    let input = "x = a\n<number>(b)\ny = 2\n";
    let name = "type_arguments_below_a_statement";
    let checked = assert_parse(name, Entry::Body, input, &[misplaced(input, 0)]);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}

/// "A `<` directly followed by a name starts a tag", and `string` is a reserved word, which names
/// no tag.
#[test]
fn a_types_word_alone_in_angle_brackets_is_one_error_and_the_line_below_stays() {
    let input = "x = a\n<string>\nb(c)\nx = d\n<number> e\ny = 2\n";
    let cant_start = |nth| {
        diag(
            Code::S077,
            at(input, "<", nth),
            "<",
            "`<` can't start a statement",
            "Remove it, or complete the statement it belongs to.",
        )
    };
    let name = "a_types_word_in_angle_brackets_as_a_statement";
    let checked = assert_parse(name, Entry::Body, input, &[cant_start(0), cant_start(1)]);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 3);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);
}
