//! `@for` whose header lacks its parentheses. "The one `@` that's still an error is a keyword …
//! followed by whitespace and then something that isn't its construct, like `@if x {`: that's a
//! typo, not text, and the error says what was meant" (Language specification → Markup → Modes →
//! Back to code with @, rule 3). The keyword is then parsed as its construct, so nothing after it
//! is a second error, and its block and the text below stay.

use laros_diagnostics::{Arg, NoteId, messages::S025};
use laros_syntax::SyntaxKind;

use crate::around::around;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error of the first `@for` of `input`, which quotes it up to its `{` and writes `meant`.
fn no_parentheses(input: &str, quoted: &str, meant: &str) -> Diag {
    with_advice(input, quoted, NoteId::WriteIt.with([meant]))
}

/// The same with the advice `fix`.
fn with_advice(input: &str, quoted: &str, fix: Arg) -> Diag {
    diag(
        S025 {
            found: quoted,
            word: "a @for",
            missing: NoteId::ParensAroundHeader,
            fix,
            text: "@for",
            escaped: "\\@for",
        },
        at(input, "@for", 0),
        "@for",
    )
}

#[test]
fn a_for_without_parentheses_is_one_error() {
    let input = "<ul>@for x { <li>a</li> }</ul>";
    assert_parse(
        "markup_for_without_parentheses",
        Entry::Content,
        input,
        &[no_parentheses(
            input,
            "@for x {",
            "@for (Item item of x; key item.id) {",
        )],
    );
}

/// The fix writes what's there of `Type name of list; key …`, and a type and a key that suit the list's
/// name for each that isn't.
#[test]
fn a_for_without_parentheses_keeps_the_parts_of_its_header_in_the_fix() {
    for (name, input, quoted, meant) in [
        (
            "markup_for_without_parentheses_with_a_name_and_a_list",
            "<ul>@for x of names { <li>a</li> }</ul>",
            "@for x of names {",
            "@for (string x of names; key x) {",
        ),
        (
            "markup_for_without_parentheses_with_a_type_too",
            "<ul>@for string x of names { <li>a</li> }</ul>",
            "@for string x of names {",
            "@for (string x of names; key x) {",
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

/// Angular's word for the key, with the key in parentheses or not, is part of the one mistake.
#[test]
fn a_for_without_parentheses_and_with_track_for_its_key_is_one_error_that_writes_the_key() {
    let meant = "@for (Todo t of todos; key t.id) {";
    let place = |header: &str| format!("<ul>{header} <li>a</li> }}</ul>\n<p>c</p>");
    for key in ["track t.id", "track(t.id)", "track (t.id)"] {
        for item in ["t", "Todo t"] {
            let header = format!("@for {item} of todos; {key} {{");
            let input = place(&header);
            let checked = check(Entry::Content, &input);
            assert_eq!(
                checked.diags,
                [no_parentheses(&input, &header, meant)],
                "{input:?}"
            );
            assert_eq!(
                around(&checked.root(), &(4..4 + header.len())),
                around(
                    &check(Entry::Content, &place(meant)).root(),
                    &(4..4 + meant.len())
                ),
                "{input:?}"
            );
        }
    }
}

/// Two names are a list's index and item, or a map's key and value, and the fix has the loop of each.
#[test]
fn a_for_without_parentheses_over_two_names_has_the_loop_of_a_list_and_of_a_map() {
    let input = "<ul>@for a, b of names { <li>a</li> }</ul>";
    let quoted = "@for a, b of names {";
    let error = with_advice(
        input,
        quoted,
        NoteId::ReadByIndexOrByEntry.with([
            "@for (number i of List.range(0, names.length); key i) {",
            "names[i]",
            "@for (MapEntry<string, number> e of names.entries; key e.key) {",
        ]),
    );
    assert_parse(
        "markup_for_without_parentheses_with_two_names",
        Entry::Content,
        input,
        &[error],
    );
}

/// With no `of`, what stands there is the list. `as n` is how Svelte names the item, and `(n.id)`
/// its key, which tells that an item isn't a `string`.
#[test]
fn a_for_with_only_its_list_or_as_svelte_writes_it_is_one_error_and_keeps_its_block() {
    for (name, header, meant) in [
        (
            "markup_for_with_a_list_alone",
            "@for names {",
            "@for (string name of names; key name) {",
        ),
        (
            "markup_for_with_a_call_alone",
            "@for names.sorted() {",
            "@for (string name of names.sorted(); key name) {",
        ),
        (
            "markup_for_with_a_list_as_a_name",
            "@for names as n {",
            "@for (string n of names; key n) {",
        ),
        (
            "markup_for_with_a_list_as_a_name_and_a_key",
            "@for names as n (n.id) {",
            "@for (Item n of names; key n.id) {",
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
            "@for (string x of names; key x) {",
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
