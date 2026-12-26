//! A list of parameters that's never closed, after a type or in the middle of one. "One mistake gives
//! one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors), and these are
//! two: the parameter that's taken apart, and the bracket. "A declaration below an unfinished one is
//! kept whole" (Compiler → 10. The front end → The parser → Recovery).

use laros_diagnostics::messages::S021;
use laros_syntax::SyntaxNode;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, assert_tree, check, diag};

use super::apart;

#[test]
fn the_tree_of_a_component_with_no_close_after_its_props_type() {
    let input = concat!(
        "component Card({ title }: Array<{ a: string }> { <p>@{title}</p> }\n",
        "component Row({ title }: Array<{ a: string }>,\n",
        "  number n { <p>@{title}</p> }\n",
        "record R { string s }\n",
    );
    assert_tree("props_with_a_type_and_no_close", Entry::File, input);
}

#[test]
fn the_tree_of_a_component_whose_props_type_breaks_off_above_another() {
    let input = concat!(
        "component Card(\n  { title }: Props<{ title: string\n",
        "component B() { <p>a</p> }\n",
    );
    assert_tree("props_whose_type_breaks_off", Entry::File, input);
}

/// A `<` that's first on its line starts markup, and never what a type above it takes.
#[test]
fn markup_below_a_type_in_a_list_not_closed_stays() {
    let mut wrong = Vec::new();
    let types = ["Props", "a.Props", "A | Props", "typeof card", "Props[]"];
    let markup = [
        "<p>a</p>\n",
        "<Card a=\"b\" />\n",
        "<div>\n  <p>a</p>\n</div>\n",
    ];
    for ty in types {
        for below in markup {
            let alone = check(Entry::Body, below);
            assert_eq!(alone.diags, [], "{below:?}");
            let written = format!("{{ title }}: {ty}");
            let input = format!("f(\n  (number a,\n    {written}\n{below}");
            let checked = check(Entry::Body, &input);
            let open = |at: usize| {
                diag(
                    S021::BracketSomeLinesAbove {
                        open: "(",
                        close: ")",
                        line: "4",
                    },
                    at..at + 1,
                    "(",
                )
            };
            let expected = [open(1), open(5), apart(20, &written)];
            let last = |root: &SyntaxNode| root.last_child().map(|node| without_trivia(&node));
            if checked.diags != expected || last(&checked.root()) != last(&alone.root()) {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, types.len() * markup.len());
}
