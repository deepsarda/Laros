//! What the validation pass finds in an example: a `head` or a `style` in the wrong place
//! (Language specification → Declarations → Components, pages and layouts → The body, rule 2). It's
//! valid syntax, so it goes with the mark `<!-- error`, never with `<!-- syntax error`.

use laros_docs::Entry;

use crate::check::{ExampleCheck, SyntaxFinding, check_example};
use crate::tests::{clean, example, finding};

const STYLE_NOT_LAST: &str = "style must come last in a body, and here something stands below it";
const HEAD_NOT_FIRST: &str =
    "head must come first in a page's or a layout's body, and here something stands above it";

/// `S036` at the `nth` `style` of `code`, which `holder` holds.
fn style_inside(code: &str, nth: usize, holder: &str) -> SyntaxFinding {
    let message = format!(
        "style can only stand at the end of a component's, a page's or a layout's body, and this \
         one is inside {holder}"
    );
    finding(code, "S036", "style", nth, &message)
}

/// `S033` at the first `head` of `code`, which `holder` holds.
fn head_inside(code: &str, holder: &str) -> SyntaxFinding {
    let message = format!(
        "head can only stand at the top of a page's or a layout's body, and this one is inside \
         {holder}"
    );
    finding(code, "S033", "head", 0, &message)
}

fn assert_unexpected(entry: Entry, code: &str, unexpected: Vec<SyntaxFinding>) {
    let check = check_example(&example(code));
    assert_eq!(
        check,
        ExampleCheck {
            unexpected,
            ..clean(entry)
        },
        "{code}"
    );
    assert!(!check.passed(), "{code}");
}

/// A fragment is shown without what's around it, and a page's body takes both blocks.
#[test]
fn a_head_first_and_a_style_last_are_right_in_a_body_on_their_own_or_not() {
    for code in [
        "style {\n  p { color: red }\n}",
        "head { title: \"Todos\" }",
        "head { title: \"Todos\" }\n<p>Hi</p>\nstyle {\n  p { color: red }\n}",
        "<!-- a comment stands nowhere -->\nhead { title: \"Todos\" }\nstyle { p { color: red } }\n<!-- nor here -->",
    ] {
        assert_eq!(check_example(&example(code)), clean(Entry::Body), "{code}");
    }
}

#[test]
fn a_style_with_code_below_it_is_an_error_at_its_word() {
    let body = "<b>Hi</b>\nstyle {\n  p { color: red }\n}\n<p>Hi</p>";
    assert_unexpected(
        Entry::Body,
        body,
        vec![finding(body, "S028", "style", 0, STYLE_NOT_LAST)],
    );
    // At the fragment's very start, right after the page's line above it.
    let first = "style { p { color: red } }\n<p>Hi</p>";
    assert_unexpected(
        Entry::Body,
        first,
        vec![finding(first, "S028", "style", 0, STYLE_NOT_LAST)],
    );
    let file = "component Card() {\n  style { p { color: red } }\n  <p>Hi</p>\n}";
    assert_unexpected(
        Entry::File,
        file,
        vec![finding(file, "S028", "style", 0, STYLE_NOT_LAST)],
    );
}

#[test]
fn a_head_with_code_above_it_is_an_error_at_its_word() {
    let body = "number n = 1\nhead { title: \"Todos\" }";
    assert_unexpected(
        Entry::Body,
        body,
        vec![finding(body, "S027", "head", 0, HEAD_NOT_FIRST)],
    );
}

#[test]
fn a_head_or_a_style_in_an_if_is_an_error_that_names_the_if() {
    let head = "number n = 1\nif (n == 1) {\n  head { title: \"One\" }\n}";
    assert_unexpected(Entry::Body, head, vec![head_inside(head, "an `if`")]);
    let style = "if (wide) {\n  style { p { color: red } }\n}";
    assert_unexpected(Entry::Body, style, vec![style_inside(style, 0, "an `if`")]);
}

/// In a file each declaration's own body counts, with no page around it.
#[test]
fn a_head_or_a_style_in_a_files_other_declarations_names_what_holds_it() {
    let head = "component Card() {\n  head { title: \"Card\" }\n  <p>Hi</p>\n}";
    assert_unexpected(Entry::File, head, vec![head_inside(head, "a component")]);
    let style = "function void paint() {\n  style { p { color: red } }\n}";
    assert_unexpected(
        Entry::File,
        style,
        vec![style_inside(style, 0, "a function")],
    );
}

#[test]
fn a_line_marked_error_meets_the_error_of_the_validation_pass_on_it() {
    let code = "\
style { p { color: red } } <!-- error: something stands below it -->
number n = wrong <!-- error: no such name -->
<p>Hi</p>";
    let check = check_example(&example(code));
    assert_eq!(
        check,
        ExampleCheck {
            validated: 1,
            unchecked_marks: 1,
            ..clean(Entry::Body)
        }
    );
    assert!(check.passed());
}

/// "The line is valid syntax and doesn't compile" is what `<!-- error` says, and a `<!-- syntax
/// error` says it "fits no production", which a misplaced `style` does.
#[test]
fn a_line_marked_syntax_error_isnt_met_by_an_error_of_the_validation_pass() {
    let code = "style { p { color: red } } <!-- syntax error: not last -->\n<p>Hi</p>";
    let check = check_example(&example(code));
    assert_eq!(
        check,
        ExampleCheck {
            unexpected: vec![finding(code, "S028", "style", 0, STYLE_NOT_LAST)],
            unmet_marks: vec![1],
            ..clean(Entry::Body)
        }
    );
    assert!(!check.passed());
}

/// Neither a mark on another line nor a `<!-- warning` on its own stands for it.
#[test]
fn an_error_of_the_validation_pass_off_the_marked_lines_is_unexpected() {
    let code = "\
style { p { color: red } } <!-- warning: not last -->
<p>Hi</p> <!-- error: something stands above it -->";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            unexpected: vec![finding(code, "S028", "style", 0, STYLE_NOT_LAST)],
            unchecked_marks: 2,
            ..clean(Entry::Body)
        }
    );
}

/// The errors of both passes are listed together, in the order they stand in the text.
#[test]
fn syntax_errors_and_the_validation_passs_are_listed_in_text_order() {
    let code = "string a = 'one'\nstyle { p { color: red } }\nstring b = 'two'";
    assert_unexpected(
        Entry::Body,
        code,
        vec![
            finding(
                code,
                "S006",
                "'one'",
                0,
                "strings use double quotes, and 'one' uses single ones",
            ),
            finding(code, "S028", "style", 0, STYLE_NOT_LAST),
            finding(
                code,
                "S006",
                "'two'",
                0,
                "strings use double quotes, and 'two' uses single ones",
            ),
        ],
    );
}
