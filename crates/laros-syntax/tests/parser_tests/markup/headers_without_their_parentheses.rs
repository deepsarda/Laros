//! Each `@` keyword whose header lacks its parentheses. "A keyword … followed by whitespace and then
//! something that isn't its construct, like `@if x {`: that's a typo, not text, and the error says
//! what was meant" (Language specification → Markup → Modes → Back to code with @, rule 3). The one
//! error quotes the text from the `@` to the `{`, and its fix has the header as it's written there.

use laros_diagnostics::{Arg, NoteId, messages::S025};

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, at, check, diag};

/// The error at the `keyword`, which reads as "an @if", or as "a @match" and "a" each other one.
fn no_parentheses(
    input: &str,
    keyword: &str,
    header: &str,
    needs: impl Into<Arg>,
    written: &str,
) -> Diag {
    let article = if keyword == "@if" { "an" } else { "a" };
    diag(
        S025 {
            found: format!("{keyword} {header}{{"),
            word: format!("{article} {keyword}"),
            missing: needs,
            fix: NoteId::WriteIt.with([format!("{keyword} ({written}) {{")]),
            text: keyword,
            escaped: format!("\\{keyword}"),
        },
        at(input, keyword, 0),
        keyword,
    )
}

#[test]
fn a_header_without_its_parentheses_is_one_error_that_writes_it_with_them() {
    let parameters = Arg::from(NoteId::ParensAroundParameters);
    for (keyword, header, needs, written, block) in [
        (
            "@if",
            "a && b ",
            Arg::from(NoteId::ParensAroundCondition),
            "a && b",
            "{ <b>x</b> }",
        ),
        (
            "@if",
            "y ",
            Arg::from(NoteId::ParensAroundCondition),
            "y",
            "{ <b>x</b> }",
        ),
        // A character of four bytes, a long way behind the keyword.
        (
            "@if",
            "a == \"aaaaaaaaaaaaaaa😀\" ",
            Arg::from(NoteId::ParensAroundCondition),
            "a == \"aaaaaaaaaaaaaaa😀\"",
            "{ <b>x</b> }",
        ),
        (
            "@for",
            "Todo t of todos; key t.id ",
            Arg::from(NoteId::ParensAroundHeader),
            "Todo t of todos; key t.id",
            "{ <b>x</b> }",
        ),
        (
            "@match",
            "status ",
            Arg::from(NoteId::ParensAroundValue),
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
        NoteId::ParensAroundParameters,
        "failure, ctx",
    );
    assert_eq!(check(Entry::Content, input).diags, [error]);
}
