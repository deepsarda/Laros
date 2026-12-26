//! Right after a complete tag, a `<` directly followed by a name starts another tag
//! (Language specification → Markup → Modes → Where a tag can start, rule 1): markup is never compared, so two
//! tags on one line are two statements, with the one error of two statements on a line.
//! Less-than still needs a space after it, or a value that isn't a tag on its left.

use laros_diagnostics::messages::S067;

use crate::{Entry, assert_errors, assert_parse, at, diag};

#[test]
fn two_tags_on_a_line_of_a_component_body_are_one_error_at_the_second() {
    let input = "component C() {\n  <h1>A</h1> <p>B</p>\n}\n";
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            diag(S067::TwoThings {}, at(input, "<p>B</p>", 0), "<p>B</p>")
                .not_safe_over(at(input, " ", 4), "\n  "),
        ],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ELEMENT), 2);
}

#[test]
fn two_tags_on_a_line_of_a_markup_block_are_one_error_at_the_second() {
    let input = "component C(boolean a) {\n  <ul>@if (a) { <li>1</li> <li>2</li> }</ul>\n}\n";
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            diag(S067::TwoThings {}, at(input, "<li>2</li>", 0), "<li>2</li>")
                .not_safe_over(at(input, " ", 8), "\n  "),
        ],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ELEMENT), 3);
}

#[test]
fn a_tag_after_a_tag_value_starts_another_statement() {
    let input = "Markup m = <a/> <b/>\n";
    let checked = assert_errors(
        Entry::Body,
        input,
        &[diag(S067::TwoThings {}, at(input, "<b/>", 0), "<b/>")
            .not_safe_over(at(input, " ", 3), "\n")],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ELEMENT), 2);
}

#[test]
fn a_less_than_with_a_space_after_it_compares() {
    let checked = assert_parse("tag_then_less_than", Entry::Body, "x = <a/> < b\n", &[]);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ELEMENT), 1);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::BIN_EXPR), 1);
}

#[test]
fn a_less_than_after_a_name_compares() {
    let checked = assert_parse("name_then_less_than_name", Entry::Body, "x = a <b\n", &[]);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ELEMENT), 0);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::BIN_EXPR), 1);
}
