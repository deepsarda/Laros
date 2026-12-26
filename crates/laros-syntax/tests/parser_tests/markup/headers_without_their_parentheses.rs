//! Each `@` keyword whose header lacks its parentheses. "A keyword … followed by whitespace and then
//! something that isn't its construct, like `@if x {`: that's a typo, not text, and the error says
//! what was meant" (Language specification → Markup → Modes → Back to code with @, rule 3). The one
//! error is at the keyword, and its quick fix writes the parentheses around the header.

use super::without_parentheses;
use crate::Entry;
use crate::reads_as::assert_reads_as;

#[test]
fn a_header_without_its_parentheses_is_one_error_that_writes_them_around_it() {
    for (keyword, header, block) in [
        ("@if", "a && b", "{ <b>x</b> }"),
        ("@if", "y", "{ <b>x</b> }"),
        // A character of four bytes, a long way behind the keyword.
        ("@if", "a == \"aaaaaaaaaaaaaaa😀\"", "{ <b>x</b> }"),
        ("@match", "status", "{ _ => <b>x</b> }"),
        ("@catch", "err, ctx", "{ <b>x</b> }"),
    ] {
        let place = |construct: &str| format!("<Boundary>{construct}</Boundary>\n<p>c</p>\n");
        let input = place(&format!("{keyword} {header} {block}"));
        let error = without_parentheses(&input, keyword, header);
        let meant = place(&format!("{keyword} ({header}) {block}"));
        assert_reads_as(Entry::Content, &input, &meant, &[], &[error]);
    }
}
