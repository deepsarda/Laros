//! What the validation pass finds in an example: a `head` or a `style` in the wrong place
//! (Language specification → Declarations → Components, pages and layouts → The body, rule 2), or a
//! loop in markup without a `key`. It's valid syntax, so it goes with the mark `<!-- error`, never
//! with `<!-- syntax error`.

use laros_diagnostics::messages::{S027, S028, S126};
use laros_docs::Entry;

use crate::check::{ExampleCheck, SyntaxFinding, check_example};
use crate::tests::{clean, example, finding, single_quotes};

/// `S028` at the first `style` of `code`.
fn style_not_last(code: &str) -> SyntaxFinding {
    finding(code, "style", 0, S028 {})
}

/// `S027` at the first `head` of `code`, which goes at the top.
fn head_not_first(code: &str) -> SyntaxFinding {
    finding(code, "head", 0, S027::Misplaced {})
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

/// In a function a `for` shows nothing, so it needs no `key`. One in markup does, whatever is
/// around it, and so does one in a component that's written out.
#[test]
fn a_for_without_a_key_is_right_in_a_body_on_its_own_and_wrong_in_markup() {
    for code in [
        "for (Task task of tasks) {\n  total += task.estimate\n}",
        "if (open) {\n  for (Task task of tasks) { save(task) }\n}",
    ] {
        assert_eq!(check_example(&example(code)), clean(Entry::Body), "{code}");
    }
    let no_key = |code, word: &str| finding(code, word, 0, S126 { word });
    let markup = "number n = 1\n<ul>@for (Task task of tasks) { <li>a</li> }</ul>";
    assert_unexpected(Entry::Body, markup, vec![no_key(markup, "@for")]);
    let file = "component Tasks(List<Task> tasks) {\n  for (Task task of tasks) { <p>a</p> }\n}";
    assert_unexpected(Entry::File, file, vec![no_key(file, "for")]);
}

#[test]
fn a_style_with_code_below_it_is_an_error_at_its_word() {
    let body = "<b>Hi</b>\nstyle {\n  p { color: red }\n}\n<p>Hi</p>";
    assert_unexpected(Entry::Body, body, vec![style_not_last(body)]);
    // At the fragment's very start, right after the page's line above it.
    let first = "style { p { color: red } }\n<p>Hi</p>";
    assert_unexpected(Entry::Body, first, vec![style_not_last(first)]);
    let file = "component Card() {\n  style { p { color: red } }\n  <p>Hi</p>\n}";
    assert_unexpected(Entry::File, file, vec![style_not_last(file)]);
}

#[test]
fn a_head_with_code_above_it_is_an_error_at_its_word() {
    let body = "number n = 1\nhead { title: \"Todos\" }";
    assert_unexpected(Entry::Body, body, vec![head_not_first(body)]);
}

#[test]
fn a_head_or_a_style_in_an_if_is_an_error_at_its_word() {
    let head = "number n = 1\nif (n == 1) {\n  head { title: \"One\" }\n}";
    assert_unexpected(Entry::Body, head, vec![head_not_first(head)]);
    let style = "if (wide) {\n  style { p { color: red } }\n}";
    assert_unexpected(Entry::Body, style, vec![style_not_last(style)]);
}

/// In a file each declaration's own body counts, with no page around it.
#[test]
fn a_head_or_a_style_in_a_files_other_declarations_is_an_error_at_its_word() {
    let head = "component Card() {\n  head { title: \"Card\" }\n  <p>Hi</p>\n}";
    let no_place = finding(head, "head", 0, S027::InAComponent {});
    assert_unexpected(Entry::File, head, vec![no_place]);
    let style = "function void paint() {\n  style { p { color: red } }\n}";
    assert_unexpected(Entry::File, style, vec![style_not_last(style)]);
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
            unexpected: vec![style_not_last(code)],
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
            unexpected: vec![style_not_last(code)],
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
            single_quotes(code, "'one'"),
            style_not_last(code),
            single_quotes(code, "'two'"),
        ],
    );
}
