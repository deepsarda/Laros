//! Correct pages with braces, or with the words `if`, `for` and `match`: "for a brace that's meant to
//! be seen, write `\{` or `\}`. Any other `\` is text" (Language specification → Markup → Text,
//! rule 1). Each has no error, and shows what's written beside it here.

use laros_syntax::ast::TextPiece;
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::PLACES;
use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

/// Asserts that the first of each pair has no error in any place where a page shows text, and that
/// its element shows the second there: `•` stands for an insertion, a block or a tag.
#[track_caller]
fn assert_shows(rows: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (entry, page) in PLACES {
        for (text, shown) in rows {
            let input = page.replace('§', text);
            let checked = check(entry, &input);
            let shows = shown_by_the_element_at(&checked.root(), page.find('§').expect("a place"));
            if !checked.diags.is_empty() || !shows.contains(shown) {
                wrong.push(format!(
                    "{input:?} shows {shows:?}, not {shown:?}\n  {:?}",
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

/// What the innermost element around byte `at` shows.
fn shown_by_the_element_at(root: &SyntaxNode, at: usize) -> String {
    let element = root
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::ELEMENT)
        .filter(|node| {
            let range = node.text_range();
            usize::from(range.start()) < at && at < usize::from(range.end())
        })
        .last()
        .expect("an element around the text");
    let mut parts = element.children();
    let content = parts.find(|node| node.kind() == SyntaxKind::CONTENT);
    let Some(content) = content else {
        return String::new();
    };
    content
        .children_with_tokens()
        .filter_map(|element| match element.into_token() {
            None => Some("•".to_owned()),
            Some(token) => TextPiece::cast(token).map(|piece| piece.value().to_owned()),
        })
        .collect()
}

#[test]
fn a_brace_behind_a_backslash_shows_as_a_brace() {
    assert_shows(&[
        ("\\{", "{"),
        ("\\}", "}"),
        ("\\{name\\}", "{name}"),
        ("a \\{ b \\} c", "a { b } c"),
        ("\\{\\}", "{}"),
        ("\\{\\{ name \\}\\}", "{{ name }}"),
        ("\\}\\{", "}{"),
        ("$\\{name\\}", "${name}"),
        ("\\{ \"a\": 1 \\}", "{ \"a\": 1 }"),
        ("\\{\n  a\n\\}", "{\n  a\n}"),
        ("C:\\{user\\}", "C:{user}"),
        ("\\{/* a */\\}", "{/* a */}"),
        ("\\{#if a\\}", "{#if a}"),
    ]);
}

#[test]
fn any_other_backslash_shows_as_itself() {
    assert_shows(&[
        ("a \\ b", "a \\ b"),
        ("\\n and \\t", "\\n and \\t"),
        ("C:\\dir\\file", "C:\\dir\\file"),
        ("\\", "\\"),
        ("\\\\", "\\\\"),
        ("\\\"a\\\"", "\\\"a\\\""),
        // Before a brace, the last `\` is that brace's, and the two in front of it write one.
        ("\\\\\\{", "\\{"),
        ("\\\\\\}", "\\}"),
        ("C:\\dir\\\\\\{user\\}", "C:\\dir\\{user}"),
    ]);
}

#[test]
fn insertions_beside_text_and_real_braces_are_no_bare_braces() {
    assert_shows(&[
        ("@{name}", "•"),
        ("Hi @{name}!", "Hi •!"),
        ("@{first}@{last}", "••"),
        ("\\{@{name}\\}", "{•}"),
        ("$@{price}", "$•"),
        ("\\@{name}", "@{name}"),
        ("\\\\@{name}", "\\•"),
        ("@@{name}", "@•"),
        ("@@\\{name\\}", "@@{name}"),
        ("@\\{name\\}", "@{name}"),
        ("@\\{", "@{"),
        ("@@\\{", "@@{"),
        ("deep@d.io \\{a\\}", "deep@d.io {a}"),
    ]);
}

/// The braces in an insertion are code's.
#[test]
fn braces_of_code_in_an_insertion_are_no_bare_braces() {
    assert_shows(&[
        ("@{\"{name}\"}", "•"),
        ("@{\"}\"} and @{\"{\"}", "• and •"),
        ("@{\"@{name}\"}", "•"),
        ("@{\"\"\"\nfunction f() { return { a: 1 } }\n\"\"\"}", "•"),
        ("@{count({ a: 1 })}", "•"),
        ("@{xs.map((string x) => { return x })}", "•"),
        ("@{if (a) \"{\" else \"}\"}", "•"),
        ("@{() => <b>\\{@{x}\\}</b>}", "•"),
        ("<button on:click=@{() => { save() }}>a</button>", "•"),
    ]);
}

#[test]
fn text_right_behind_a_blocks_brace_shows() {
    assert_shows(&[
        ("@if (a) { <b>x</b> }, and more", "•, and more"),
        ("@if (a) { <b>x</b> }more", "•more"),
        ("@if (a) { <b>x</b> }\\}", "•}"),
        ("@if (a) { <b>x</b> } else { <b>y</b> }.", "•."),
        ("@if (a) { <b>x</b> } if so", "• if so"),
        ("(@for (string x of xs; key x) { <b>@{x}</b> })", "(•)"),
        ("@match (s) { A => <b>x</b>; _ => <b>y</b> }!", "•!"),
    ]);
}

#[test]
fn a_brace_in_a_comment_shows_nothing() {
    assert_shows(&[
        ("<!-- { -->a", "a"),
        ("a<!-- {name} -->b", "ab"),
        ("a<!-- } --> b", "a b"),
        ("<!-- if (a) { b } -->a", "a"),
        ("@{a <!-- } --> }", "•"),
    ]);
}

/// `if`, `for`, `else` and `match` are English words too. Without parentheses and a `{` behind them,
/// they show as they're written.
#[test]
fn the_words_of_blocks_in_a_sentence_show_as_themselves() {
    for text in [
        "if you like it, tell a friend",
        "for a while it was quiet",
        "match the two, or else",
        "if",
        "for",
        "else",
        "match",
        "if (and only if) it rains",
        "for (nearly) everybody",
        "match (the last one)",
        "if (late) hurry",
        "if (late)",
        "for (a) and match (b), else (c)",
        "if you like it,\nfor (a while),\nmatch it",
        "what if (a)?",
        // Over two lines, as in the code of the blocks, but with no `{` behind.
        "if (late)\nhurry",
        "if (you like it, or\n  only a bit) tell a friend",
        "for (a while\nor two)\nit was quiet",
        "match (the last\none)\n",
    ] {
        assert_shows(&[(text, text)]);
    }
    assert_shows(&[
        ("if (late) \\{ hurry \\}", "if (late) { hurry }"),
        ("if (late)\n\\{ hurry \\}", "if (late)\n{ hurry }"),
        (
            "if (late ||\n  early) \\{ hurry \\}",
            "if (late ||\n  early) { hurry }",
        ),
        ("if (late) @{hurry}", "if (late) •"),
        ("if (late)\n@{hurry}", "if (late)\n•"),
        ("if (late) <b>hurry</b>", "if (late) •"),
        ("for (@{a}) and more", "for (•) and more"),
    ]);
}

/// "Text inside a tag is plain text": a `style` block isn't text, and neither is a file's code.
#[test]
fn braces_outside_a_tags_text_are_codes_own() {
    for input in [
        "component C() {\n  <p>a</p>\n  style {\n    p { color: red }\n    @media (width > 1px) { p { margin: 0 } }\n  }\n}\n",
        "component C() {\n  if (a) { <p>b</p> } else { <p>c</p> }\n  for (string x of xs; key x) { <p>d</p> }\n}\n",
        "component C(Map<string, number> m = { \"a\": 1 }) {\n  function void f() { g({ a: 1 }) }\n  <p>a</p>\n}\n",
        "page P() {\n  head { title: \"{a}\" }\n  <p>a</p>\n}\n",
        "component C() {\n  <ul>\n    @for (string x of xs; key x) {\n      if (x == \"\") { continue }\n      <li>@{x}</li>\n    }\n  </ul>\n}\n",
    ] {
        assert_eq!(check(Entry::File, input).diags, [], "{input}");
    }
}

/// A `<style>` or a `<script>` in markup is a mistake of its own (rule 8 of the chapter), which type
/// checking tells. So its braces aren't the mistake, but those of the text beside it still are.
#[test]
fn braces_in_a_style_or_a_script_are_its_own() {
    let mut wrong = Vec::new();
    for own in [
        "<style>p { color: red }</style>",
        "<style>{</style>",
        "<script>if (a) { b() }</script>",
        "<script>}</script>",
    ] {
        for (entry, page) in PLACES {
            let input = page.replace('§', own);
            let found = check(entry, &input).diags;
            if !found.is_empty() {
                wrong.push(format!("{input:?}: {found:?}"));
            }
            let input = page.replace('§', &format!("{own}{{a}}"));
            let found = check(entry, &input).diags;
            if found.len() != 1 || found[0].text != "{a}" {
                wrong.push(format!("{input:?}: {found:?}"));
            }
        }
    }
    assert_none(&wrong, 2 * 4 * PLACES.len());
}

#[test]
fn the_tree_of_escaped_braces_and_other_backslashes() {
    assert_parse(
        "escaped_braces_in_text",
        Entry::Content,
        concat!(
            "<p title=\"\\{a\\} {b\">\\{@{a}\\} \\n \\\\\\{\n  C:\\dir\\ @@\\{</p>\n",
            "<ul>@if (b) { <li>\\}</li> }\\} if (c) \\{ d \\}</ul>\n",
        ),
        &[],
    );
}
