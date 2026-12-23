//! An address on its own in a `style` block: there "only `http` and `https` start an address, since
//! `color://red` is a comment there, and the advice is `url("…")`" (Language specification → Lexical
//! structure → Comments, rule 4).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `address`, which starts at `start`. "`laros fix` leaves it alone."
fn no_url(start: usize, address: &str) -> Diag {
    diag(
        Code::S183,
        start..start + address.len(),
        address,
        &format!("`{address}` is a text, and its quotes are missing"),
        &format!("Write url(\"{address}\")."),
    )
}

/// A component whose `style` block holds `css`, with a declaration below it.
fn styled(css: &str) -> String {
    format!(
        "component C() {{\n  <p>x</p>\n  style {{\n    {css}\n    b {{ color: red; }}\n  }}\n}}\nrecord Below {{ string s }}\n"
    )
}

/// Rules with `§` where an image stands.
const RULES: [&str; 9] = [
    "p { background: §; }",
    "p { background: §;color: red; }",
    "p { background: § }",
    "p {\n      background: §\n    }",
    "p { background: §, none; }",
    "p { background: § no-repeat; }",
    "p { background: image-set(§ 1x); }",
    "p { --a: §; }",
    "@media print { p { background: §; } }",
];

const ADDRESSES: [&str; 4] = [
    "https://example.com/a.png",
    "http://localhost:3000/a.png",
    "https://example.com/a_(b).png",
    "https://example.com//a?b=1&c=%20#d",
];

#[test]
fn an_address_in_a_rule_is_one_error_that_names_url() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for rule in RULES {
        for address in ADDRESSES {
            all += 1;
            let right = "url(https://example.com/a.png)";
            wrong.extend(differs(
                (Entry::File, &styled(rule)),
                address,
                right,
                |start| no_url(start, address),
            ));
        }
    }
    assert_none(&wrong, all);
}

/// "`color://red` is a comment there", and so is any other name's `//`, and one with a space behind
/// it: the error goes to the line's end, as every such comment's does.
#[test]
fn a_comment_right_after_a_colon_in_a_rule_is_no_address() {
    for (before, comment, rewritten) in [
        ("color:", "//red;", "<!-- red; -->"),
        ("color: ", "// red;", "<!-- red; -->"),
        (
            "background:",
            "// https://example.com/a.png;",
            "<!-- https://example.com/a.png; -->",
        ),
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
        let expected = diag(
            Code::S003,
            at(&input, comment, 0),
            comment,
            "`//` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
            "Put the text between <!-- and -->. `laros fix` does this.",
        )
        .safe(rewritten);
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

/// The name before the `://` is `https`, not the property's.
#[test]
fn an_address_right_after_a_propertys_colon_starts_behind_the_colon() {
    let address = "https://example.com/a.png";
    let input = styled("p { background:https://example.com/a.png; }");
    let expected = no_url(at(&input, address, 0).start, address);
    assert_eq!(check(Entry::File, &input).diags, [expected]);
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
