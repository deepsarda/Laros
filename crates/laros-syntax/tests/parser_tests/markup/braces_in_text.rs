//! "Braces are ordinary text: `{name}` shows as it's written, and a value goes in `@{name}`"
//! (Language specification → Markup → Text, rule 1). So a brace between tags opens and closes
//! nothing, alone or in a pair, and the block around its element ends at its own `}`.

use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, check};

#[test]
fn braces_between_tags_are_the_text_they_are_written_as() {
    for text in [
        "{a}",
        "}",
        "{",
        "a } b",
        "a { b",
        "}{",
        "{{ a.b }}",
        "{ \"a\": 1 }",
        "${a} #{b} {a, b}",
        "{a.map((b) => b)}",
    ] {
        for (entry, around) in [
            (Entry::Content, "<p>§</p>\n<i>z</i>\n"),
            (
                Entry::File,
                "component C(boolean c) {\n  if (c) { <p>§</p> }\n  <i>z</i>\n}\nrecord Below { string s }\n",
            ),
            (
                Entry::File,
                "component C(boolean c) {\n  <div>@if (c) { <p>§</p> }</div>\n}\nrecord Below { string s }\n",
            ),
        ] {
            let input = around.replace('§', text);
            let checked = check(entry, &input);
            assert_eq!(checked.diags, [], "{input:?}");
            let paragraph = checked
                .root()
                .descendants()
                .filter(|node| node.kind() == SyntaxKind::CONTENT)
                .find(|content| content.text() == text)
                .unwrap_or_else(|| panic!("no element of {input:?} holds {text:?}"));
            // One text, and no insertion.
            assert_eq!(paragraph.children().count(), 0, "{input:?}");
            let kinds: Vec<SyntaxKind> = paragraph
                .children_with_tokens()
                .map(|element| element.kind())
                .collect();
            assert_eq!(kinds, [SyntaxKind::MARKUP_TEXT], "{input:?}");
        }
    }
}

#[test]
fn the_tree_of_braces_beside_an_insertion_and_in_a_block() {
    assert_parse(
        "braces_in_text",
        Entry::File,
        concat!(
            "component C(string a, boolean b) {\n",
            "  <p>{a} is @{a}, and } or { alone is text</p>\n",
            "  <ul>\n",
            "    @if (b) {\n",
            "      <li>}</li>\n",
            "    } else {\n",
            "      <li>{</li>\n",
            "    }\n",
            "  </ul>\n",
            "}\n",
            "record Below { string s }\n",
        ),
        &[],
    );
}
