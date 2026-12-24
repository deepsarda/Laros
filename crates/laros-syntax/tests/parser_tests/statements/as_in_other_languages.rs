//! Statements written as in JavaScript or TypeScript: a loop over `const x`, a loop over `for
//! await`, a `;` between a header and its block, and a value in single quotes. Each mistake is
//! one error, and what's around it is read as if it weren't there (Compiler → 10. The front end →
//! The parser → Recovery).

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

fn has_no(input: &str, nth: usize, word: &str, like: &str) -> Diag {
    diag(
        Code::S156,
        at(input, word, nth),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write a type, like {like}."),
    )
}

/// `text`, found where `needs` was expected.
fn remove(input: &str, text: &str, needs: &str) -> Diag {
    diag(
        Code::S020,
        at(input, text, 0),
        text,
        &format!("expected {needs}, found `{text}`"),
        &format!("Remove `{text}`, or write {needs} in its place."),
    )
}

/// `for (const todo of todos)` is `for (Todo todo of todos)` (Statements → Statements of other
/// languages). `of` is a name like any other, before the `of` of the loop too.
#[test]
fn const_in_a_loop_is_one_error_and_its_name_stays() {
    let input = concat!(
        "for (const row of rows) { save(row) }\n",
        "for (let of of rows) { save(of) }\n",
        "for (Item of of rows) { save(of) }\n",
    );
    assert_parse(
        "const_in_a_loop",
        Entry::Body,
        input,
        &[
            has_no(input, 0, "const", "Row row"),
            has_no(input, 0, "let", "Of of"),
        ],
    );
}

/// A value's name starts with a lowercase letter, so that's a mistake of its own (Lexical
/// structure → Names, rule 5).
#[test]
fn const_in_a_loop_before_an_uppercase_name_is_two_errors() {
    let input = "for (const Item of items) { save(Item) }\n";
    assert_parse(
        "const_in_a_loop_before_an_uppercase_name",
        Entry::Body,
        input,
        &[
            has_no(input, 0, "const", "Item item"),
            diag(
                Code::S106,
                at(input, "Item", 0),
                "Item",
                "constant names start with a lowercase letter",
                "Rename `Item` to `item`.",
            ),
        ],
    );
}

/// The `(` is there, after the word, so nothing is to be added.
#[test]
fn await_after_for_is_one_error_and_the_loop_stays() {
    let input = "for await (number n of numbers()) { save(n) }\nb()\n";
    assert_reads_as(
        Entry::Body,
        input,
        "for (number n of numbers()) { save(n) }\nb()\n",
        &["await"],
        &[remove(input, "await", "`(`")],
    );
}

#[test]
fn a_semicolon_between_a_header_and_its_block_is_one_error_and_the_block_stays() {
    for header in ["if (c)", "while (c)", "for (string a of b)"] {
        for block in ["{ save() }", "{\n  save()\n}"] {
            let input = format!("{header}; {block}\nb()\n");
            assert_reads_as(
                Entry::Body,
                &input,
                &format!("{header} {block}\nb()\n"),
                &[";"],
                &[remove(&input, ";", "`{`")],
            );
        }
    }
}

/// The type and the quotes are two mistakes, and the type's line writes the value as it should
/// be.
#[test]
fn a_foreign_constant_in_single_quotes_is_two_errors() {
    let input = "const a = 'x'\nlet b = 'y'\nsave()\n";
    let quotes = |written: &str, right: &str| {
        diag(
            Code::S006,
            at(input, written, 0),
            written,
            &format!("strings use double quotes, and {written} uses single ones"),
            &format!("Write {right}. laros fix writes it."),
        )
        .safe(right)
    };
    assert_parse(
        "foreign_constants_in_single_quotes",
        Entry::Body,
        input,
        &[
            has_no(input, 0, "const", "string a = \"x\""),
            quotes("'x'", "\"x\""),
            has_no(input, 0, "let", "mut string b = \"y\""),
            quotes("'y'", "\"y\""),
        ],
    );
}

/// `undefined` is JavaScript's word for what `null` says here (Types → Nullable types, rule 4), so
/// the type of one that holds it is nullable, and the value tells no more of it.
#[test]
fn a_foreign_constant_that_holds_undefined_is_one_error_that_writes_null() {
    let input = "let a = undefined\nconst b = undefined\nsave()\n";
    assert_parse(
        "foreign_constants_that_hold_undefined",
        Entry::Body,
        input,
        &[
            has_no(input, 0, "let", "mut …? a = null"),
            has_no(input, 0, "const", "…? b = null"),
        ],
    );
}

/// The quote starts a string that ends with its line, and what's on the line is the string's,
/// the block's `}` too (Recovery, item 3).
#[test]
fn an_apostrophe_in_a_block_on_one_line_is_one_error() {
    let input = "if (a) { it's fine }\nb()\n";
    assert_parse(
        "apostrophe_in_a_block_on_one_line",
        Entry::Body,
        input,
        &[diag(
            Code::S043,
            at(input, "'s fine }", 0),
            "'s fine }",
            "strings use double quotes, and 's fine } uses single ones",
            "Write it between double quotes, closed where the string ends.",
        )],
    );
}

fn no_name(input: &str, nth: usize) -> Diag {
    diag(
        Code::S020,
        at(input, "=", nth),
        "=",
        "expected a name, found `=`",
        "Add a name here.",
    )
}

#[test]
fn a_type_with_no_name_before_its_value_lacks_the_name() {
    let input = "string = \"a\"\nmut number = 1\nList<string> = []\nsave()\n";
    assert_parse(
        "values_without_a_name_in_a_body",
        Entry::Body,
        input,
        &[no_name(input, 0), no_name(input, 1), no_name(input, 2)],
    );
}

/// "A syntax error is reported at the first token no production can take there" (Language
/// specification → How to read this specification → Grammar notation), and a type starts a
/// declaration at the top level too.
#[test]
fn a_type_with_no_name_at_the_top_level_lacks_the_name_too() {
    let input = "string = \"a\"\nList<string> = []\nfunction void f() { }\n";
    assert_parse(
        "values_without_a_name_at_the_top_level",
        Entry::File,
        input,
        &[no_name(input, 0), no_name(input, 1)],
    );
}

/// "`number total() { … }`, with no `function`", is one error at its first word (Language
/// specification → Declarations → The order of parts), whatever its body holds.
#[test]
fn a_function_without_its_word_is_one_error_and_all_of_its_body_is_part_of_it() {
    let input =
        "void save() {\n  if (ok) {\n    g()\n  }\n  config { a: 1 }\n}\nrecord R { string s }\n";
    assert_parse(
        "function_of_c_with_blocks_in_its_body",
        Entry::File,
        input,
        &[diag(
            Code::S156,
            at(input, "void save", 0),
            "void save",
            "Laros has no `void save(…)`",
            "Write a function, like function void save() { … }.",
        )],
    );
}
