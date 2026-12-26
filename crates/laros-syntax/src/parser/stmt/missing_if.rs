//! An `else if` without its `if`: `else (b) { … }` (Language specification → Statements → Statements of
//! other languages).
//!
//! A block or an `if` follows an `else`, so parentheses with a block after them say that the `if` is
//! what's missing, and the block is that one's. As a value, `else (b)` is right: there the parentheses
//! hold the branch, and a block on a line below starts another statement.

use crate::SyntaxKind;
use crate::parser::stmt::parens::{parens_before_block, parens_then_brace};
use crate::parser::{Missing, Parser};

/// Whether the `(` at the cursor, which is after an `else`, starts the header of an `else if` that lacks its
/// `if`: a block follows the parentheses.
pub(crate) fn at_else_without_if(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::L_PAREN) && parens_before_block(p, p.offset()).is_some()
}

/// [`at_else_without_if`] after the `else` of an `if` that's a value: its block stands on the `)`'s line.
pub(crate) fn at_else_without_if_in_value(p: &mut Parser<'_>) -> bool {
    at_else_without_if(p) && parens_then_brace(p, 0)
}

/// Reports the missing `if` in front of the header at the cursor.
pub(crate) fn report_missing_if(p: &mut Parser<'_>) {
    p.error_missing_expected(Missing::Word("if"));
    p.fix_last_error_by_adding("if");
}
