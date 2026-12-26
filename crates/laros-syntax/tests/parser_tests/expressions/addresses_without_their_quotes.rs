//! An address without its quotes isn't a comment: "a name with `://` right after it, and neither a
//! space nor the line's end behind that, like `https://example.com/a`. The whole address is one
//! error, and its value is the text as it's written" (Language specification → Lexical structure →
//! Comments, rule 4).

use laros_diagnostics::messages::S183;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, check, diag};

/// The error over `address`, which starts at `start`. The quick fix writes its quotes.
fn no_quotes(start: usize, address: &str) -> Diag {
    let right = format!("\"{}\"", address.replace("${", "@{"));
    diag(S183::Address {}, start..start + address.len(), address).safe(&right)
}

/// Texts with `§` where a text stands, each with something else behind it that ends the address: a space, a
/// line's end, a quote, a `<`, a `,`, a `;`, a bracket that it didn't open, or a `:` at its end.
const PLACES: [(Entry, &str); 14] = [
    (Entry::Body, "string c = §\nz = 1\n"),
    (Entry::Body, "x = § + c\r\nz = 1\r\n"),
    (Entry::File, "number z = 1\nstring c = §"),
    (Entry::Body, "x = [§, c]\nz = 1\n"),
    (Entry::Body, "f(c:§); g()\nz = 1\n"),
    (Entry::Body, "x = §; z = 1\n"),
    (Entry::Body, "if (c == §) { d() }\nz = 1\n"),
    (Entry::Body, "x = { §: 1 }\nz = 1\n"),
    (Entry::Body, "x = \"b @{§}\"\nz = 1\n"),
    (Entry::Body, "x = §<!-- b -->\nz = 1\n"),
    (Entry::MatchArms, "§ => 1\n_ => 2\n"),
    (Entry::Content, "<a href=@{§}>b</a>\n<i>z</i>\n"),
    (
        Entry::File,
        "component C(string s = §) {\n  <p>@{s}</p>\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::Config,
        "env { public string appUrl = § }\ntarget: Node()\n",
    ),
];

/// Addresses that close every bracket that they open. What would start a comment is part of them.
const ADDRESSES: [&str; 7] = [
    "https://example.com",
    "http://localhost:3000/a.b:c.d",
    "postgres://a@example.com:5432/b",
    "https://example.com/?a=1&b=%20+c#d!e",
    "https://example.com//a/*/b_(c)/{d}[]",
    "https://bücher.example/straße",
    "https://example.com/${b.c}/d?e=${f(1)}",
];

#[test]
fn an_address_is_one_error_and_ends_where_the_text_was_meant_to_end() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for address in ADDRESSES {
            wrong.extend(differs(place, address, "\"b\"", |start| {
                no_quotes(start, address)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * ADDRESSES.len());
}

/// "A `//` inside a string […] is part of it, not an error", and "in markup text, both are plain
/// text, as in HTML". A quoted attribute value is a string too.
#[test]
fn an_address_in_a_string_or_in_page_text_is_no_error() {
    for (entry, text) in [
        (Entry::Body, "x = \"https://example.com/a\"\n"),
        (
            Entry::Body,
            "x = \"see https://example.com/a // b /* c */ d\"\n",
        ),
        (Entry::Body, "x = \"https://example.com/@{b}/c\"\n"),
        (
            Entry::Body,
            "x = \"\"\"\n  https://example.com/a // b\n  \"\"\"\n",
        ),
        (Entry::Content, "<p>https://example.com/a</p>\n"),
        (
            Entry::Content,
            "<p>see https://example.com/a // b /* c */ d</p>\n",
        ),
        (
            Entry::Content,
            "<p>@{b} https://example.com/a, @{c}//d</p>\n",
        ),
        (Entry::Content, "@if (b) { <p>https://example.com/a</p> }\n"),
        (Entry::Content, "<a href=\"https://example.com/a\">b</a>\n"),
        (
            Entry::Content,
            "<a href=\"https://example.com/@{b}/c\">b</a>\n",
        ),
    ] {
        let checked = check(entry, text);
        assert_eq!(checked.diags, [], "{text:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{text:?}");
        let comments = checked
            .root()
            .descendants_with_tokens()
            .filter(|element| element.kind() == SyntaxKind::COMMENT)
            .count();
        assert_eq!(comments, 0, "{text:?}");
    }
}
