//! Which braces in a page's text show up on the page though nobody asked for them, worked out from the
//! tree and the text alone: "a brace on its own in text is an error", and "a `\` in front of an `@`, a `{`
//! or a `}` writes the sign itself" (Language specification → Markup → Back to code with @, rules 5 and 8).

use std::ops::Range;

use laros_syntax::{SyntaxElement, SyntaxKind as K, SyntaxNode, SyntaxToken};

use crate::invariants::errors_of;

/// The token of the first bare brace in the text of `content` itself, not of the elements in it. A brace is
/// text when it's behind a `\` of its own, or belongs to a `\@{`, which takes the `}` that closes it along.
pub(crate) fn bare_brace(content: &SyntaxNode) -> Option<SyntaxToken> {
    if is_script_or_style(content) {
        return None;
    }
    // The `\@{` that no `}` has closed yet.
    let mut open = 0_usize;
    let mut before = Before::Other;
    for part in content.children_with_tokens() {
        let Some(token) = part.into_token().filter(|it| it.kind() == K::MARKUP_TEXT) else {
            before = Before::Other;
            continue;
        };
        for sign in token.text().chars() {
            before = match (sign, before) {
                ('\\', Before::Backslash) => Before::Other,
                ('\\', _) => Before::Backslash,
                ('@', Before::Backslash) => Before::EscapedAt,
                ('{' | '}', Before::Backslash) => Before::Other,
                ('{', Before::EscapedAt) => {
                    open += 1;
                    Before::Other
                }
                ('}', _) if open > 0 => {
                    open -= 1;
                    Before::Other
                }
                ('{' | '}', _) => return Some(token),
                _ => Before::Other,
            };
        }
    }
    None
}

/// What stands straight before a sign, as far as it changes what the sign is.
#[derive(Clone, Copy)]
enum Before {
    /// A `\` that no other one has written: of a row of them, each two write one.
    Backslash,
    /// An `@` with such a `\` before it.
    EscapedAt,
    Other,
}

/// Whether `content` is that of a `<script>` or a `<style>`, whose text is no page text.
fn is_script_or_style(content: &SyntaxNode) -> bool {
    let element = content.parent();
    let start = element.and_then(|it| it.children().find(|it| it.kind() == K::START_TAG));
    start.is_some_and(|start| {
        start
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|it| it.kind() == K::TAG_NAME && matches!(it.text(), "script" | "style"))
    })
}

/// The range of the token with the first bare brace of the page `text`, by the tree alone, and whether
/// the page has an error.
fn read_bare_brace(text: &str) -> (Option<Range<usize>>, bool) {
    let (parsed, errors) = errors_of("content", text);
    let token = parsed.syntax().descendants().find_map(|it| bare_brace(&it));
    (token.map(|it| it.text_range().into()), !errors.is_empty())
}

#[test]
fn a_brace_that_is_written_to_be_seen_is_no_bare_one() {
    for text in [
        "a \\{ b \\} c",
        "\\{a\\}",
        "\\}\\{",
        // An odd row of `\`: each two write one, and the last is the brace's.
        "\\\\\\{ \\\\\\\\\\}",
        // A `\@{` takes its `}` along.
        "\\@{a}",
        "\\@{ a, b }",
        "\"quoted\"\\@{ a, b }",
        "\\\\\\@{a}",
        "\\@{",
        "\\@{}",
        "\\@{a \\@{b} c}",
        "\\@{a \\{b\\} c}",
        "\\@{a @{b} c}",
        "\\@{<b>x</b>}",
        "\\@{a <b>@{b}</b> <!-- } --> <i>\\@{c}</i> d}",
        "\\@{@if (a) { <b>c</b> }}",
        "@\\{a\\}",
        "\\@\\{a\\}",
        "\\@if (a) \\{ b \\}",
        // Braces of code.
        "@{a}",
        "\\\\@{a}",
        "@@{a}",
        "@{f({ a: 1 })}",
        "$@{a}",
        "@if (a) { <b>\\@{c}</b> }",
        "<style>p { color: red }</style><script>}</script>",
    ] {
        let text = format!("<p>{text}</p>\n");
        assert_eq!(read_bare_brace(&text), (None, false), "{text}");
    }
}

/// JavaScript's `${` starts a value too, with an error of its own at its sign (Lexical structure → Literals
/// → Strings, rule 2). So its braces are code's, and a second error would say to escape them.
#[test]
fn a_brace_of_a_value_with_javascripts_sign_is_no_bare_one() {
    for text in [
        "${a}",
        "$${a}",
        "\\${a}",
        "\\\\${a}",
        "a ${b.c} d",
        "${a} @{b}",
    ] {
        let text = format!("<p>{text}</p>\n");
        assert_eq!(read_bare_brace(&text), (None, true), "{text}");
    }
    let (token, _) = read_bare_brace("<p>${a}}</p>\n");
    assert_eq!(token, Some(7..8), "the `}}` behind it");
}

/// Each with a `§` before its first bare brace.
#[test]
fn a_brace_that_nothing_escapes_is_a_bare_one() {
    for marked in [
        "§{",
        "a §} b",
        "§{a}",
        // An even row of `\` writes itself, and leaves none for the brace.
        "\\\\§{",
        "\\\\§}",
        "\\\\\\\\§{a\\}",
        // Only what's straight before the brace counts.
        "\\ §{",
        "\\<!-- c -->§{",
        "\\@ §{a}",
        "\\@<!-- c -->§{a}",
        "\\@if (a) §{ b }",
        // The `\` is the `@`'s or the `{`'s alone.
        "\\{a§}",
        "\\@\\{a§}",
        // A `\@{` takes one `}` along, of its own element.
        "\\@{a}§}",
        "\\@{a §{b} c}",
        "\\@{a @{b}} §}",
        "\\@{<b>§}</b>}",
        "\\@{<b>x</b>}§}",
        "<b>\\@{a</b> §}",
        "<b>\\@{</b><i>§}</i>",
    ] {
        let brace = "<p>".len() + marked.find('§').expect("a bare brace");
        let text = format!("<p>{}</p>\n", marked.replace('§', ""));
        let (token, has_error) = read_bare_brace(&text);
        let holds = token.as_ref().is_some_and(|token| token.contains(&brace));
        assert!(holds, "{text} has its first bare brace in {token:?}");
        assert!(has_error, "{text} has no error");
    }
}
