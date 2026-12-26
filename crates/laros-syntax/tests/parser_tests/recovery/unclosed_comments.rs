//! A `<!--` never closed runs to the end of the file, and its one error is the only one: what
//! it swallows, closers included, is comment text, so nothing it hides is reported as never
//! closed (Language specification → Lexical structure → Comments, the printed errors; Compiler
//! → 10. The front end → The lexers → Errors the lexer finds). The same holds in every mode.

use laros_diagnostics::messages::{S004, S022};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

fn comment_never_closed(input: &str, nth: usize) -> Diag {
    diag(S004 {}, at(input, "<!--", nth), "<!--")
}

macro_rules! only_the_comments_error {
    ($($name:ident: $entry:ident, $input:expr, $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let checked = assert_errors(
                Entry::$entry,
                input,
                &[comment_never_closed(input, $nth)],
            );
            assert_eq!(checked.count(SyntaxKind::ERROR), 0);
        }
    )*};
}

only_the_comments_error! {
    // The `(` and `[` it leaves open are not errors of their own.
    an_open_comment_inside_a_call_and_a_list: Body, "g(1, [2 <!-- note\nh()\n", 0;
    // A `-->` ends the inner `<!--`, and the outer one is still open.
    an_open_comment_with_a_closed_one_nested_in_it: Body, "x = 1 <!-- a <!-- b --> still open\n", 0;
    an_open_comment_in_an_elements_content: Content, "<p>a <!-- note</p>\n", 0;
    an_open_comment_on_a_files_first_line: File, "<!-- note\nnumber b = 2\n", 0;
    an_open_comment_after_a_declaration: File, "number a = 1\n<!-- note\n", 0;
    // The function's `}` is comment text: the function's `{` isn't reported.
    an_open_comment_in_a_function_swallows_its_brace: File, "function void f() {\n  g() <!-- note\n}\n", 0;
    an_open_comment_in_a_style_block:
        File, "component C() {\n  <p>x</p>\n  style {\n    p { margin: 0 } <!-- note\n", 0;
    an_open_comment_after_a_quoted_attribute_value: Content, "<p class=\"a\" <!-- note>x</p>\n", 0;
    an_open_comment_in_a_start_tags_attributes: Content, "<p <!-- note>x</p>\n", 0;
}

/// "A `-->` outside a comment is … a compile error in code" (Language specification → Lexical
/// structure → Comments, rule 5), and is trivia, "so the code around it reads on" (Compiler → 10. The
/// front end → The lexers → Errors the lexer finds). JavaScript's `n --> 0` is that one mistake.
#[test]
fn a_comments_end_between_two_values_is_one_error_and_its_header_closes() {
    for (name, input) in [
        (
            "comments_end_in_a_condition",
            "while (n --> 0) { a() }\nb()\n",
        ),
        ("comments_end_in_parentheses", "x = (n --> 0)\nb()\n"),
    ] {
        let expected = [diag(
            S022 {
                close: "-->",
                open: "<!--",
            },
            at(input, "-->", 0),
            "-->",
        )
        .with_its_edit(Entry::Body, input)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_unclosed_comments() {
    assert_tree(
        "an_open_comment_on_a_files_first_line",
        Entry::File,
        "<!-- note\nnumber b = 2\n",
    );
}
