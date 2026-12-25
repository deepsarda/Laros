//! A body written as one value after a `=>` or a `=`, as C#, Dart and Kotlin write a function's:
//! `function number add(number a, number b) => a + b`. The value is read as the body, and the one
//! error writes the braces, and the `return`.

use laros_diagnostics::{NoteId, messages::S020};

use crate::SyntaxKind;
use crate::parser::decls::body::Body;
use crate::parser::decls::params::remove_it;
use crate::parser::decls::script_function::{UNTOLD, at_statement_below};
use crate::parser::foreign::{quote_line, written_in};
use crate::parser::stmt::StmtList;
use crate::parser::{Parser, expr, quoted, stmt, token};

/// The longest value a message copies, in bytes.
const LONGEST_COPY: usize = 40;

/// Whether what stands before a value that's a body is at the cursor.
pub(super) fn at_arrow(p: &mut Parser<'_>) -> bool {
    matches!(p.current(), SyntaxKind::FAT_ARROW | SyntaxKind::EQ)
}

/// Reads the `=>` or the `=` at the cursor and the value after it, which stands for `body`: what a
/// function `returns`, or else its one statement. Before braces, only the `=>` is extra.
pub(super) fn parse_value_as_body(p: &mut Parser<'_>, body: Body, returns: bool) {
    let arrow = p.current_range();
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    if p.at(SyntaxKind::L_BRACE) {
        let found = quoted(p.quote(arrow));
        let fix = remove_it(p, arrow);
        p.error_at(
            S020 {
                expected: token("{"),
                found,
                fix,
            },
            arrow,
        );
        body.in_braces(p);
        return;
    }
    let from = p.checkpoint();
    if !at_no_value(p) {
        let block = p.start();
        laros_base::maybe_grow(|| parse_value(p, body, returns));
        block.complete_unless_empty(p, SyntaxKind::BLOCK);
    }
    // What's wrong in the value has its own error, and this one is at the `=>` then.
    let value = p.span_since(from).filter(|_| !p.found_mistake_since(from));
    let whole = value.map_or(arrow, |value| arrow.cover(value));
    let written = value
        .map(|value| p.text()[value].trim_end_matches(';').trim_end())
        .filter(|value| value.len() <= LONGEST_COPY && !value.contains(['\n', '\r']))
        .unwrap_or(UNTOLD);
    let braces = if returns {
        format!("{{ return {written} }}")
    } else {
        format!("{{ {written} }}")
    };
    let found = quoted(quote_line(p, whole));
    let fix = written_in(NoteId::WriteType, braces);
    p.error_at(
        S020 {
            expected: token("{"),
            found,
            fix,
        },
        whole,
    );
}

/// Whether no value follows the `=>` before the cursor: its item ends, or another starts on the
/// line below.
fn at_no_value(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::EOF
            | SyntaxKind::SEMI
            | SyntaxKind::COMMA
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
    ) || at_statement_below(p)
}

fn parse_value(p: &mut Parser<'_>, body: Body, returns: bool) {
    if let Body::Ui(what) = body {
        stmt::parse_stmt_of_body(p, what);
    } else if returns {
        let statement = p.start();
        stmt::in_function(p, |p| expr::expect_stmt_value_after(p, "=>"));
        statement.complete_unless_empty(p, SyntaxKind::RETURN_STMT);
    } else {
        stmt::in_function(p, |p| stmt::parse_stmt(p, StmtList::Code));
    }
}
