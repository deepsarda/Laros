//! `load()?` with a `:` further on that belongs to something else, which looks like JavaScript's `a ? b : c`.
//! An older version told these programs that Laros has no `? :`.

use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, check};

/// The `:` is the one in the name of the element's attribute.
#[test]
fn a_call_behind_a_question_mark_goes_on_to_the_else_with_an_attribute_that_has_a_colon() {
    assert_parse(
        "call_behind_a_question_mark_above_an_attribute_with_a_colon",
        Entry::Body,
        "x = if (a) f()?(1) else <div style:--x=\"1\">a</div>\n",
        &[],
    );
}

/// The `:` is the one of the next field, and the line break before the `?` says nothing.
#[test]
fn a_question_mark_on_a_line_of_its_own_in_a_head_ends_the_field_above_the_next_one() {
    let head = |title: &str| {
        format!(
            "page P() {{\n  head {{\n    title: {title}\n    description: \"b\"\n  }}\n  <p>a</p>\n}}\n"
        )
    };
    let own_line = assert_parse(
        "question_mark_on_a_line_of_its_own_in_a_head",
        Entry::File,
        &head("load()\n      ?"),
        &[],
    );
    let at_the_end = check(Entry::File, &head("load()?"));
    assert_eq!(at_the_end.diags, []);
    assert_eq!(
        without_trivia(&own_line.root()),
        without_trivia(&at_the_end.root())
    );
}
