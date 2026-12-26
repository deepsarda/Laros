//! Puts a mistake in many places of valid code, and compares what stands around it with the tree of
//! the right text there: "a tree of the whole file, an error node where the text breaks off, and
//! everything around it intact" (Compiler → 10. The front end → The parser → Recovery).

use std::ops::Range;

use laros_syntax::{SyntaxElement, SyntaxNode};

use crate::{Diag, Entry, check};

/// Every node and token of the tree that isn't inside `hole`, one line each.
pub(crate) fn around(root: &SyntaxNode, hole: &Range<usize>) -> Vec<String> {
    root.descendants_with_tokens()
        .filter_map(|element| {
            let range = element.text_range();
            let inside =
                hole.start <= usize::from(range.start()) && usize::from(range.end()) <= hole.end;
            match element {
                _ if inside => None,
                SyntaxElement::Node(node) => {
                    let depth = node.ancestors().count();
                    Some(format!("{:depth$}{:?}", "", node.kind()))
                }
                SyntaxElement::Token(token) if token.kind().is_trivia() => None,
                SyntaxElement::Token(token) => {
                    let depth = token
                        .parent()
                        .map_or(0, |node| node.ancestors().count() + 1);
                    Some(format!("{:depth$}{:?}", "", token.text()))
                }
            }
        })
        .collect()
}

/// What's wrong with `wrong` in the `§` of `text`, if anything: its errors aren't `expected`, which
/// is given where `wrong` starts, or the tree around it isn't the tree around `right`, which is
/// valid there.
#[track_caller]
pub(crate) fn differs(
    (entry, text): (Entry, &str),
    wrong: &str,
    right: &str,
    expected: impl Fn(usize) -> Diag,
) -> Option<String> {
    differs_by((entry, text), wrong, right, |start| vec![expected(start)])
}

/// [`differs`], where `wrong` has an error on more than one line.
#[track_caller]
pub(crate) fn differs_by(
    (entry, text): (Entry, &str),
    wrong: &str,
    right: &str,
    expected: impl Fn(usize) -> Vec<Diag>,
) -> Option<String> {
    let start = text.find('§').expect("a place for the mistake");
    let input = text.replace('§', wrong);
    let checked = check(entry, &input);
    let meant = check(entry, &text.replace('§', right));
    assert_eq!(meant.diags, [], "{right:?} in {text:?}");
    let same = around(&checked.root(), &(start..start + wrong.len()))
        == around(&meant.root(), &(start..start + right.len()));
    if checked.diags == expected(start) && same {
        return None;
    }
    let tree = if same {
        ""
    } else {
        "\n  another tree around it"
    };
    Some(format!("{input:?}{tree}\n  {:?}", checked.diags))
}

/// Whether `code` is one node of the tree `root`, with nothing beside it that takes a part of it.
pub(crate) fn holds_whole(root: &SyntaxNode, code: &str) -> bool {
    root.descendants().any(|node| node.text() == code)
}

/// Asserts that none of `all` texts is `wrong`, and lists the ones that are.
#[track_caller]
pub(crate) fn assert_none(wrong: &[String], all: usize) {
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
