//! Statements in braces where a value goes: `on:click=@{{ open = true }}` and `list.each({ save() })`
//! (`S197`). The braces there are a map's, so nothing in them can run. **A `:` in place of the `=` would
//! take the assignment away without a word**, so that's no advice there. What was meant is a function,
//! whose body is that block: `() => { open = true }` (Language specification → Expressions → Lambdas).
//!
//! Among statements the braces are what's too much (Language specification → Statements → Grammar).
//! Anywhere else, `x = { a = 1 }` may mean a field. No field starts with an `if` or a `return` or has a
//! `count++` for its value, so braces with one of those are a function's there too.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S197},
};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::statement_signs::{Runs, hold_statements, runs_at};
use crate::parser::{CompletedMarker, Parser, note, stmt, token};

/// Reads the braces at the cursor, if they hold statements: as a block, with one error. In the tree
/// it's a lambda's body where a value goes, so what it does is known, and else it stands in an error
/// node.
pub(super) fn parse_statements_in_braces(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if !p.at(SyntaxKind::L_BRACE) {
        return None;
    }
    let runs = runs_at(p);
    let open = p.current_range();
    let first = code_at(p, open.end().into());
    if !hold_statements(p, first, runs) {
        return None;
    }
    let from = p.checkpoint();
    let whole = p.start();
    let ctx = p.ctx().outside_condition().outside_statement();
    p.with_ctx(ctx, stmt::parse_block);
    let braces = p.span_since(from).unwrap_or(open);
    let kind = if runs == Runs::InPlace {
        let message = S020::WithAdvice {
            expected: NoteId::AStatement,
            found: token("{"),
            fix: note(NoteId::WriteWithoutTheBraces),
        };
        p.error_at(message, open);
        SyntaxKind::ERROR
    } else {
        p.error_with_wider_fix(S197::StatementsInBraces {}, braces, open, "() => {");
        SyntaxKind::LAMBDA_EXPR
    };
    Some(whole.complete(p, kind))
}
