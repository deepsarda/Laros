//! An `else if` without its `if`: `else (b) { … }` (Language specification → Statements → Statements of
//! other languages).
//!
//! A block or an `if` follows an `else`, so parentheses with a block after them say that the `if` is
//! what's missing, and the block is that one's. As a value, `else (b)` is right: there the parentheses
//! hold the branch, and a block on a line below starts another statement.

use laros_base::TextRange;
use laros_diagnostics::messages::S020;

use crate::SyntaxKind;
use crate::parser::stmt::parens::parens_then_brace;
use crate::parser::stmt::word_advice::{else_with_if, parens_before_block};
use crate::parser::{Parser, quoted, token};

/// An `else if` that lacks its `if`: its header is next, from the `(`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WithoutIf {
    open: TextRange,
    /// What the parentheses hold.
    pub(crate) condition: TextRange,
}

impl WithoutIf {
    /// The one at the cursor, which is after an `else`, when a block follows the parentheses there.
    pub(crate) fn at(p: &mut Parser<'_>) -> Option<Self> {
        if !p.at(SyntaxKind::L_PAREN) {
            return None;
        }
        Some(Self {
            condition: parens_before_block(p, p.offset())?,
            open: p.current_range(),
        })
    }

    /// [`Self::at`] after the `else` of an `if` that's a value: its block stands on the `)`'s line.
    pub(crate) fn in_value_at(p: &mut Parser<'_>) -> Option<Self> {
        Self::at(p).filter(|_| parens_then_brace(p, 0))
    }

    /// Reports the missing `if`, with an error that writes the header after it.
    pub(crate) fn report(self, p: &mut Parser<'_>) {
        let open = quoted(p.quote(self.open));
        let fix = else_with_if(p, self.condition);
        p.error_at(
            S020::WithAdvice {
                expected: token("if"),
                found: open,
                fix,
            },
            self.open,
        );
    }
}
