//! What holds for the tree and the errors of every text that a test reads.

use std::ops::Range;

use laros_diagnostics::{Change, Diagnostic, LineMap, Message, Place, one_per_line};
use laros_syntax::{Parse, SyntaxKind, SyntaxNode, validate};
use laros_test_support::{assert_lossless_round_trip, assert_span_in_bounds};

use crate::edits::assert_edits_mend;
use crate::{Diag, Entry, format_diags, long_quotes};

/// A parse with every invariant checked, and its complete diagnostic list: the parser's
/// errors, then the structural validator's.
pub(crate) struct Checked {
    pub(crate) parse: Parse,
    /// The errors that people see.
    pub(crate) diags: Vec<Diag>,
    /// What each of `diags` says.
    pub(crate) messages: Vec<Message>,
    /// Every error, those that another one on their line hides too.
    pub(crate) found: Vec<Diag>,
}

impl Checked {
    pub(crate) fn root(&self) -> SyntaxNode {
        self.parse.syntax()
    }

    /// The number of nodes of `kind` in the tree.
    pub(crate) fn count(&self, kind: SyntaxKind) -> usize {
        self.root()
            .descendants()
            .filter(|node| node.kind() == kind)
            .count()
    }
}

/// Parses `input` through `entry`, asserts every structural invariant, and that each edit that
/// `laros fix` makes on its own mends its error, and returns the complete diagnostic list.
pub(crate) fn check(entry: Entry, input: &str) -> Checked {
    let checked = check_as_written(entry, input);
    assert_edits_mend(entry, input, &checked.found);
    checked
}

/// [`check`], but for its edits.
pub(crate) fn check_as_written(entry: Entry, input: &str) -> Checked {
    let file = entry.path();
    let parse = entry.parse(&file, input);
    assert_eq!(parse.file(), &file);
    let root = parse.syntax();
    assert_eq!(usize::from(root.text_range().start()), 0);
    assert_eq!(usize::from(root.text_range().end()), input.len());
    assert_lossless_round_trip(input, &root.text().to_string());
    assert_tokens_cover_input(&root, input);
    assert_no_zero_width_nodes(&root);

    let mut errors: Vec<Diagnostic> = parse.errors().to_vec();
    errors.extend(validate(&file, &root));
    let found: Vec<Diag> = errors.iter().map(|e| to_diag(&parse, input, e)).collect();
    let shown = shown(input, errors);
    assert_eq!(
        shown.is_empty(),
        found.is_empty(),
        "{:?}",
        format_diags(&found)
    );
    let diags: Vec<Diag> = shown.iter().map(|e| to_diag(&parse, input, e)).collect();
    assert_no_error_node_is_silent(&root, &diags);
    let messages = shown.into_iter().map(|error| error.message).collect();
    Checked {
        parse,
        diags,
        messages,
        found,
    }
}

/// The errors of `input` that people see, of all that were `found` in it.
fn shown(input: &str, found: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let range = |error: &Diagnostic| error.anchor.direct_range();
    one_per_line(found, range, &LineMap::new(input))
}

/// An error as tests assert it, its quotes printed from the tree `parse`, as every printer does.
fn to_diag(parse: &Parse, input: &str, error: &Diagnostic) -> Diag {
    assert_eq!(error.anchor.file(), Some(parse.file()));
    let range = error
        .anchor
        .direct_range()
        .expect("a syntax error is anchored at its text");
    let (start, end) = (usize::from(range.start()), usize::from(range.end()));
    assert_span_in_bounds(input, start, end);
    long_quotes::assert_has_a_row(error.code(), error.message.args(), parse);
    let (written, over) = replacement(input, error).unzip();
    let is_safe = error.edit.as_ref().is_some_and(|edit| edit.safe);
    let (safe, not_safe) = if is_safe {
        (written, None)
    } else {
        (None, written)
    };
    Diag {
        code: error.code(),
        at: start..end,
        text: input[start..end].to_owned(),
        message: error.message.text(parse),
        fix: error.message.help(parse),
        safe,
        not_safe,
        over: over.filter(|over| *over != (start..end)),
    }
}

/// The text `laros fix` writes for an error, and the bytes it replaces, when it has an edit:
/// replacements in the error's file. Several of them, one behind another, are one from the first to the
/// last, with what stands between them as it was. A test has no way to expect any other edit, so none
/// goes unseen.
fn replacement(input: &str, error: &Diagnostic) -> Option<(String, Range<usize>)> {
    let edit = error.edit.as_ref()?;
    let mut whole: Option<(String, Range<usize>)> = None;
    for change in &edit.changes {
        let Change::Text {
            at,
            place: Place::Replace,
            text,
        } = change
        else {
            panic!("{:?}'s edit is no replacement: {change:?}", error.code())
        };
        assert_eq!(at.file(), error.anchor.file());
        let range = at.direct_range().expect("an edit's text");
        let (start, end) = (usize::from(range.start()), usize::from(range.end()));
        assert_span_in_bounds(input, start, end);
        whole = Some(match whole {
            None => (text.clone(), start..end),
            Some((written, over)) => {
                assert!(over.end <= start, "{:?}'s edits are in order", error.code());
                let between = &input[over.end..start];
                (format!("{written}{between}{text}"), over.start..end)
            }
        });
    }
    assert!(whole.is_some(), "{:?}'s edit changes nothing", error.code());
    whole
}

/// Asserts, in one pass with no recursion (so it runs on trees of any depth), that the tokens
/// cover the input end to end, and that no node but the root starts or ends with trivia
/// (Compiler → 10. The front end → The parser → Its method: trivia is written just before the
/// token it came with).
fn assert_tokens_cover_input(root: &SyntaxNode, input: &str) {
    let mut next = 0usize;
    for element in root.descendants_with_tokens() {
        let Some(token) = element.as_token() else {
            continue;
        };
        let range = token.text_range();
        assert_eq!(
            usize::from(range.start()),
            next,
            "token {:?}@{range:?} leaves a gap or overlaps the token before it",
            token.kind()
        );
        next = usize::from(range.end());
        assert_span_in_bounds(input, usize::from(range.start()), next);
        if !token.kind().is_trivia() {
            continue;
        }
        for (edge, is_edge) in [
            ("starts", token.prev_sibling_or_token().is_none()),
            ("ends", token.next_sibling_or_token().is_none()),
        ] {
            if let Some(parent) = token.parent()
                && is_edge
                && parent.parent().is_some()
            {
                panic!(
                    "inner node {:?}@{:?} {edge} with trivia {:?} {:?}",
                    parent.kind(),
                    parent.text_range(),
                    token.kind(),
                    token.text()
                );
            }
        }
    }
    assert_eq!(next, input.len(), "the tokens stop before the input's end");
}

/// Asserts, with no recursion, that no node but the root is empty, except the `CONTENT` of an
/// element with nothing between its tags. A piece that isn't written gets no node at all, as
/// the parser "writes no node for the right side" of `a +` (Compiler → 10. The front end →
/// The parser → Its method, its second failing case), so an empty node can only be a parser bug.
fn assert_no_zero_width_nodes(root: &SyntaxNode) {
    for node in root.descendants().skip(1) {
        assert!(
            !node.text_range().is_empty() || node.kind() == SyntaxKind::CONTENT,
            "node {:?}@{:?} is empty",
            node.kind(),
            node.text_range()
        );
    }
}

/// Asserts that a tree with an error node comes with an error: the parser "reports one error" where
/// it wraps what it can't use in an error node (Compiler → 10. The front end → The parser → Recovery,
/// rule 1), and a file with no error is compiled.
fn assert_no_error_node_is_silent(root: &SyntaxNode, diags: &[Diag]) {
    let is_error = |node: &SyntaxNode| node.kind() == SyntaxKind::ERROR;
    if diags.is_empty()
        && let Some(node) = root.descendants().find(is_error)
    {
        panic!(
            "no error for the error node {:?} at {:?} in {:?}",
            node.text().to_string(),
            node.text_range(),
            root.text().to_string()
        );
    }
}
