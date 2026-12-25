//! A declaration typed as far as its words, its type or its name, above the lines that were there
//! already: what's missing is its one error, and the lines below stay (Compiler → 10. The front
//! end → The parser → Recovery, item 3: "a broken statement resumes at the next line that can
//! start one").

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

fn cannot_declare(input: &str, words: &str, fix: &str) -> Diag {
    diag(
        Code::S151,
        at(input, words, 0),
        words,
        &format!("a value can't be declared with `{words}`"),
        fix,
    )
}

/// The error at `word` of another language, whose fix starts like `fix`.
fn has_no(input: &str, word: &str, fix: &str) -> Diag {
    diag(
        Code::S156,
        at(input, word, 0),
        word,
        &format!("Laros has no `{word}`"),
        fix,
    )
}

/// A value that says how it's kept but stops before its `=` (Language specification →
/// Declarations → Values): the error over the words writes a starting value too.
#[test]
fn a_value_with_its_words_out_of_order_and_no_value_is_one_error_that_writes_both() {
    for (name, entry, input, words, fix) in [
        (
            "typed_mut_after_the_type",
            Entry::Body,
            "a()\nnumber mut count",
            "number mut",
            "Write `mut number count = 0`.",
        ),
        (
            "typed_nullable_url",
            Entry::Body,
            "url string? q\nb()\n",
            "url",
            "Write `url mut string? q = null`.",
        ),
        (
            "typed_url_in_a_component",
            Entry::File,
            "component C() {\n  url string q\n  <p>a</p>\n}\n",
            "url",
            "Write `url mut string q = \"\"`.",
        ),
    ] {
        assert_parse(name, entry, input, &[cannot_declare(input, words, fix)]);
    }
}

#[test]
fn a_value_with_no_type_after_its_words_is_one_error() {
    let input = "local mut theme = \"a\"\nb()\n";
    assert_parse(
        "local_value_without_a_type",
        Entry::Body,
        input,
        &[diag(
            Code::S103,
            at(input, "theme", 0),
            "theme",
            "`theme` has no type",
            "Write it before the name, like `local mut string theme`.",
        )],
    );
}

/// "In a function's body, two names are the declaration that stops after its name" (Compiler →
/// 10. The front end → The parser → Where the grammar alone can't choose), and at a component's
/// top level they're text.
#[test]
fn a_word_and_a_name_are_a_declaration_in_a_function_and_text_in_a_component() {
    for (name, input, declared) in [
        ("word_and_a_name_in_a_function", "save a\nb()\n", "a"),
        ("word_and_a_name_above_a_semicolon", "save a;\nb()\n", "a"),
        ("cookie_and_a_name", "cookie currency\nb()\n", "currency"),
    ] {
        let start = input.find(' ').expect("two words") + 1;
        assert_parse(
            name,
            Entry::Body,
            input,
            &[diag(
                Code::S085,
                start..start + declared.len(),
                declared,
                &format!("`{declared}` has no starting value"),
                &format!("Give it one: write `= value` after `{declared}`."),
            )],
        );
    }
    let input = "component C() {\n  see below\n  <p>a</p>\n}\n";
    assert_parse(
        "word_and_a_name_in_a_component",
        Entry::File,
        input,
        &[diag(
            Code::S024,
            at(input, "see below", 0),
            "see below",
            "`see below` is text in the wrong place: a body's top level is code",
            "Put it inside a tag, like <p>see below</p>, or write it as a string: \"see below\".",
        )],
    );
}

/// The word is JavaScript's, and comes first on its line, so what else the line lacks is found but not
/// shown. The advice has a value, "since what the advice writes has to compile" (Declarations → Scope),
/// and after an `=` it's the other error that asks for one.
#[test]
fn a_const_or_a_let_is_one_error_for_the_word_whatever_else_its_line_lacks() {
    let input = "const a \"x\"\nlet b \"y\"\nsave()\n";
    assert_parse(
        "const_and_let_without_an_equals_sign",
        Entry::Body,
        input,
        &[
            has_no(input, "const", "Write a type, like string a = …."),
            has_no(input, "let", "Write a type, like mut string b = …."),
        ],
    );
    let input = "let a =\nstring? ok = null\n";
    let end = "let a =".len();
    let found = [
        has_no(input, "let", "Write a type, like … a."),
        diag(
            Code::S065,
            end..end,
            "",
            "a value is missing after `=`",
            "Write the value, or remove the `=`.",
        ),
    ];
    let checked = assert_parse("let_without_its_value", Entry::File, input, &found[..1]);
    assert_eq!(checked.found, found);
    let input = "const Total\nfunction void f() { }\n";
    let found = [
        has_no(input, "const", "Write a type, like string total = \"\"."),
        diag(
            Code::S106,
            at(input, "Total", 0),
            "Total",
            "constant names start with a lowercase letter",
            "Rename `Total` to `total`.",
        ),
    ];
    let name = "const_with_a_capital_and_no_value";
    let checked = assert_parse(name, Entry::File, input, &found[..1]);
    assert_eq!(checked.found, found);
}

#[test]
fn a_field_of_typescript_above_a_function_is_one_error_that_turns_it_round() {
    let input = "count: number\nfunction void f() { }\n";
    assert_parse(
        "typescript_order_with_no_value",
        Entry::File,
        input,
        &[diag(
            Code::S104,
            at(input, "count: number", 0),
            "count: number",
            "`count: number` is in TypeScript's order: in Laros the type comes first",
            "Write `number count`.",
        )],
    );
}

/// "A store holds values and functions" (Language specification → Declarations → Stores), so a
/// word that only starts one is refused there, and the value below it stays.
#[test]
fn a_word_alone_in_a_store_is_one_error_at_the_word() {
    let refused = |input: &str| {
        diag(
            Code::S118,
            at(input, "derived", 0),
            "derived",
            "a store holds values and functions, so `derived` can't stand in it",
            "Move it into a function of the store.",
        )
    };
    let input = "store S {\n  derived\n  number ok = 1\n}\n";
    assert_parse(
        "word_alone_above_a_stores_value",
        Entry::File,
        input,
        &[refused(input)],
    );
    let input = "store S {\n  mut number n = 0\n  derived";
    assert_parse(
        "word_alone_at_the_end_of_a_store",
        Entry::File,
        input,
        &[
            diag(
                Code::S021,
                at(input, "{", 0),
                "{",
                "this `{` is never closed",
                "Close it with `}` where its block ends.",
            ),
            refused(input),
        ],
    );
}

/// A word that starts a part of a page is typed before the rest of it: the page's own `{` is the
/// one thing never closed.
#[test]
fn a_word_that_ends_with_the_file_in_a_page_adds_no_error_of_its_own() {
    for (name, input) in [
        ("typed_effect", "page P() {\n  effect"),
        ("typed_head", "page P() {\n  <p>x</p>\n  head"),
    ] {
        assert_parse(
            name,
            Entry::File,
            input,
            &[diag(
                Code::S021,
                at(input, "{", 0),
                "{",
                "this `{` is never closed",
                "Close it with `}` where its block ends.",
            )],
        );
    }
}

/// A function as C, C# or TypeScript starts one, typed as far as its `(`: the line below isn't its
/// parameters.
#[test]
fn a_function_of_another_language_that_stops_at_its_paren_leaves_the_line_below() {
    for (name, entry, below) in [
        ("above_a_value", Entry::Body, "number y = 2\n"),
        ("above_a_tag", Entry::File, "tag T\n"),
        ("above_a_cookie", Entry::File, "cookie string theme\n"),
    ] {
        let input = format!("number x(\n{below}");
        assert_parse(
            &format!("typed_function_of_c_{name}"),
            entry,
            &input,
            &[diag(
                Code::S156,
                at(&input, "number x", 0),
                "number x",
                "Laros has no `number x(…)`",
                "Write a function, like function number x() { … }.",
            )],
        );
    }
}

#[test]
fn an_async_function_with_a_list_of_typescript_is_one_error_and_keeps_its_body() {
    let input = "async int[] f() { return [] }\nrecord R { string s }\n";
    assert_parse(
        "async_function_with_an_array_type",
        Entry::File,
        input,
        &[has_no(
            input,
            "async",
            "Write a function, like function List<number> f() { … }.",
        )],
    );
}

/// A `(` isn't one of the tokens that go on from the line above (Language specification → Lexical
/// structure → Statements and line breaks, rule 2), so it's no parameter list of the name there.
#[test]
fn a_value_that_stops_after_its_name_takes_no_paren_from_the_line_below() {
    let input = "number n\n(b).c()\n";
    assert_parse(
        "value_without_its_value_above_a_paren",
        Entry::Body,
        input,
        &[diag(
            Code::S032,
            at(input, "n", 1),
            "n",
            "`n` has no starting value",
            "Give it one, like number n = 0.",
        )],
    );
}

#[test]
fn a_function_of_an_interface_that_stops_at_its_paren_leaves_the_one_below() {
    let input = "interface Shape {\n  number area(\n  function number size()\n}\n";
    assert_parse(
        "typed_function_of_c_in_an_interface",
        Entry::File,
        input,
        &[diag(
            Code::S156,
            at(input, "number area", 0),
            "number area",
            "Laros has no `number area(…)`",
            "Write a function, like function number area().",
        )],
    );
}

/// With no `impl` before it, nothing on the line starts a declaration of the file.
#[test]
fn an_impl_that_lost_its_word_is_one_error_over_all_of_it() {
    let input = "Shape for Circle { }\nrecord R { string s }\n";
    let line = "Shape for Circle { }";
    assert_parse(
        "impl_without_its_word",
        Entry::File,
        input,
        &[diag(
            Code::S072,
            at(input, line, 0),
            line,
            &format!(
                "a file's top level holds declarations and setup statements, so `{line}` can't stand here"
            ),
            "Remove it, or make it a declaration, like `function void load() { … }`.",
        )],
    );
}

/// Two names on a line of a component are text by mistake, unless the first is JavaScript's word
/// for a declaration: then that word is the error, and its fix gives the name a value.
#[test]
fn a_let_or_a_const_and_a_name_in_a_component_is_one_error_for_the_word() {
    for (name, line, word, like) in [
        (
            "let_and_a_name_in_a_component",
            "let title",
            "let",
            "mut string title = \"\"",
        ),
        (
            "let_mut_and_a_name_in_a_component",
            "let mut title",
            "let",
            "mut string title = \"\"",
        ),
        (
            "const_and_a_name_in_a_component",
            "const title",
            "const",
            "string title = \"\"",
        ),
    ] {
        let input = format!("component C() {{\n  {line}\n  <p>a</p>\n}}\n");
        let expected = [has_no(&input, word, &format!("Write a type, like {like}."))];
        let checked = assert_parse(name, Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 1, "{input}");
    }
}
