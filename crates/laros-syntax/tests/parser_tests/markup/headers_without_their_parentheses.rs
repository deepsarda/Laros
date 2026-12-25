//! Each `@` keyword whose header lacks its parentheses. "A keyword … followed by whitespace and then
//! something that isn't its construct, like `@if x {`: that's a typo, not text, and the error says
//! what was meant" (Language specification → Markup → Modes → Back to code with @, rule 3). The one
//! error quotes the text from the `@` to the `{`, and its fix has the header as it's written there.

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, at, check, diag};

/// The error at the `keyword`, which reads as "an @if", or as "a @match" and "a" each other one.
fn no_parentheses(input: &str, keyword: &str, header: &str, needs: &str, written: &str) -> Diag {
    let article = if keyword == "@if" { "an" } else { "a" };
    diag(
        Code::S025,
        at(input, keyword, 0),
        keyword,
        &format!(
            "`{keyword} {header}{{` looks like {article} {keyword} without the parentheses around {needs}"
        ),
        &format!(
            "Write `{keyword} ({written}) {{`. To show the text \"{keyword}\", write `\\{keyword}`."
        ),
    )
}

#[test]
fn a_header_without_its_parentheses_is_one_error_that_writes_it_with_them() {
    let condition = "its condition";
    let parameters = "its parameters";
    for (keyword, header, needs, written, block) in [
        ("@if", "a && b ", condition, "a && b", "{ <b>x</b> }"),
        ("@if", "y ", condition, "y", "{ <b>x</b> }"),
        // A character of four bytes, a long way behind the keyword.
        (
            "@if",
            "a == \"aaaaaaaaaaaaaaa😀\" ",
            condition,
            "a == \"aaaaaaaaaaaaaaa😀\"",
            "{ <b>x</b> }",
        ),
        (
            "@for",
            "Todo t of todos; key t.id ",
            "its header",
            "Todo t of todos; key t.id",
            "{ <b>x</b> }",
        ),
        (
            "@match",
            "status ",
            "its value",
            "status",
            "{ _ => <b>x</b> }",
        ),
        (
            "@catch",
            "err, ctx ",
            parameters,
            "err, ctx",
            "{ <b>x</b> }",
        ),
    ] {
        let place = |construct: &str| format!("<Boundary>{construct}</Boundary>\n<p>c</p>\n");
        let input = place(&format!("{keyword} {header}{block}"));
        let error = no_parentheses(&input, keyword, header, needs, written);
        let meant = place(&format!("{keyword} ({written}) {block}"));
        assert_reads_as(Entry::Content, &input, &meant, &[], &[error]);
    }
}

/// One name is the failure's, so the fix adds the context's.
#[test]
fn a_catch_without_its_parentheses_and_with_one_name_is_one_error_that_writes_both() {
    let input = "<Boundary>@catch failure { <b>x</b> }</Boundary>
<p>c</p>
";
    let error = no_parentheses(
        input,
        "@catch",
        "failure ",
        "its parameters",
        "failure, ctx",
    );
    assert_eq!(check(Entry::Content, input).diags, [error]);
}
