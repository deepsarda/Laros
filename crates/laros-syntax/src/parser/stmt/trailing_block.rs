//! A call with a block after it, as Kotlin and Ruby pass one: `retry(3) { save() }` (Language
//! specification → Statements → Statements of other languages). A function takes a block as a
//! lambda, between its parentheses, so it's one error, at the `{`. What the block holds is still read.

use laros_diagnostics::messages::S067;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::decls::skip_with_lines_that_go_on;
use crate::parser::stmt::parse_block;

/// Parses the block at the cursor, straight after a statement that ends in a call and on its line,
/// if one stands there. `is_clean` is whether nothing in the statement is wrong: a mistake in it
/// stands for this one too.
pub(super) fn parse_trailing_block(p: &mut Parser<'_>, is_clean: bool) -> bool {
    let is_block = p.at(SyntaxKind::L_BRACE)
        && !p.current_break_before()
        && p.is_after_call()
        && !starts_with_key(p);
    if !is_block {
        return false;
    }
    let err = p.start();
    if is_clean {
        p.error_here(S067::BlockBehindACall {});
    }
    parse_block(p);
    // What goes on from the block, like `.then(…)`, is part of the mistake.
    if p.at(SyntaxKind::KW_ELSE) || p.continues_value_at(0) {
        skip_with_lines_that_go_on(p, Parser::skip_rest_of_line);
    }
    err.complete(p, SyntaxKind::ERROR);
    true
}

/// Whether the braces at the cursor start with a key and its `:`, as a map's or a record's do and no
/// block's.
fn starts_with_key(p: &mut Parser<'_>) -> bool {
    let open = p.current_range();
    let key = code_at(p, open.end().into());
    key.kind != SyntaxKind::EOF && code_at(p, key.end).kind == SyntaxKind::COLON
}
