//! An `else if` with a comment of another language between it and its parentheses.

use laros_diagnostics::{NoteId, messages::S003};

use crate::reads_as::assert_reads_as;
use crate::{Entry, at, diag};

/// The comment is the mistake where the parentheses stand behind it.
#[test]
fn a_comment_between_an_else_if_and_its_parentheses_is_the_one_error() {
    let input = "<div>@if (a) { <b>x</b> } else if /* late */ (c) { <b>y</b> }</div>\n";
    let meant = "<div>@if (a) { <b>x</b> } else if (c) { <b>y</b> }</div>\n";
    let expected = diag(
        S003 {
            sign: "/*",
            fix: NoteId::PutInCommentMarks,
        },
        at(input, "/* late */", 0),
        "/* late */",
    )
    .safe("<!-- late -->");
    assert_reads_as(Entry::Content, input, meant, &[], &[expected]);
}
