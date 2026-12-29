//! Resilient event-driven recursive-descent parser for Laros
//! (Compiler → 10. The front end → The parser).
//!
//! Some modules for code that isn't right have names alike:
//!
//! - **`foreign`**: a type and a name written as in another language, wherever the two can stand.
//!   `foreign_…` in the other folders is one more form of other languages: a declaration, a function, an
//!   operator, an arm or an attribute.
//! - **`borrowed`**: a statement that only other languages have, like `try`.
//! - **`misread`**: what starts a statement in a body and is a variable of another language, like
//!   `let x = 3`, told from a value and from a line of text.
//! - **`misplaced`**: what Laros has, where it can't stand.
//! - **`misspelled`**: a keyword of Laros, spelled wrong.

// Matching a subset of the 200+ `SyntaxKind` variants with a `_ =>` fallback is
// inherent to recursive-descent token dispatch.
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "recursive-descent dispatch matches a few of the 200+ token kinds and falls back on the rest"
)]

mod ahead;
mod closes;
mod cursor;
mod decls;
mod event;
mod expr;
mod foreign;
mod green;
mod indent;
mod lines;
mod lookahead;
mod markup;
mod nesting;
mod parts;
mod recovery;
mod sharing;
mod skip;
mod stmt;
mod tag_starts;
mod type_scan;
mod unclosed;
mod unopened;
mod words;

use std::sync::Arc;

use laros_base::FilePath;
use laros_diagnostics::Diagnostic;

use crate::lexer::Mode;
use crate::parser::event::replay;
use crate::parser::indent::IndentRecovery;
use crate::tree::GreenRoot;
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

pub(crate) use ahead::is_left_open;
use cursor::CodeFrom;
pub(crate) use cursor::{
    Checkpoint, ClosingTags, CompletedMarker, HoleEnd, Marker, Missing, OuterEnd, Parser, note,
    quoted,
};
pub use decls::runs_on_a_server;
pub use markup::is_void_element;
pub(crate) use markup::{CATCH_NAMES, is_boundary, name_in_braces};
pub(crate) use nesting::{HeaderEnd, Nest};
pub(crate) use recovery::ListItemEnd;
pub use sharing::file_takes_export;

/// Maximum nesting depth of brackets, blocks, type arguments, elements, and holes
/// (Language specification → Lexical structure → Source text; Compiler → 10. The front end → The
/// parser → Recovery).
pub const MAX_NESTING_DEPTH: usize = 1_000;

/// Result of parsing a Laros source file (or snippet).
///
/// Cloning is cheap (the tree is shared), and the last clone to drop frees the tree
/// without recursion, however deep it is. Two parses are equal when their files, trees and
/// errors are, and comparing their trees walks them without recursion too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parse {
    file: FilePath,
    green: Arc<GreenRoot>,
    errors: Vec<Diagnostic>,
}

impl Parse {
    /// Creates a red [`SyntaxNode`] cursor at the root of the CST.
    #[must_use]
    pub fn syntax(&self) -> SyntaxNode {
        SyntaxNode::new_root(Arc::clone(&self.green))
    }

    /// The file parsed: where its errors are anchored.
    #[must_use]
    pub const fn file(&self) -> &FilePath {
        &self.file
    }

    /// Every lexical and syntax error found while parsing, each anchored at its text in
    /// [`Self::file`], in text order: by where it starts, then where it ends, then its code.
    #[must_use]
    pub fn errors(&self) -> &[Diagnostic] {
        &self.errors
    }

    /// Formats the **entire lossless syntax tree** deterministically (every node,
    /// token, trivia piece, error node, and exact byte range) for full-tree assertions.
    #[must_use]
    pub fn dump_tree(&self) -> String {
        let root = self.syntax();
        let mut out = String::new();
        dump_node(&root, &mut out);
        out
    }
}

fn dump_node(root: &SyntaxNode, out: &mut String) {
    use std::fmt::Write as _;

    let mut stack: Vec<(usize, SyntaxElement)> = vec![(0, SyntaxElement::Node(root.clone()))];

    while let Some((indent, elem)) = stack.pop() {
        for _ in 0..indent {
            out.push_str("  ");
        }
        match elem {
            SyntaxElement::Node(node) => {
                let range = node.text_range();
                let _ = writeln!(
                    out,
                    "{:?}@{}..{}",
                    node.kind(),
                    u32::from(range.start()),
                    u32::from(range.end())
                );
                let start_len = stack.len();
                for child in node.children_with_tokens() {
                    stack.push((indent + 1, child));
                }
                stack[start_len..].reverse();
            }
            SyntaxElement::Token(tok) => {
                let tr = tok.text_range();
                let _ = writeln!(
                    out,
                    "{:?}@{}..{} {:?}",
                    tok.kind(),
                    u32::from(tr.start()),
                    u32::from(tr.end()),
                    tok.text()
                );
            }
        }
    }
}

/// Parses `text`, the complete `.lr` source of `file`, into a lossless CST. Its errors are
/// anchored in `file`.
#[must_use]
pub fn parse_file(file: &FilePath, text: &str) -> Parse {
    parse_with_entry(file, text, false, decls::parse_source_file)
}

/// Test-only entry: parses `text`, a whole file an example shows, as [`parse_file`] does but
/// with `...`/`…` read as placeholders for the code it leaves out.
#[doc(hidden)]
#[must_use]
pub fn parse_example_file(file: &FilePath, text: &str) -> Parse {
    parse_with_entry(file, text, true, decls::parse_source_file)
}

/// Test-only entry: parses a body's statements with `...`/`…` placeholders enabled.
#[doc(hidden)]
#[must_use]
pub fn parse_body_snippet(file: &FilePath, text: &str) -> Parse {
    parse_with_entry(file, text, true, |p| {
        let m = p.start();
        stmt::parse_stmt_list(p, SyntaxKind::EOF, stmt::StmtList::Code);
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

/// Test-only entry: parses a `match`'s arms with `...`/`…` placeholders enabled.
#[doc(hidden)]
#[must_use]
pub fn parse_match_arms_snippet(file: &FilePath, text: &str) -> Parse {
    parse_with_entry(file, text, true, |p| {
        let m = p.start();
        expr::parse_match_arm_list(p, SyntaxKind::EOF);
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

/// Test-only entry: parses markup content with `...`/`…` placeholders enabled.
#[doc(hidden)]
#[must_use]
pub fn parse_content_snippet(file: &FilePath, text: &str) -> Parse {
    parse_with_entry(file, text, true, |p| {
        let m = p.start();
        p.switch_mode(Mode::Content);
        markup::parse_content_until(p, None);
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

/// Test-only entry: parses `config { ... }` entries with `...`/`…` placeholders enabled.
#[doc(hidden)]
#[must_use]
pub fn parse_config_snippet(file: &FilePath, text: &str) -> Parse {
    parse_with_entry(file, text, true, |p| {
        let m = p.start();
        decls::parse_config_entries(p, SyntaxKind::EOF);
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

fn parse_with_entry(
    file: &FilePath,
    text: &str,
    allow_placeholders: bool,
    entry: impl Fn(&mut Parser<'_>),
) -> Parse {
    let mut first = Parser::new(file, text, allow_placeholders, None);
    entry(&mut first);

    // Indentation, as a hint, on a second parse (Compiler → 10. The front end → The parser →
    // Recovery, rule 4): only when the first parse left something unclosed.
    let finished = if let Some(suspects) = first.second_pass_suspects() {
        let plan = IndentRecovery { suspects };
        let mut second = Parser::new(file, text, allow_placeholders, Some(plan));
        entry(&mut second);
        second
    } else {
        first
    };

    let (events, errors) = finished.finish();
    let green = Arc::new(GreenRoot::new(replay(text, events)));
    Parse {
        file: file.clone(),
        green,
        errors,
    }
}
