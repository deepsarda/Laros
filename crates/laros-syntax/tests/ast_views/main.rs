//! The hand-written typed views over the tree (`laros_syntax::ast`'s extensions), checked
//! against the spec's grammar and tables: each operator, modifier, literal, string value, clause,
//! timer, attribute name, piece of text, split of a declaration's types and part of a type's name
//! is what the source text means. Errors are asserted by code and range: their wording is checked
//! where the messages are.

mod clauses;
mod declarations;
mod imports;
mod literals;
mod markup;
mod operators;
mod precedence;
mod strings;
mod type_names;

use std::ops::Range;

use laros_base::FilePath;
use laros_diagnostics::{Anchor, Code};
use laros_syntax::Parse;
use laros_syntax::ast::AstNode;

/// Each error of `parse`, by code and range.
pub(crate) fn errors(parse: &Parse) -> Vec<(Code, Range<usize>)> {
    parse
        .errors()
        .iter()
        .map(|e| {
            let Anchor::Syntax { range, .. } = &e.anchor else {
                panic!("a syntax error with no syntax anchor: {e:?}");
            };
            (e.code(), range.start().into()..range.end().into())
        })
        .collect()
}

/// Where something is missing behind the `nth` occurrence of `needle` in `src`.
pub(crate) fn behind(src: &str, needle: &str, nth: usize) -> Range<usize> {
    let end = at(src, needle, nth).end;
    end..end
}

fn file() -> FilePath {
    FilePath::new("lib/a.lr").unwrap()
}

/// `text` parsed as a file.
pub(crate) fn parse_file(text: &str) -> Parse {
    laros_syntax::parse_file(&file(), text)
}

/// `text` parsed as a body's statements.
pub(crate) fn parse_body_snippet(text: &str) -> Parse {
    laros_syntax::parse_body_snippet(&file(), text)
}

/// Every `N` in `parse`'s tree, in preorder.
pub(crate) fn all<N: AstNode>(parse: &Parse) -> Vec<N> {
    parse.syntax().descendants().filter_map(N::cast).collect()
}

/// A body's statements, parsed with no error.
pub(crate) fn clean_body(src: &str) -> Parse {
    let parse = parse_body_snippet(src);
    assert_eq!(errors(&parse), [], "{src:?}");
    parse
}

/// A file, parsed with no error.
pub(crate) fn clean_file(src: &str) -> Parse {
    let parse = parse_file(src);
    assert_eq!(errors(&parse), [], "{src:?}");
    parse
}

/// A view's source text.
pub(crate) fn text(node: &impl AstNode) -> String {
    node.syntax().text().to_string()
}

/// The range of the `nth` occurrence of `needle` in `src`.
pub(crate) fn at(src: &str, needle: &str, nth: usize) -> Range<usize> {
    let start = src
        .match_indices(needle)
        .nth(nth)
        .unwrap_or_else(|| panic!("`{needle}` #{nth} not in {src:?}"))
        .0;
    start..start + needle.len()
}
