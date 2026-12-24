//! `component Card() => <p>a</p>`, a component, a page or a layout with the body of a lambda, as
//! React's are written. Its `Body` stands in braces (Language specification → Declarations →
//! Components, pages and layouts), so it's the one error of a function with an arrow, which
//! writes the braces around the markup. The markup is the body in the tree.

use laros_syntax::SyntaxKind;

use super::functions_with_an_arrow_body::no_block;
use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check};

/// Texts with `§` for the declaration.
const PLACES: [&str; 4] = [
    "§\nnumber n = 1\n",
    "number n = 1\n§\nrecord Below { string s }\n",
    "export §\ncomponent Below() { <i>z</i> }\n",
    "record Above { string s }\n§",
];

const HEADERS: [&str; 5] = [
    "component Card()",
    "component Card(string title, number n = 1)",
    "page Home()",
    "page Home() requires Viewer",
    "layout Main(Markup children)",
];

const VALUES: [&str; 6] = [
    "<p>a</p>",
    "<p title=\"b: c\">a: @{b}</p>",
    "<Card a=@{b} />",
    "<img src=@{a} alt=\"b\">",
    "if (a) { <p>a</p> }",
    "Card(1)",
];

#[test]
fn a_component_with_an_arrow_and_markup_is_one_error_that_writes_braces_around_it() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for header in HEADERS {
            for value in VALUES {
                for sign in ["=>", "="] {
                    let body = format!("{sign} {value}");
                    let written = format!("{header} {body}");
                    let block = format!("{{ {value} }}");
                    let followed = format!("{header} {block}");
                    let slip = Slip {
                        written: &written,
                        shown: &block,
                        followed: &followed,
                    };
                    wrong.extend(misleads((Entry::File, text), slip, |start| {
                        no_block(start + header.len() + 1, &body, &block)
                    }));
                }
            }
        }
    }
    let all = PLACES.len() * HEADERS.len() * VALUES.len() * 2;
    assert_none(&wrong, all);
}

#[test]
fn an_arrow_before_a_components_braces_is_one_error_that_removes_it() {
    for header in HEADERS {
        for block in ["{ <p>a</p> }", "{\n  number m = 1\n  <p>@{m}</p>\n}"] {
            let input = format!("{header} => {block}\nnumber n = 1\n");
            let expected = Diag {
                fix: "Remove `=>`.".to_owned(),
                ..no_block(header.len() + 1, "=>", "")
            };
            assert_eq!(check(Entry::File, &input).diags, [expected], "{input:?}");
        }
    }
}

#[test]
fn the_tree_of_components_with_an_arrow_keeps_their_markup() {
    let input = concat!(
        "component Card(string title) => <p>@{title}</p>\n",
        "page Home() => <Card title=\"a\" />\n",
        "layout Main(Markup children) => {\n",
        "  <main>@{children}</main>\n",
        "}\n",
        "record R { string s }\n",
    );
    let error = |body: &str, block| no_block(at(input, body, 0).start, body, block);
    let arrow = at(input, "=> {", 0).start;
    let checked = assert_parse(
        "components_with_an_arrow_body",
        Entry::File,
        input,
        &[
            error("=> <p>@{title}</p>", "{ <p>@{title}</p> }"),
            error("=> <Card title=\"a\" />", "{ <Card title=\"a\" /> }"),
            Diag {
                fix: "Remove `=>`.".to_owned(),
                ..no_block(arrow, "=>", "")
            },
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 3);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}
