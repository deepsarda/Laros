//! A mark is a comment of the example's tree, so a quote in a tag's text hides none, and a
//! construct left open that takes in the comment after it still carries its mark.

use laros_docs::Entry;

use crate::check::{ExampleCheck, check_example};
use crate::tests::{clean, example, finding, single_quotes};

#[test]
fn a_mark_after_a_lone_quote_in_a_tags_text_marks_its_line() {
    for quote in ["\"", "\"\"\"", "'", "`"] {
        let code = format!(
            "<p>A 5{quote} screen</p> <!-- error: no such tag -->\n\
             <p>And 6{quote}</p>\n\
             string s = 'one' <!-- syntax error: single quotes -->\n\
             number n = 1 <!-- warning: never read -->"
        );
        assert_eq!(
            check_example(&example(&code)),
            ExampleCheck {
                expected: 1,
                unchecked_marks: 2,
                ..clean(Entry::Body)
            },
            "{quote}"
        );
    }
}

/// The specification's own example of it stands under Language specification → Styles → Syntax,
/// where the `url(` runs to its line's end and takes the comment with it.
#[test]
fn a_mark_that_an_unclosed_url_swallows_marks_its_line() {
    let code = "\
style {
  .hero { background: url(bg.png; <!-- syntax error: the url( ends at this line's end -->
  }
  .logo { color: red }
}";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            expected: 1,
            ..clean(Entry::Body)
        }
    );
}

#[test]
fn a_mark_that_an_unclosed_string_swallows_marks_its_line() {
    let code = "string s = \"one <!-- syntax error: never closed -->\nstring t = \"two\"";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            expected: 1,
            ..clean(Entry::Body)
        }
    );
}

/// It's the string's text, which shows how a mark is written.
#[test]
fn a_mark_in_a_closed_string_or_a_tags_attribute_marks_nothing() {
    let code = "\
string s = \"number n = <!-- syntax error: x -->\"
string t = \"<!-- error: x --> and <!-- warning: x -->\"
<p title=\"<!-- syntax error: x -->\">Hi</p>";
    assert_eq!(check_example(&example(code)), clean(Entry::Body));
}

/// Only a `<!-- syntax error` can be swallowed by what's broken: the line of an `<!-- error` is
/// valid syntax.
#[test]
fn an_error_mark_in_a_string_left_open_marks_nothing() {
    let code = "string s = \"one <!-- error: never closed -->";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            unexpected: vec![finding(
                code,
                "S007",
                "\"",
                0,
                "this string isn't closed before the end of its line"
            )],
            ..clean(Entry::Body)
        }
    );
}

/// "**Exactly one** syntax error **on that line**": the first one meets the mark, and the other is
/// unexpected.
#[test]
fn a_second_syntax_error_on_a_marked_line_is_unexpected() {
    let code = "\
string s = 'one'
List<string> both = ['two', 'three'] <!-- syntax error: single quotes -->";
    let check = check_example(&example(code));
    assert_eq!(
        check,
        ExampleCheck {
            unexpected: vec![single_quotes(code, "'one'"), single_quotes(code, "'three'")],
            expected: 1,
            ..clean(Entry::Body)
        }
    );
    assert!(!check.passed());
}

/// What's marked is the line, so two marks of a kind on it are one.
#[test]
fn a_line_marked_twice_expects_one_error() {
    let code = "string s = 'one' <!-- syntax error: a --> <!-- syntax error: b -->";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            expected: 1,
            ..clean(Entry::Body)
        }
    );
    let code = "number n = 1 <!-- syntax error: a --> <!-- syntax error: b -->";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            unmet_marks: vec![1],
            ..clean(Entry::Body)
        }
    );
    let code = "number n = wrong <!-- error: a --> <!-- error: b -->";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            unchecked_marks: 1,
            ..clean(Entry::Body)
        }
    );
}

/// A mark stands for an error on its own line, and a comment that spans lines is on its first.
#[test]
fn a_mark_that_spans_lines_marks_the_line_it_starts_on() {
    let code = "string s = 'one' <!-- syntax error:\nsingle quotes -->\nstring t = 'two'";
    assert_eq!(
        check_example(&example(code)),
        ExampleCheck {
            unexpected: vec![finding(
                code,
                "S006",
                "'two'",
                0,
                "strings use double quotes, and 'two' uses single ones"
            )],
            expected: 1,
            ..clean(Entry::Body)
        }
    );
}
