//! A body written as one value after a `=>` or a `=`, as C#, Dart and Kotlin write a function's:
//! `function number add(number a, number b) => a + b`. The value is read as the body, and the quick fix
//! writes the braces around it, with the `return`.

use laros_base::TextRange;
use laros_diagnostics::messages::S196;

use crate::SyntaxKind;
use crate::parser::decls::at_declaration;
use crate::parser::decls::body::Body;
use crate::parser::stmt::StmtList;
use crate::parser::{Parser, expr, stmt};

/// Whether what stands before a value that's a body is at the cursor.
pub(super) fn at_arrow(p: &mut Parser<'_>) -> bool {
    matches!(p.current(), SyntaxKind::FAT_ARROW | SyntaxKind::EQ)
}

/// Reads the `=>` or the `=` at the cursor and the value after it, which stands for the `body` of what the
/// word at `kind` declares: what a function `returns`, or else its one statement. Before braces, only the
/// `=>` is extra.
pub(super) fn parse_value_as_body(p: &mut Parser<'_>, kind: TextRange, body: Body, returns: bool) {
    let sign = p.current_range();
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    if p.at(SyntaxKind::L_BRACE) {
        p.error_leftover_to_remove(sign);
        body.in_braces(p);
        return;
    }
    let from = p.checkpoint();
    if !at_no_value(p) {
        let block = p.start();
        laros_base::maybe_grow(|| parse_value(p, body, returns));
        block.complete_unless_empty(p, SyntaxKind::BLOCK);
    }
    let kind = &p.text()[kind];
    let example = match body {
        Body::Ui(_) => format!("{kind} Card() {{ <p>Hello</p> }}"),
        _ => "function number twice(number n) { return n * 2 }".to_owned(),
    };
    let message = S196::BodyBehindASign {
        kind,
        sign: p.quote(sign),
        example,
    };
    // What's wrong in the value has its own error, and this one is at the sign then.
    let Some(value) = p.span_since(from).filter(|_| !p.found_mistake_since(from)) else {
        p.error_at(message, sign);
        return;
    };
    let whole = sign.cover(value);
    let gap = TextRange::new(sign.end(), value.start());
    if !p.text()[gap].trim().is_empty() {
        p.error_at(message, whole); // a comment, which the quick fix would take out
        return;
    }
    let open = if returns { "{ return " } else { "{ " };
    let changes = [
        (sign.cover(gap), open.to_owned()),
        (TextRange::empty(value.end()), " }".to_owned()),
    ];
    p.error_with_changes(message, whole, changes);
}

/// Whether no value follows the `=>` before the cursor: its item ends, or another starts on the
/// line below.
pub(super) fn at_no_value(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::EOF
            | SyntaxKind::SEMI
            | SyntaxKind::COMMA
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
    ) || (p.current_break_before()
        && !stmt::at_assignment(p)
        && (at_declaration(p) || stmt::starts_statement_only(p)))
}

fn parse_value(p: &mut Parser<'_>, body: Body, returns: bool) {
    if let Body::Ui(what) = body {
        stmt::parse_stmt_of_body(p, what);
    } else if returns {
        let statement = p.start();
        stmt::in_function(p, |p| {
            p.returns_a_value = true;
            expr::expect_stmt_value_after(p, "=>")
        });
        statement.complete_unless_empty(p, SyntaxKind::RETURN_STMT);
    } else {
        stmt::in_function(p, |p| stmt::parse_stmt(p, StmtList::Code));
    }
}
