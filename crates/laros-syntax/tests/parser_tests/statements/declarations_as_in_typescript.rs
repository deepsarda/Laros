//! A declaration in a body written as another language writes it: one error at its first word, or
//! over its type, "which says what to write here", and "the name in such a declaration counts as
//! declared" (Language specification → Declarations → The order of parts).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `word`, whose example is `like`.
fn has_no(input: &str, word: &str, like: &str) -> Diag {
    diag(
        Code::S156,
        at(input, word, 0),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write a type, like {like}."),
    )
}

/// `Name x = …` is a declaration, whose name is one: nothing in Laros takes a value apart, so each
/// name between the braces or brackets is one to declare.
#[test]
fn a_value_taken_apart_is_one_error_at_the_word_and_declares_each_name() {
    for (name, input, word, names) in [
        (
            "const_with_two_names_in_braces",
            "const { a, b } = f()\ny = 2\n",
            "const",
            2,
        ),
        (
            "let_with_two_names_in_brackets",
            "let [a, b] = c\ny = 2\n",
            "let",
            2,
        ),
        (
            "const_with_names_on_lines_of_their_own",
            "const {\n  a,\n  b,\n  d\n} = c\ny = 2\n",
            "const",
            3,
        ),
    ] {
        let expected = [has_no(input, word, "string a")];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), names, "{input}");
    }
}

/// The example leaves out a value too long to print.
#[test]
fn a_let_with_a_long_value_is_one_error_whose_example_has_no_value() {
    let input = "let x = \"a long string, which no example of a fix has room to write\"\ny = 2\n";
    let expected = [has_no(input, "let", "mut string x")];
    assert_parse("let_with_a_long_value", Entry::Body, input, &expected);
}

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
            Code::S153,
            at(input, ty, 0),
            ty,
            &format!("`{ty}` isn't a type: `|` joins types only where a `union` is declared"),
            "Declare it at the file's top level, like `union Value = string | number`, and write `Value` here.",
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
            Code::S152,
            at(input, ty, 0),
            ty,
            &format!("`{ty}` is how TypeScript writes this type"),
            &format!("Write `{right}`."),
        )];
        assert_parse(name, Entry::Body, input, &expected);
    }
    let input = "component C() {\n  int[] x\n  <p>a</p>\n}\n";
    let expected = [diag(
        Code::S152,
        at(input, "int[]", 0),
        "int[]",
        "`int[]` is how TypeScript writes this type",
        "Write `List<number>`.",
    )];
    assert_parse("list_of_ints_in_a_component", Entry::File, input, &expected);
}

/// C's `int x, y`: another language's type is the first mistake, and what follows the name is part
/// of its line.
#[test]
fn an_int_before_two_names_is_one_error_over_the_int() {
    let input = "int x, y\nz = 2\n";
    assert_parse(
        "int_before_two_names",
        Entry::Body,
        input,
        &[diag(
            Code::S150,
            at(input, "int", 0),
            "int",
            "`int` isn't a type, and a declaration starts with its type",
            "Write it like `number x`.",
        )],
    );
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
        &[diag(
            Code::S102,
            at(input, "void", 0),
            "void",
            "`x` can't have the type `void`: there would be nothing to put in it",
            "Write the type of the value it holds, or remove `x`.",
        )],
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
        &[diag(
            Code::S102,
            at(input, "void", 0),
            "void",
            "`x` can't have the type `void`: there would be nothing to put in it",
            "Write the type of the value it holds, or remove `x`.",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
}

#[test]
fn a_class_or_a_function_of_another_language_in_a_body_is_one_error_with_its_block() {
    for (name, input, word, message, fix) in [
        (
            "class_that_implements_an_interface",
            "class X implements Y { a() }\ny = 2\n",
            "class",
            "Laros has no `class`",
            "Write a record, like record X { … } for its data, and impl X { … } for its methods.",
        ),
        (
            "function_word_with_a_capital",
            "Function f(int a) { b() }\ny = 2\n",
            "Function",
            "Laros has no `Function`",
            "Write a function, like function number f() { … }.",
        ),
    ] {
        let expected = [diag(Code::S156, at(input, word, 0), word, message, fix)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
