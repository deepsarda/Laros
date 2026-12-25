//! Placeholders: the `...` and `…` that stand for code an example leaves out (Compiler → The
//! front end → The parser → Its method).
//!
//! **Only the test-only entries read them.** There a placeholder is written in one of two places,
//! and the tree says which:
//!
//! - **Where a value goes**, a statement, an argument and a list's item included, it's that
//!   value: a `LITERAL_EXPR` holding no literal, so what stands around it isn't missing one.
//! - **In an item's place where no value goes** (a declaration, a field, a union's case, a
//!   function of an `impl`, an arm, a parameter, a config entry, …), it's a token of the list's
//!   own node, with no node of its own. The typed views read nodes, so the list gives the items
//!   that are written, and no later stage meets an item that isn't one.
//!
//! **For every command the token is an error** wherever it's consumed (`S068`, in
//! [`Parser::bump_remap`]), and that's the only one its text gets: where it stands for a map's
//! entry or a lambda's parameters it's a whole item, an error node, so nothing of the item is
//! missing.
//!
//! **A `...` that touches the value after it is JavaScript's spread**, for every entry: an example
//! leaves nothing out there. The error covers both, and names the member that does its work.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, Diagnostic, NoteId, messages::S068};

use crate::SyntaxKind;
use crate::parser::expr::{self, SetForList};
use crate::parser::{CompletedMarker, Nest, Parser};

impl Parser<'_> {
    /// Whether lookahead token `n` is a placeholder. Never in a command's parse.
    pub(crate) fn placeholder_at(&mut self, n: usize) -> bool {
        self.allow_placeholders && self.nth(n) == SyntaxKind::PLACEHOLDER && !self.spread_at(n)
    }

    /// Eats a placeholder that stands in an item's place where no value goes.
    pub(crate) fn eat_placeholder_item(&mut self) -> bool {
        let at_one = self.placeholder_at(0);
        if at_one {
            self.bump();
        }
        at_one
    }

    /// Whether lookahead token `n` is a `...` in a file, where it's an error.
    pub(crate) fn refused_placeholder_at(&mut self, n: usize) -> bool {
        !self.allow_placeholders && self.nth(n) == SyntaxKind::PLACEHOLDER
    }

    /// Whether lookahead token `n` is JavaScript's spread: a `...` that touches the value after it,
    /// a name, a string or something in brackets. (`...()` spreads nothing: it calls what was left
    /// out.)
    pub(crate) fn spread_at(&mut self, n: usize) -> bool {
        self.nth(n) == SyntaxKind::PLACEHOLDER
            && self.nth_is_contiguous_with_prev(n + 1)
            && match self.nth(n + 1) {
                SyntaxKind::NAME
                | SyntaxKind::KW_SELF
                | SyntaxKind::KW_AWAIT
                | SyntaxKind::STRING_OPEN
                | SyntaxKind::MULTILINE_STRING_OPEN
                | SyntaxKind::L_BRACKET
                | SyntaxKind::L_BRACE => true,
                SyntaxKind::L_PAREN => self.nth(n + 2) != SyntaxKind::R_PAREN,
                _ => false,
            }
    }

    /// Reports the `...` at `range` as no code of Laros's.
    pub(super) fn report_placeholder(&mut self, range: TextRange) {
        let instead = S068 {
            fix: NoteId::RealCodeOrTodo,
        };
        let error = Diagnostic::new(instead, self.anchor(range));
        self.errors.push_from_token(error, range.start().into());
    }

    /// Takes the `...` at the cursor, which isn't Laros, with the value it spreads if it's a
    /// spread, as one error node with one error.
    pub(crate) fn refuse_placeholder(&mut self) -> CompletedMarker {
        let in_call = self.innermost_bracket() == Some(Nest::Paren);
        let instead = if in_call {
            NoteId::SpreadInParameters
        } else {
            NoteId::SpreadElsewhere
        };
        self.refuse_spread(instead, None)
    }

    /// [`Self::refuse_placeholder`] where a value goes. `instead` says what to write in place of a
    /// spread there, with a hole for the value it spreads: for its code, [as an
    /// operand](expr::quote_operand) where a method follows it, or for `in_laros` where that's no code of Laros's.
    pub(in crate::parser) fn refuse_spread(
        &mut self,
        instead: NoteId,
        set: Option<&SetForList<'_>>,
    ) -> CompletedMarker {
        let spreads = self.spread_at(0);
        let (dots, before) = (self.current_range(), self.checkpoint());
        let m = self.start();
        self.bump(); // `...`, reported in a file
        if self.allow_placeholders {
            self.report_placeholder(dots);
        }
        let reported = self.error_since(before, Code::S068, dots);
        if spreads {
            let value = expr::parse_expr(self);
            let goes_on = matches!(instead, NoteId::SpreadInList | NoteId::SpreadInBraces);
            let value = match (set, value) {
                (Some(set), _) => Some(Arg::Text(set.in_laros(self).into())),
                (None, Some(value)) if goes_on => expr::quote_operand(self, value),
                (None, value) => {
                    value.and_then(|value| Some(expr::quote_code(self, value.span(self)?)))
                }
            };
            if let (Some(whole), Some(value), Some(reported)) = (m.span(self), value, reported) {
                self.replace_error(
                    reported,
                    S068 {
                        fix: instead.with([value]),
                    },
                    whole,
                );
            }
        }
        m.complete(self, SyntaxKind::ERROR)
    }
}
