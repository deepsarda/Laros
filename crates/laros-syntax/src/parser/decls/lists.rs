//! The two lists a declaration's braces hold (Language specification → How to read this
//! specification → Grammar notation): `Lines(X)`, whose items end at a line break or a `;`, and
//! `Fields(X)`, whose items end at a `,` too. In both, a separator with no item before it, like
//! the second `;` of `;;`, is one error. So is a `,` in a `List(X)`, whose items end at a `,` alone, and
//! any `,` between the items of a `Lines(X)`.

use crate::SyntaxKind;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::lines::{LineItem, LineItems};
use crate::parser::{Checkpoint, Missing, Parser};

/// The ends between the items of a `Lines(X)` list, or of a file.
#[derive(Debug, Default)]
pub(super) struct Lines {
    items: LineItems,
    /// The item before the cursor was reported and skipped, so a `;` still ends it. After any
    /// other item, its own `;` is read with it.
    semi_ends_item: bool,
}

impl Lines {
    /// Reads what stands between two items, or, in an example, the placeholder for one left out.
    /// Returns whether there was either.
    pub(super) fn between_items(&mut self, p: &mut Parser<'_>) -> bool {
        if p.at(SyntaxKind::SEMI) && !self.semi_ends_item {
            self.items.skip_extra_semis(p);
            return true;
        }
        // A `,`, as an object has between its fields.
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
            self.skipped();
            return true;
        }
        let read = self.items.eat_end_or_placeholder(p);
        if read {
            self.semi_ends_item = false;
        }
        read
    }

    /// Starts an item at the cursor.
    pub(super) fn start(&mut self, p: &mut Parser<'_>) -> LineItem {
        self.semi_ends_item = false;
        self.items.start(p)
    }

    /// Ends an item, and eats the `;` after it.
    pub(super) fn finish(&mut self, p: &mut Parser<'_>, item: LineItem) {
        self.items.finish(p, item);
    }

    /// Records that the text before the cursor was no item, and has its own error.
    pub(super) const fn skipped(&mut self) {
        self.items.separated();
        self.semi_ends_item = true;
    }
}

/// Reads the items of a `Fields(X)` list up to `close`, which it leaves: each with `read`, or, in
/// an example, the placeholder for one left out.
pub(crate) fn parse_fields<'t>(
    p: &mut Parser<'t>,
    close: SyntaxKind,
    mut read: impl FnMut(&mut Parser<'t>),
) {
    while !p.at(close) && !p.at(SyntaxKind::EOF) && !p.at_enclosing_close_bracket() {
        if p.take_closing_tags() {
            continue;
        }
        // An item's own `;` or `,` was read with it.
        if p.at(SyntaxKind::SEMI) {
            LineItems::default().skip_extra_semis(p);
            continue;
        }
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
            continue;
        }
        let item = p.checkpoint();
        if !p.eat_placeholder_item() {
            read(p);
        }
        if !finish_field(p, item) {
            break;
        }
    }
}

/// Ends the field begun at `item`: at a `,`, a `;` or a line break. Anything else up to the next
/// one is one error node, whose error is the item's own if it found a mistake. A field that took
/// no token is that text itself. A lambda whose head a string left open in the field swallowed has
/// its block here. Returns `false` where the list breaks off.
fn finish_field(p: &mut Parser<'_>, item: Checkpoint) -> bool {
    let read = p.consumed_since(item);
    p.eat_swallowed_block();
    p.take_closing_tags();
    if p.eat(SyntaxKind::COMMA)
        || p.eat(SyntaxKind::SEMI)
        || (read && (p.at(SyntaxKind::R_BRACE) || p.current_break_before()))
    {
        return true;
    }
    if p.at(SyntaxKind::EOF) || p.at_enclosing_close_bracket() {
        return false;
    }
    if !p.found_mistake_since(item) {
        if skip_string_left_open(p) {
            return true;
        }
        p.error_expected(Missing::CommaOrNewLine);
        if read && p.is_type_then_value_ident() {
            return true; // the next field, which only lacks the `,` in front
        }
    }
    let err = p.start();
    p.skip_construct();
    p.skip_rest_of_field_item();
    err.complete(p, SyntaxKind::ERROR);
    if !p.eat(SyntaxKind::COMMA) {
        p.eat(SyntaxKind::SEMI);
    }
    true
}
