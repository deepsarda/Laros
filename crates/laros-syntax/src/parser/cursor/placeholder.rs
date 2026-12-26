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
//! leaves nothing out there. It has a row for each kind of brackets that it stands in.

use laros_base::TextRange;
use laros_diagnostics::{Code, Diagnostic, messages::S068, words::Place};

use crate::SyntaxKind;
use crate::parser::expr;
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
        let error = Diagnostic::new(S068 {}, self.anchor(range));
        self.errors.push_from_token(error, self.text);
    }

    /// Takes the `...` at the cursor, which isn't Laros, with the value it spreads if it's a
    /// spread, as one error node with one error.
    pub(crate) fn refuse_placeholder(&mut self) -> CompletedMarker {
        let place = match self.innermost_bracket() {
            Some(Nest::Bracket) => Some(Place::List),
            Some(Nest::Paren) => Some(Place::Call),
            Some(Nest::Map | Nest::Fields) => Some(Place::Record),
            _ => None,
        };
        let spread = self.spread_at(0).then_some(place);
        let m = self.start();
        self.bump_dots(spread.flatten());
        if spread.is_some() {
            expr::parse_expr(self);
        }
        m.complete(self, SyntaxKind::ERROR)
    }

    /// Takes the `...` at the cursor, with the error that its row has for `place`, where it's a spread or
    /// gathers the rest of the parameters.
    pub(in crate::parser) fn bump_dots(&mut self, place: Option<Place>) {
        let (dots, before) = (self.current_range(), self.checkpoint());
        self.bump(); // reported in a file
        let reported = self.error_since(before, Code::S068, dots);
        match (place, reported) {
            (Some(place), Some(error)) => self.replace_with_word(error, "...", place, dots),
            (Some(place), None) => self.error_of_word("...", place, dots),
            (None, Some(_)) => {}
            (None, None) => self.report_placeholder(dots),
        }
    }
}
