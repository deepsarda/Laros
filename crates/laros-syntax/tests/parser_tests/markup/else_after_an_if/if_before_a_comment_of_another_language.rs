//! An `else if` with a comment of another language between it and its parentheses.

use crate::reads_as::assert_reads_as;
use crate::{Entry, at, mended_comment};

/// The comment is the mistake where the parentheses stand behind it.
#[test]
fn a_comment_between_an_else_if_and_its_parentheses_is_the_one_error() {
    let input = "<div>@if (a) { <b>x</b> } else if /* late */ (c) { <b>y</b> }</div>\n";
    let meant = "<div>@if (a) { <b>x</b> } else if (c) { <b>y</b> }</div>\n";
    let comment = "/* late */";
    let expected = mended_comment(at(input, comment, 0).start, comment, "<!-- late -->");
    assert_reads_as(Entry::Content, input, meant, &[], &[expected]);
}
