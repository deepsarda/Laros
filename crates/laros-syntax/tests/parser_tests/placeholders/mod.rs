//! `...` and `…`, the placeholders that stand for code an example of the design document leaves
//! out (Compiler → The front end → The parser → Its method): "a test-only switch reads `...` and
//! `…` as a placeholder, wherever code can be left out", and "in every command, `...` in code is
//! a syntax error, as it isn't Laros".
//!
//! In the tree, a placeholder where a value goes is a `LITERAL_EXPR` holding it, and one in any
//! other item's place is a token of the list's own node.

mod left_out_items;
mod left_out_values;
mod spreads;
mod still_an_error;

use std::ops::Range;

use laros_diagnostics::Code;
use laros_syntax::{Parse, SyntaxKind};

use crate::{Diag, Entry, assert_parse, check, diag};

/// The two spellings of a placeholder.
const SPELLINGS: [&str; 2] = ["...", "…"];

/// What a command's parse says of a placeholder, by where it stands.
#[derive(Debug, Clone, Copy)]
enum InAFile {
    /// Where a value goes: it's read as one, and it isn't Laros.
    Value,
    /// Where another item goes: this item is expected, not a `...`.
    Expected(&'static str),
    /// At a file's top level.
    TopLevel,
}

impl InAFile {
    fn diag(self, at: Range<usize>, found: &str) -> Diag {
        match self {
            Self::Value => diag(
                Code::S068,
                at,
                found,
                "`...` isn't valid Laros code",
                "Replace `...` with real code or `todo()`.",
            ),
            Self::Expected(item) => diag(
                Code::S020,
                at,
                found,
                &format!("expected {item}, found `{found}`"),
                &format!("Add {item} here."),
            ),
            Self::TopLevel => diag(
                Code::S072,
                at,
                found,
                &format!(
                    "a file's top level holds declarations and setup statements, so `{found}` can't stand here"
                ),
                "Move it into the component or function that uses it.",
            ),
        }
    }
}

/// Every element of the tree in document order, by its depth, its kind and, for a token, its
/// text, with the two spellings of a placeholder read as one.
fn shape(parse: &Parse) -> Vec<(usize, SyntaxKind, String)> {
    parse
        .syntax()
        .descendants_with_tokens()
        .map(|element| {
            let depth = element
                .parent()
                .map_or(0, |parent| parent.ancestors().count());
            let text = match element.as_token() {
                Some(token) if token.kind() == SyntaxKind::PLACEHOLDER => "...".to_owned(),
                Some(token) => token.text().to_owned(),
                None => String::new(),
            };
            (depth, element.kind(), text)
        })
        .collect()
}

/// Asserts what each `...` of `input` is, in order, by what a file's parse says of it: the
/// complete list of the file's errors, one for each placeholder. As an example `input` has no
/// error, and its tree is the snapshot. Both hold with each `...` written `…`, which gives the
/// same tree.
fn assert_left_out(name: &str, input: &str, in_a_file: &[InAFile]) {
    let example = assert_parse(name, Entry::Example, input, &[]);
    for spelling in SPELLINGS {
        let input = input.replace("...", spelling);
        let found: Vec<Range<usize>> = input
            .match_indices(spelling)
            .map(|(start, text)| start..start + text.len())
            .collect();
        assert_eq!(found.len(), in_a_file.len(), "placeholders in {input:?}");

        let as_example = check(Entry::Example, &input);
        assert_eq!(as_example.diags, [], "diagnostics of the example {input:?}");
        assert_eq!(
            shape(&as_example.parse),
            shape(&example.parse),
            "the tree of {input:?}"
        );

        let expected: Vec<Diag> = found
            .into_iter()
            .zip(in_a_file)
            .map(|(at, place)| place.diag(at, spelling))
            .collect();
        assert_eq!(
            check(Entry::File, &input).diags,
            expected,
            "diagnostics of the file {input:?}"
        );
    }
}

/// The range of each `PLACEHOLDER` token, in order.
fn placeholders(parse: &Parse) -> Vec<Range<usize>> {
    parse
        .syntax()
        .descendants_with_tokens()
        .filter(|element| element.kind() == SyntaxKind::PLACEHOLDER)
        .map(|element| {
            let range = element.text_range();
            range.start().into()..range.end().into()
        })
        .collect()
}
