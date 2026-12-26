//! A declaration typed as far as its words, its type or its name, above the lines that were there
//! already: what's missing is its one error, and the lines below stay (Compiler → 10. The front
//! end → The parser → Recovery, item 3: "a broken statement resumes at the next line that can
//! start one").

use laros_diagnostics::{
    NoteId,
    messages::{S021, S032, S065, S072, S085, S106, S118, S151},
    words::Place,
};
use laros_syntax::SyntaxKind;

use crate::recovery::text_in_code;
use crate::type_errors::{no_type, no_word_function, type_behind};
use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag, of_word};

/// The error of the row that `let` or `const` has.
fn not_needed(input: &str, word: &str) -> Diag {
    of_word(word, Place::Statement, at(input, word, 0))
}

/// A value that says how it's kept but stops before its `=` (Language specification →
/// Declarations → Values): with a word missing there too, that's its one error.
#[test]
fn a_value_with_a_url_alone_and_no_value_is_one_error_at_the_word() {
    for (entry, input) in [
        (Entry::Body, "url string? q\nb()\n"),
        (
            Entry::File,
            "component C() {\n  url string q\n  <p>a</p>\n}\n",
        ),
    ] {
        let url = at(input, "url", 0);
        let error = diag(S151::Url { word: "url" }, url.clone(), "url");
        assert_errors(entry, input, &[error.safe_over(url.end..url.end, " mut")]);
    }
}

#[test]
fn a_value_with_no_type_after_its_words_is_one_error() {
    let input = "local mut theme = \"a\"\nb()\n";
    assert_parse(
        "local_value_without_a_type",
        Entry::Body,
        input,
        &[no_type(input, "theme", 0)],
    );
}

/// "In a function's body, two names are the declaration that stops after its name" (Compiler →
/// 10. The front end → The parser → Where the grammar alone can't choose), and at a component's
/// top level they're text.
#[test]
fn a_word_and_a_name_are_a_declaration_in_a_function_and_text_in_a_component() {
    for (input, declared) in [
        ("save a\nb()\n", "a"),
        ("save a;\nb()\n", "a"),
        ("cookie currency\nb()\n", "currency"),
    ] {
        let start = input.find(' ').expect("two words") + 1;
        assert_errors(
            Entry::Body,
            input,
            &[diag(
                S085 { name: declared },
                start..start + declared.len(),
                declared,
            )],
        );
    }
    let input = "component C() {\n  see below\n  <p>a</p>\n}\n";
    assert_errors(Entry::File, input, &[text_in_code(input, "see below")]);
}

/// The word is JavaScript's, and comes first on its line, so what else the line lacks is found but not
/// shown.
#[test]
fn a_const_or_a_let_is_one_error_for_the_word_whatever_else_its_line_lacks() {
    let input = "const a \"x\"\nlet b \"y\"\nsave()\n";
    assert_errors(
        Entry::Body,
        input,
        &[not_needed(input, "const"), not_needed(input, "let")],
    );
    let input = "let a =\nstring? ok = null\n";
    let end = "let a =".len();
    let found = [
        not_needed(input, "let"),
        diag(
            S065::Value {
                sign: "=",
                what: NoteId::MissingValue,
            },
            end..end,
            "",
        ),
    ];
    let checked = assert_errors(Entry::File, input, &found[..1]);
    assert_eq!(checked.found, found);
    let input = "const Total\nfunction void f() { }\n";
    let found = [
        not_needed(input, "const"),
        diag(
            S106::Lowercase {
                kind: NoteId::AVariable,
                right: "total",
            },
            at(input, "Total", 0),
            "Total",
        ),
    ];
    let name = "const_with_a_capital_and_no_value";
    let checked = assert_parse(name, Entry::File, input, &found[..1]);
    assert_eq!(checked.found, found);
}

#[test]
fn a_field_of_typescript_above_a_function_is_one_error_that_turns_it_round() {
    let input = "count: number\nfunction void f() { }\n";
    assert_errors(
        Entry::File,
        input,
        &[type_behind(0, "count: number", "number count")],
    );
}

/// "A store holds values and functions" (Language specification → Declarations → Stores), so a
/// word that only starts one is refused there, and the value below it stays.
#[test]
fn a_word_alone_in_a_store_is_one_error_at_the_word() {
    let refused = |input: &str| diag(S118::ToDo {}, at(input, "derived", 0), "derived");
    let input = "store S {\n  derived\n  number ok = 1\n}\n";
    assert_errors(Entry::File, input, &[refused(input)]);
    let input = "store S {\n  mut number n = 0\n  derived";
    assert_errors(
        Entry::File,
        input,
        &[diag(S021::Brace {}, at(input, "{", 0), "{"), refused(input)],
    );
}

/// A word that starts a part of a page is typed before the rest of it: the page's own `{` is the
/// one thing never closed.
#[test]
fn a_word_that_ends_with_the_file_in_a_page_adds_no_error_of_its_own() {
    for input in ["page P() {\n  effect", "page P() {\n  <p>x</p>\n  head"] {
        assert_errors(
            Entry::File,
            input,
            &[diag(S021::Brace {}, at(input, "{", 0), "{")],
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
            &[no_word_function(&input, "number x")],
        );
    }
}

/// A `(` isn't one of the tokens that go on from the line above (Language specification → Lexical
/// structure → Statements and line breaks, rule 2), so it's no parameter list of the name there.
#[test]
fn a_value_that_stops_after_its_name_takes_no_paren_from_the_line_below() {
    let input = "number n\n(b).c()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S032 {
                declaration: "n",
                start: "number n",
                value: "0",
            },
            at(input, "n", 1),
            "n",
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
        &[no_word_function(input, "number area")],
    );
}

/// With no `impl` before it, nothing on the line starts a declaration of the file.
#[test]
fn an_impl_that_lost_its_word_is_one_error_over_all_of_it() {
    let input = "Shape for Circle { }\nrecord R { string s }\n";
    let line = "Shape for Circle { }";
    assert_errors(
        Entry::File,
        input,
        &[diag(S072::Unfinished {}, at(input, line, 0), line)],
    );
}

/// Two names on a line of a component are text by mistake, unless the first is JavaScript's word
/// for a declaration: then that word is the error.
#[test]
fn a_let_or_a_const_and_a_name_in_a_component_is_one_error_for_the_word() {
    for (line, word) in [
        ("let title", "let"),
        ("let mut title", "let"),
        ("const title", "const"),
    ] {
        let input = format!("component C() {{\n  {line}\n  <p>a</p>\n}}\n");
        let expected = [not_needed(&input, word)];
        let checked = assert_errors(Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 1, "{input}");
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_declarations_still_being_typed() {
    for (name, entry, input) in [
        (
            "typed_mut_after_the_type",
            Entry::Body,
            "a()\nnumber mut count",
        ),
        ("cookie_and_a_name", Entry::Body, "cookie currency\nb()\n"),
    ] {
        assert_tree(name, entry, input);
    }
}
