//! A declaration in a body written as another language writes it: one error at its first word, or
//! over its type, "which says what to write here", and "the name in such a declaration counts as
//! declared" (Language specification → Declarations → The order of parts).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S102, S152, S153, S156},
};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

/// A `|` joins types in a union's declaration and nowhere else, so the fix declares one with a name.
#[test]
fn types_joined_by_a_pipe_are_one_error_that_declares_a_union() {
    for (name, input, ty) in [
        (
            "two_types_joined_by_a_pipe",
            "string | number x = 1\ny = 2\n",
            "string | number",
        ),
        (
            "two_types_joined_by_a_pipe_with_no_blanks",
            "string|number x = 1\ny = 2\n",
            "string|number",
        ),
    ] {
        let expected = [diag(
            S153 {
                found: ty,
                why: NoteId::PipesJoinTypesInUnions,
                fix: NoteId::DeclareItLike.with(["union Value = string | number", "Value"]),
            },
            at(input, ty, 0),
            ty,
        )];
        assert_parse(name, Entry::Body, input, &expected);
    }
}

#[test]
fn a_type_or_null_and_a_list_with_brackets_are_one_error_that_writes_laross_type() {
    for (name, input, ty, right) in [
        (
            "nullable_type_or_null",
            "string? | null x = null\ny = 2\n",
            "string? | null",
            "string?",
        ),
        (
            "list_of_a_modules_type",
            "Shop.Order[] x = []\ny = 2\n",
            "Shop.Order[]",
            "List<Shop.Order>",
        ),
        (
            "list_of_a_nullable_type",
            "Todo?[] x = []\ny = 2\n",
            "Todo?[]",
            "List<Todo?>",
        ),
    ] {
        let expected = [diag(
            S152 {
                found: ty,
                fix: NoteId::WriteType.with([right]),
            },
            at(input, ty, 0),
            ty,
        )];
        assert_parse(name, Entry::Body, input, &expected);
    }
    let input = "component C() {\n  int[] x\n  <p>a</p>\n}\n";
    let expected = [diag(
        S152 {
            found: "int[]",
            fix: NoteId::WriteType.with(["List<number>"]),
        },
        at(input, "int[]", 0),
        "int[]",
    )];
    assert_parse("list_of_ints_in_a_component", Entry::File, input, &expected);
}

/// "A variable, a field or a parameter can't have" the type `void`, "because there would be nothing to
/// put in it" (Language specification → Types → void and never).
#[test]
fn a_mounted_value_of_the_type_void_is_one_error_over_the_void() {
    let input = "mount void x = f()\ny = 2\n";
    let checked = assert_parse(
        "mounted_void",
        Entry::Body,
        input,
        &[diag(S102 { name: "x" }, at(input, "void", 0), "void")],
    );
    assert_eq!(checked.count(SyntaxKind::MOUNT_DECL), 1);
}

/// What's wrong is the type, so the value it lacks is no second error.
#[test]
fn a_name_of_the_type_void_with_no_value_is_one_error_over_the_void() {
    let input = "void x\ny = 2\n";
    let checked = assert_parse(
        "void_and_a_name",
        Entry::Body,
        input,
        &[diag(S102 { name: "x" }, at(input, "void", 0), "void")],
    );
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
}

#[test]
fn a_class_or_a_function_of_another_language_in_a_body_is_one_error_with_its_block() {
    for (name, input, word, kind, like) in [
        (
            "class_that_implements_an_interface",
            "class X implements Y { a() }\ny = 2\n",
            "class",
            NoteId::ARecord,
            "record X { … } for its data, and impl X { … } for its methods",
        ),
        (
            "function_word_with_a_capital",
            "Function f(int a) { b() }\ny = 2\n",
            "Function",
            NoteId::AFunction,
            "function void f(number a) { … }",
        ),
    ] {
        let fix = NoteId::WriteOneLike.with([Arg::from(kind), Arg::from(like)]);
        let expected = [diag(S156 { word, fix }, at(input, word, 0), word)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
