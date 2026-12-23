//! Items that share a line (Language specification → How to read this specification →
//! Grammar notation, `newline`; Markup → Modes → Where a tag can start): a line break or a `;` ends a
//! statement, so an item that starts on the line of a complete one, with nothing between them,
//! is one error at its first token, once per line; a comma is never a separator of `match`
//! arms; and a line that ends inside a type's `<` or before a declaration's name is one error.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

fn another(input: &str, at_text: &str, nth: usize, item: &str, what: &str) -> Diag {
    diag(
        Code::S067,
        at(input, at_text, nth),
        at_text,
        &format!(
            "`{item}` starts another {what} on this line, and nothing ends the one before it: a line break or a `;` does"
        ),
        &format!("Put `{item}` on a line of its own, or write `;` before it."),
    )
}

macro_rules! same_line {
    ($($name:ident: $entry:ident, $input:expr, at ($at:expr, $nth:expr), $item:expr, $what:expr;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::$entry,
                input,
                &[another(input, $at, $nth, $item, $what)],
            );
        }
    )*};
}

same_line! {
    two_declarations_of_values_on_a_line: Body, "number a = 1 number b = 2\n",
        at ("number", 1), "number b = 2", "statement";
    an_assignment_after_a_declaration_on_its_line: Body, "number a = 1 b = 2\n",
        at ("b", 1), "b = 2", "statement";
    two_calls_on_a_line: Body, "f() g()\n", at ("g", 0), "g()", "statement";
    a_tag_right_after_a_complete_tag_starts_another_statement: Body, "<h1>A</h1> <p>B</p>\n",
        at ("<", 2), "<p>B</p>", "statement";
    a_mount_after_an_assignment_on_its_line: Body, "x = 1 mount Chart c = make()\nb()\n",
        at ("mount", 0), "mount Chart c = make()", "statement";
    a_ref_after_an_assignment_on_its_line: Body, "x = 1 ref Element e\nb()\n",
        at ("ref", 0), "ref Element e", "statement";
    words_after_a_call_at_the_end_of_the_file: Body, "b()\nsave() the row",
        at ("the", 0), "the row", "statement";
    a_word_after_a_tag_in_a_functions_body: Body, "<b>Total</b> price\nb()\n",
        at ("price", 0), "price", "statement";
    two_functions_on_a_line: File, "function void a() {} function void b() {}\n",
        at ("function", 1), "function void b() {}", "declaration";
    two_imports_on_a_line: File, "import { A } from \"./a\" import { B } from \"./b\"\n",
        at ("import", 1), "import { B } from \"./b\"", "import";
}

#[test]
fn three_items_on_a_line_are_one_error_at_the_second() {
    let input = "f() g() h()\n";
    assert_parse(
        "three_calls_on_a_line",
        Entry::Body,
        input,
        &[another(input, "g", 0, "g()", "statement")],
    );
}

#[test]
fn a_semicolon_between_two_items_on_a_line_ends_the_first() {
    assert_parse(
        "two_declarations_split_by_a_semicolon",
        Entry::Body,
        "number a = 1; number b = 2\n",
        &[],
    );
}

/// Only two items that both parsed cleanly get the error: a broken one's own error is the one.
#[test]
fn an_item_beside_a_broken_one_on_its_line_adds_no_second_error() {
    let missing_arg = |input: &str| {
        diag(
            Code::S020,
            at(input, ",", 0),
            ",",
            "expected an argument, found `,`",
            "Remove `,`, or write an argument in its place.",
        )
    };
    for (name, input, expected) in [
        (
            "broken_item_then_clean_item",
            "f(,) g()\n",
            missing_arg("f(,) g()\n"),
        ),
        (
            "clean_item_then_broken_item",
            "f() g(,)\n",
            missing_arg("f() g(,)\n"),
        ),
        (
            "item_missing_a_value_then_clean_item",
            "f(1 +) g()\n",
            diag(
                Code::S065,
                at("f(1 +) g()\n", ")", 0),
                ")",
                "a value is missing after `+`",
                "Write the value, or remove the `+`.",
            ),
        ),
    ] {
        assert_parse(name, Entry::Body, input, &[expected]);
    }
}

fn comma_between_arms(input: &str, safe: &str) -> Diag {
    diag(
        Code::S071,
        at(input, ",", 0),
        ",",
        "a comma can't stand between `match` arms: arms are items on lines",
        "Remove the `,` and put the next arm on a line of its own, or write `;` in its place.",
    )
    .safe(safe)
}

#[test]
fn a_comma_between_arms_on_one_line_is_one_error_fixed_by_a_semicolon() {
    let input = "string s = match (x) { 1 => \"a\", 2 => \"b\" }\n";
    let checked = assert_parse(
        "comma_between_arms_on_a_line",
        Entry::Body,
        input,
        &[comma_between_arms(input, ";")],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::MATCH_ARM), 2);
}

#[test]
fn a_comma_at_the_end_of_an_arms_line_is_one_error_fixed_by_removing_it() {
    let input = "string s = match (x) {\n  1 => \"a\",\n  2 => \"b\"\n}\n";
    let checked = assert_parse(
        "comma_at_an_arms_line_end",
        Entry::Body,
        input,
        &[comma_between_arms(input, "")],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::MATCH_ARM), 2);
}

#[test]
fn type_arguments_left_open_at_a_line_end_are_one_error_at_the_angle() {
    let input = "List<Task\nnumber n = 1\n";
    assert_parse(
        "type_args_open_at_line_end",
        Entry::Body,
        input,
        &[diag(
            Code::S021,
            at(input, "<", 0),
            "<",
            "this `<` is never closed",
            "Close it with `>` on its line: List<Task>.",
        )],
    );
}

#[test]
fn type_arguments_left_open_at_a_files_top_level_are_the_same_one_error() {
    // At a file's top level the line is no setup statement: it's the same unclosed `<`.
    let input = "List<Task\nnumber n = 1\n";
    assert_parse(
        "type_args_open_at_line_end_in_a_file",
        Entry::File,
        input,
        &[diag(
            Code::S021,
            at(input, "<", 0),
            "<",
            "this `<` is never closed",
            "Close it with `>` on its line: List<Task>.",
        )],
    );
}

#[test]
fn a_declaration_whose_line_ends_before_its_name_declares_nothing() {
    let input = "mut number\ncount = 0\n";
    assert_parse(
        "declaration_line_ends_before_name",
        Entry::Body,
        input,
        &[diag(
            Code::S074,
            at(input, "number", 0),
            "number",
            "`number` declares nothing: its line ends before the name",
            "Write the name on the same line, like `number total = 0`.",
        )],
    );
}
