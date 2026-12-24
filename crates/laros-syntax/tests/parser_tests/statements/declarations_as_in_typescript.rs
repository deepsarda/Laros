//! A declaration in a body written as another language writes it: one error at its first word, or
//! over its type, "which says what to write here", and "the name in such a declaration counts as
//! declared" (Language specification → Declarations → The order of parts).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, check, diag};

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

/// The error at `word`, before the parts of a value that's taken apart.
fn takes_nothing_apart(input: &str, word: &str, fix: &str) -> Diag {
    diag(
        Code::S156,
        at(input, word, 0),
        word,
        &format!("Laros has no `{word}`"),
        fix,
    )
}

/// `const { id, title } = t` and `const [a, b] = t` are "each field or item on its own: `string id =
/// t.id`, `string? a = t[0]`", and each name in them counts as declared.
#[test]
fn a_value_taken_apart_is_one_error_at_the_word_and_declares_each_name() {
    for (name, input, word, names, fix) in [
        (
            "const_with_two_names_in_braces",
            "const { a, b } = f()\ny = 2\n",
            "const",
            2,
            "Give the value a type and a name first, and read its fields from it, like `todo.id`.",
        ),
        (
            "let_with_two_names_in_brackets",
            "let [a, b] = c\ny = 2\n",
            "let",
            2,
            "Read each item on its own, like `string? a = c[0]`.",
        ),
        (
            "const_with_names_on_lines_of_their_own",
            "const {\n  a,\n  b,\n  d\n} = c\ny = 2\n",
            "const",
            3,
            "Read each field on its own, like `string a = c.a`.",
        ),
    ] {
        let expected = [takes_nothing_apart(input, word, fix)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), names, "{input}");
    }
}

/// "A value that isn't a plain name, like `load()`, gets a type and a name first, so it runs once."
#[test]
fn the_advice_for_a_value_taken_apart_reads_its_first_part_from_a_plain_name() {
    let field =
        "Give the value a type and a name first, and read its fields from it, like `todo.id`.";
    let item =
        "Give the value a type and a name first, and read its items from it, like `items[0]`.";
    let field_of = |read: &str| format!("Read each field on its own, like `{read}`.");
    let item_of = |read: &str| format!("Read each item on its own, like `{read}`.");
    for (taken_apart, fix) in [
        ("{ id, title } = t", field_of("string id = t.id")),
        ("{ id } = t.b", field_of("string id = t.b.id")),
        ("{ id: a, title } = t", field_of("string a = t.id")),
        ("{ id, ...rest } = t", field_of("string id = t.id")),
        ("{ id = 1 } = t", field_of("string id = t.id")),
        ("{ a: { id } } = t", field_of("string id = t.a.id")),
        ("{ id }: Props = t", field_of("string id = t.id")),
        ("[a, b] = t", item_of("string? a = t[0]")),
        ("[, b] = t", item_of("string? b = t[1]")),
        ("[a, ...rest] = t", item_of("string? a = t[0]")),
        ("{ id, title } = load()", field.to_owned()),
        ("{ id } = await load()", field.to_owned()),
        ("{ id } = t[0]", field.to_owned()),
        ("[a, b] = load()", item.to_owned()),
    ] {
        for word in ["const", "let", "var"] {
            for (entry, before, after) in [
                (Entry::Body, "", "z = 1\n"),
                (Entry::File, "", "record Below { string s }\n"),
                (Entry::File, "export ", "record Below { string s }\n"),
            ] {
                let input = format!("{before}{word} {taken_apart}\n{after}");
                let expected = [takes_nothing_apart(&input, word, &fix)];
                assert_eq!(check(entry, &input).diags, expected, "{input:?}");
            }
        }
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

/// C's `int x, y` declares two names in one: "a declaration declares one name, and this one declares
/// several". The advice writes each with Laros's own name for the type and its empty value
/// (Declarations → The order of parts).
#[test]
fn an_int_before_two_names_is_one_error_that_writes_a_declaration_for_each() {
    let input = "int x, y\nz = 2\n";
    assert_parse(
        "int_before_two_names",
        Entry::Body,
        input,
        &[diag(
            Code::S182,
            at(input, "int x, y", 0),
            "int x, y",
            "a declaration declares one name, and this one declares several",
            "Write a declaration for each: `number x = 0` and `number y = 0`.",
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
            "Write a function, like function void f(number a) { … }.",
        ),
    ] {
        let expected = [diag(Code::S156, at(input, word, 0), word, message, fix)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
