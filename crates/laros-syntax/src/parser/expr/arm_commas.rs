//! The commas between the arms of a `match`, as in Rust, or after the last one. Arms are items on lines
//! (Language specification → How to read this specification → Grammar notation), so each comma is an error
//! node. **However many there are, they're one mistake**, with one error at the first of them.

use laros_base::TextRange;
use laros_diagnostics::messages::S071;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::expr::arm_patterns::skip_token;

/// The commas read between the arms of one `match`, and what to write in place of each.
#[derive(Debug, Default)]
pub(super) struct ArmCommas(Vec<(TextRange, &'static str)>);

impl ArmCommas {
    /// Takes the `,` at the cursor. In front of an arm on its line a `;` goes there, and nothing where the
    /// arm before it ends already.
    pub(super) fn take(&mut self, p: &mut Parser<'_>) {
        let ends_already = p.nth_break_before(1)
            || matches!(
                p.nth(1),
                SyntaxKind::SEMI | SyntaxKind::COMMA | SyntaxKind::R_BRACE | SyntaxKind::EOF
            );
        let written = if ends_already { "" } else { ";" };
        self.0.push((p.current_range(), written));
        skip_token(p);
    }

    /// Reports them, at the end of the arms.
    pub(super) fn report(self, p: &mut Parser<'_>) {
        if let Some(&(first, _)) = self.0.first() {
            let changes = self
                .0
                .into_iter()
                .map(|(at, written)| (at, written.to_owned()));
            p.error_with_changes(S071::BetweenCases {}, first, changes);
        }
    }
}
