//! `component Card() => <p>a</p>`, a component, a page or a layout with the body of a lambda, as
//! React's are written. Its `Body` stands in braces (Language specification → Declarations →
//! Components, pages and layouts), so it's the one error of a function with an arrow, which
//! writes the braces around the markup. The markup is the body in the tree.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_tree, at, check, diag};

const HEADERS: [&str; 5] = [
    "component Card()",
    "component Card(string title, number n = 1)",
    "page Home()",
    "page Home() requires Viewer",
    "layout Main(Markup children)",
];

#[test]
fn an_arrow_before_a_components_braces_is_one_error_that_removes_it() {
    for header in HEADERS {
        for block in ["{ <p>a</p> }", "{\n  number m = 1\n  <p>@{m}</p>\n}"] {
            let input = format!("{header} => {block}\nnumber n = 1\n");
            let expected = diag(
                S020::Leftover {
                    found: NoteId::Quoted.with(["=>"]),
                },
                at(&input, "=>", 0),
                "=>",
            )
            .not_safe_over(at(&input, " =>", 0), "");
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
    let checked = assert_tree("components_with_an_arrow_body", Entry::File, input);
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 3);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}
