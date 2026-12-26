//! A record whose fields stand in parentheses, as Java, C# and Kotlin write one:
//! `record Point(int x, int y)`.

use laros_diagnostics::messages::S194;

use crate::SyntaxKind;
use crate::parser::decls::items::parse_field;
use crate::parser::decls::lists::parse_fields;
use crate::parser::{Nest, Parser};

/// Reads the fields in the parentheses at the cursor, behind a record's name, where some stand there,
/// and returns whether they did. Its one error stands for how each is written.
pub(super) fn parse_fields_in_parens(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::L_PAREN) || p.current_break_before() {
        return false;
    }
    let from = p.checkpoint();
    let _ = p.nested(Nest::Paren, |p| {
        let open = p.start();
        p.bump(); // `(`
        open.complete(p, SyntaxKind::ERROR);
        parse_fields(p, SyntaxKind::R_PAREN, parse_field);
        let close = p.start();
        p.expect_close();
        close.complete_unless_empty(p, SyntaxKind::ERROR);
    });
    p.repeat_errors_since(from);
    if let Some(parens) = p.span_since(from) {
        p.error_at(S194::BracesAroundFields {}, parens);
    }
    true
}
