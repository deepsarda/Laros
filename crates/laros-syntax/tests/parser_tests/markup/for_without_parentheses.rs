//! `@for` whose header lacks its parentheses. "The one `@` that's still an error is a keyword …
//! followed by whitespace and then something that isn't its construct, like `@if x {`: that's a
//! typo, not text, and the error says what was meant" (Language specification → Markup → Modes →
//! Back to code with @, rule 3). The keyword is then parsed as its construct, so nothing after it
//! is a second error, and its block and the text below stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The one error of the first `@for` of `input`, which quotes it up to its `{` and writes `meant`.
fn no_parentheses(input: &str, quoted: &str, meant: &str) -> Diag {
    diag(
        Code::S025,
        at(input, "@for", 0),
        "@for",
        &format!("`{quoted}` looks like a @for without the parentheses around its header"),
        &format!("Write `{meant}`. To show the text \"@for\", write `@@for`."),
    )
}

#[test]
fn a_for_without_parentheses_is_one_error() {
    let input = "<ul>@for x { <li>a</li> }</ul>";
    assert_parse(
        "markup_for_without_parentheses",
        Entry::Content,
        input,
        &[no_parentheses(input, "@for x {", "@for (… of x; key …) {")],
    );
}

/// The fix writes what's there of `Type name of list; key …`, and `…` for each part that isn't. Two
/// names can't both be the item's, so neither is written.
#[test]
fn a_for_without_parentheses_keeps_the_parts_of_its_header_in_the_fix() {
    for (name, input, quoted, meant) in [
        (
            "markup_for_without_parentheses_with_a_name_and_a_list",
            "<ul>@for x of names { <li>a</li> }</ul>",
            "@for x of names {",
            "@for (… x of names; key …) {",
        ),
        (
            "markup_for_without_parentheses_with_a_type_too",
            "<ul>@for string x of names { <li>a</li> }</ul>",
            "@for string x of names {",
            "@for (string x of names; key …) {",
        ),
        (
            "markup_for_without_parentheses_with_two_names",
            "<ul>@for a, b of names { <li>a</li> }</ul>",
            "@for a, b of names {",
            "@for (… of names; key …) {",
        ),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[no_parentheses(input, quoted, meant)],
        );
    }
}

/// With no `of`, what stands there is the list. `as n` is how Svelte names the item, and `(n.id)`
/// its key.
#[test]
fn a_for_with_only_its_list_or_as_svelte_writes_it_is_one_error_and_keeps_its_block() {
    for (name, header, meant) in [
        (
            "markup_for_with_a_list_alone",
            "@for names {",
            "@for (… of names; key …) {",
        ),
        (
            "markup_for_with_a_call_alone",
            "@for names.sorted() {",
            "@for (… of names.sorted(); key …) {",
        ),
        (
            "markup_for_with_a_list_as_a_name",
            "@for names as n {",
            "@for (… n of names; key …) {",
        ),
        (
            "markup_for_with_a_list_as_a_name_and_a_key",
            "@for names as n (n.id) {",
            "@for (… n of names; key …) {",
        ),
    ] {
        let input = format!("<ul>{header}\n  <li>a</li>\n}} b</ul>\n<p>c</p>");
        let checked = assert_parse(
            name,
            Entry::Content,
            &input,
            &[no_parentheses(&input, header, meant)],
        );
        assert_eq!(checked.count(SyntaxKind::MARKUP_FOR), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 3, "{input}");
    }
}

/// The `)` has no `(` of its own only because the header has none, so it's part of the one mistake.
#[test]
fn a_for_with_only_its_opening_parenthesis_missing_is_one_error_and_keeps_its_block() {
    for (name, header, meant) in [
        (
            "markup_for_with_no_opening_parenthesis",
            "@for x of names) {",
            "@for (… x of names; key …) {",
        ),
        (
            "markup_for_with_no_opening_parenthesis_and_a_key",
            "@for string x of names; key x) {",
            "@for (string x of names; key x) {",
        ),
    ] {
        let input = format!("<ul>{header}\n  <li>@{{x}}</li>\n}} b</ul>\n<p>c</p>");
        let checked = assert_parse(
            name,
            Entry::Content,
            &input,
            &[no_parentheses(&input, header, meant)],
        );
        assert_eq!(checked.count(SyntaxKind::MARKUP_FOR), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 3, "{input}");
    }
}
