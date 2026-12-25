//! An uppercase name followed by `<` at a statement's start always opens type arguments
//! (Language specification → Markup → Modes → Where a tag can start, rule 3; Compiler → 10. The
//! front end → The parser → Where the grammar alone can't choose).

use laros_diagnostics::messages::{S073, S113};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

/// They're type arguments before a call's `(` and before a record's `{` alike. A record takes none
/// there: its literal is a `TypeName` and its fields (Language specification → Expressions →
/// Literals), so they're the one error, and the record around them is whole.
#[test]
fn type_arguments_at_a_statement_start_are_a_calls_and_an_error_in_a_record_literal() {
    let input = concat!(
        "function Box<number> makeBox() {\n",
        "  Box<number> { value: 1 }\n",
        "}\n",
        "function void f() {\n",
        "  Some<number>(1)\n",
        "}\n",
        "component C() {\n",
        "  <p>@{ Box<number> { value: 1 } }</p>\n",
        "}\n",
    );
    let in_a_record = |start: usize| {
        diag(
            S113 {
                types: "<number>",
                name: "Box",
            },
            start..start + "<number>".len(),
            "<number>",
        )
    };
    let record = |nth| at(input, "<number> { value", nth).start;
    assert_parse(
        "generic_record_and_call_at_statement_start",
        Entry::File,
        input,
        &[in_a_record(record(0)), in_a_record(record(1))],
    );
}

#[test]
fn a_comparison_at_a_statement_start_is_one_error_at_what_isnt_a_type() {
    let input = "function void f() {\n  High < task.priority\n}\n";
    assert_parse(
        "uppercase_less_than_at_statement_start",
        Entry::File,
        input,
        &[diag(
            S073 {
                found: "task.priority",
                name: "High",
            },
            at(input, "task.priority", 0),
            "task.priority",
        )],
    );
}

#[test]
fn the_same_comparison_after_an_equals_sign_is_a_comparison() {
    let input = "function void f() {\n  boolean urgent = High < task.priority\n}\n";
    assert_parse("uppercase_less_than_after_equals", Entry::File, input, &[]);
}

/// A name after the `>` and a `=` after it make the line a declaration, whatever its type
/// argument is called: that no type has the name is name resolution's error.
#[test]
fn a_type_argument_in_lowercase_is_a_type_in_a_declaration_with_a_value() {
    assert_parse(
        "type_argument_in_lowercase",
        Entry::Body,
        "List<order> all = load()\nb()\n",
        &[],
    );
}

/// A line of text that a name and a tag start is the same, whatever stands after the tag's name.
#[test]
fn a_tag_right_after_a_word_with_a_capital_is_one_error_at_its_name() {
    let input = "component C() {\n  Hello<b>x</b>\n  <p>y</p>\n}\n";
    let checked = assert_parse(
        "tag_right_after_a_word_with_a_capital",
        Entry::File,
        input,
        &[diag(
            S073 {
                found: "b",
                name: "Hello",
            },
            at(input, "b>", 0).start..at(input, "b>", 0).end - 1,
            "b",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 1);
}
