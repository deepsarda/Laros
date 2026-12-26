//! An address on its own in a `style` block: there "only `http` and `https` start an address, since
//! `color://red` is a comment there", and the quick fix writes `url("…")` (Language specification → Lexical
//! structure → Comments, rule 4).

use laros_diagnostics::messages::S183;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag, mended_comment};

/// The error over `address`, which starts at `start`.
fn no_url(start: usize, address: &str) -> Diag {
    let right = format!("url(\"{address}\")");
    diag(S183::Address {}, start..start + address.len(), address).safe(&right)
}

/// A component whose `style` block holds `css`, with a declaration below it.
fn styled(css: &str) -> String {
    format!(
        "component C() {{\n  <p>x</p>\n  style {{\n    {css}\n    b {{ color: red; }}\n  }}\n}}\nrecord Below {{ string s }}\n"
    )
}

/// Rules with `§` where an image stands.
const RULES: [&str; 4] = [
    "p { background:§;color: red; }",
    "p {\n      background: §\n    }",
    "p { background: §, none; }",
    "p { background: image-set(§ 1x); }",
];

#[test]
fn an_address_in_a_rule_is_one_error_whose_fix_writes_url() {
    let mut wrong = Vec::new();
    let addresses = [
        "https://example.com//a_(b).png?c=%20#d",
        "http://localhost:3000/a.png",
    ];
    for rule in RULES {
        for address in addresses {
            let right = "url(https://example.com/a.png)";
            wrong.extend(differs(
                (Entry::File, &styled(rule)),
                address,
                right,
                |start| no_url(start, address),
            ));
        }
    }
    assert_none(&wrong, RULES.len() * addresses.len());
}

/// "`color://red` is a comment there", and so is any other name's `//`, and one with a space behind
/// it.
#[test]
fn a_comment_right_after_a_colon_in_a_rule_is_no_address() {
    for (before, comment, rewritten) in [
        ("color:", "//red;", "<!-- red; -->"),
        ("background: https:", "// a.png;", "<!-- a.png; -->"),
        (
            "background: ws:",
            "//example.com/a.png;",
            "<!-- example.com/a.png; -->",
        ),
    ] {
        let rule = |comment: &str| {
            styled(&format!(
                "p {{\n      {before}{comment}\n      top: 0;\n    }}"
            ))
        };
        let input = rule(comment);
        let expected = mended_comment(at(&input, comment, 0).start, comment, rewritten);
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [expected], "{input}");
        let meant = check(Entry::File, &rule(rewritten));
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&meant.root()),
            "{input}"
        );
    }
}

/// "A `//` inside a string, or inside a CSS `url(...)`, is part of it, not an error."
#[test]
fn an_address_in_url_a_string_or_a_comment_is_no_error() {
    for css in [
        "p { background: url(https://example.com/a.png); }",
        "p { background: url(\"https://example.com/a.png\"); }",
        "p::before { content: \"https://example.com/a\"; }",
        "a[href^=\"https://example.com/\"] { color: red; }",
        "<!-- https://example.com/a -->",
    ] {
        assert_eq!(check(Entry::File, &styled(css)).diags, [], "{css:?}");
    }
}

#[test]
fn the_tree_of_a_style_block_with_addresses() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    p { background: https://example.com/a_(b).png, none; color: red }\n",
        "    b { background: http://localhost:3000/c.png }\n",
        "  }\n",
        "}\n",
    );
    let expected = [
        "https://example.com/a_(b).png",
        "http://localhost:3000/c.png",
    ]
    .map(|address| no_url(at(input, address, 0).start, address));
    assert_parse("addresses_in_a_style_block", Entry::File, input, &expected);
}
