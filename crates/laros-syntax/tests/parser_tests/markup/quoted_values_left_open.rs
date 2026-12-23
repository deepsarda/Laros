//! "One that's never closed is one error, and ends at its line" (Language specification → Markup →
//! Attributes). The next `"` in the file isn't its own when it "opens something else", and "what a
//! broken string swallowed ends at that line too, with no error of its own" (Compiler → 10. The
//! front end → The parser → Recovery, rule 3). So the lines below read as if the broken one weren't
//! there.

use laros_syntax::SyntaxKind;

use super::quoted_value_left_open;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, check};

/// Lines whose last value is left open, and which `"` of the line opens it.
const BROKEN: [(&str, usize); 13] = [
    ("<p class=\"a>x</p>", 0),
    ("<p class=\"a b\n", 0),
    ("<p class=\"", 0),
    ("<img src=\"/a.png>", 0),
    ("<Card label=\"a />", 0),
    ("<p id=\"b\" class=\"a>x</p>", 2),
    ("<p class=\"a @{b}>x</p>", 0),
    ("<p class=\"a @{f(\"c\")} d>x</p>", 0),
    ("<a href=\"/search?q=>x</a>", 0),
    // The next `"` on the line comes straight after a `=`, and a value after it.
    ("<p class=\"a id=\"b\">x</p>", 0),
    ("<p class=\"a @{f(\"c\")} id=\"b\">x</p>", 0),
    // A link's path starts with a `/`, and only `/>` ends a tag.
    ("<a class=\"a href=\"/about\">x</a>", 0),
    ("<a class=\"a href=\"/\">x</a>", 0),
];

/// Lines whose first `"`, if they have one, opens something: a later attribute's value, or a string
/// in code or in a hole.
const BELOW: [&str; 11] = [
    "<i>y</i>",
    "<i>y</i>\n",
    "<i id=\"b\">y</i>\n",
    "<i\n  id=\"b\"\n>y</i>\n<b>z</b>\n",
    "<i title=\"\">y</i>\n<b>z</b>\n",
    "<a href=\"/about\">y</a>\n",
    "<a href=\"/\">y</a>\n<b>z</b>\n",
    "<i>@{f(\"b\")}</i>\n",
    // A hole's code is no part of the text, so its strings end nothing, however they start.
    "<i>@{f(\" b\")}</i>\n<b>z</b>\n",
    "<i>say \"hi\" to all</i>\n",
    "@if (a) { <i id=\"b\">y</i> } else { \"c\" }\n",
];

#[test]
fn a_value_left_open_is_one_error_and_every_line_below_reads_as_it_does_alone() {
    let mut wrong = Vec::new();
    for (line, quote) in BROKEN {
        let line = line.trim_end();
        for below in BELOW {
            let alone = check(Entry::Content, below);
            assert_eq!(alone.diags, [], "{below:?}");
            let input = format!("{line}\n{below}");
            let checked = check(Entry::Content, &input);
            // The root's own line, and the nodes and texts below it.
            let meant = without_trivia(&alone.root());
            let first = checked
                .root()
                .first_child()
                .map(|node| node.text().to_string());
            if checked.diags != [quoted_value_left_open(&input, quote)]
                || first.as_deref() != Some(line)
                || !without_trivia(&checked.root()).ends_with(&meant[1..])
            {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    let all = BROKEN.len() * BELOW.len();
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The one error of `input`, whose first `"` opens the value.
fn assert_left_open(name: &str, entry: Entry, input: &str) -> crate::Checked {
    let expected: [Diag; 1] = [quoted_value_left_open(input, 0)];
    assert_parse(name, entry, input, &expected)
}

#[test]
fn a_value_left_open_above_a_later_attribute_ends_at_its_line() {
    let checked = assert_left_open(
        "a_value_left_open_above_a_later_attribute",
        Entry::File,
        concat!(
            "component C() {\n",
            "  <p class=\"a>x</p>\n",
            "  <p id=\"b\">y</p>\n",
            "}\n",
            "record Below { string s }\n",
        ),
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// A `"` before a link's path opens it: what ends a tag is `/>`, and a path starts with a `/` alone.
#[test]
fn a_value_left_open_before_a_links_path_is_one_error_at_its_own_quote() {
    assert_left_open(
        "a_value_left_open_above_a_links_path",
        Entry::Content,
        "<p class=\"a>x</p>\n<a href=\"/about\">y</a>\n<i>z</i>\n",
    );
    assert_left_open(
        "a_value_left_open_before_a_links_path",
        Entry::Content,
        "<a class=\"a href=\"/about\">y</a>\n<i>z</i>\n",
    );
}

#[test]
fn a_value_left_open_above_a_string_in_code_ends_at_its_line() {
    let checked = assert_left_open(
        "a_value_left_open_above_strings_in_code",
        Entry::File,
        concat!(
            "component C() {\n",
            "  <p class=\"a>x</p>\n",
            "  string s = \"\"\n",
            "  log.info(\"b\")\n",
            "  <p>y</p>\n",
            "}\n",
            "record Below { string s = \"c\" }\n",
        ),
    );
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

#[test]
fn a_value_left_open_above_the_strings_of_a_style_block_ends_at_its_line() {
    let checked = assert_left_open(
        "a_value_left_open_above_a_style_block",
        Entry::File,
        concat!(
            "component C() {\n",
            "  <p class=\"a>x</p>\n",
            "  style {\n",
            "    p::before { content: \"b\" }\n",
            "  }\n",
            "}\n",
            "record Below { string s }\n",
        ),
    );
    assert_eq!(checked.count(SyntaxKind::STYLE_BLOCK), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

#[test]
fn a_value_left_open_with_no_quote_after_it_ends_at_its_line() {
    assert_left_open(
        "a_value_left_open_with_no_quote_after_it",
        Entry::File,
        concat!(
            "component C() {\n",
            "  <p class=\"a>x</p>\n",
            "  <p>y</p>\n",
            "}\n",
            "record Below { string s }\n",
        ),
    );
}

/// The first value's `"` is the one to close, and the line below keeps its own.
#[test]
fn a_value_left_open_before_another_attribute_of_its_tag_is_one_error_at_its_quote() {
    assert_left_open(
        "a_value_left_open_before_another_attribute",
        Entry::Content,
        "<p class=\"a id=\"b\">y</p>\n<i>z</i>\n",
    );
    // On the line below it, the tag's own second attribute.
    assert_left_open(
        "a_value_left_open_above_another_attribute_of_its_tag",
        Entry::Content,
        "<p class=\"a\n  id=\"b\">y</p>\n<i>z</i>\n",
    );
}
