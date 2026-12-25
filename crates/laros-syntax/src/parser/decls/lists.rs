//! The two lists a declaration's braces hold (Language specification → How to read this
//! specification → Grammar notation): `Lines(X)`, whose items end at a line break or a `;`, and
//! `Fields(X)`, whose items end at a `,` too. In both, a separator with no item before it, like
//! the second `;` of `;;`, is one error. So is a `,` in a `List(X)`, whose items end at a `,` alone.

use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::lines::{LineItem, LineItems};
use crate::parser::{Checkpoint, Parser, either};

/// The ends between the items of a `Lines(X)` list, or of a file.
#[derive(Debug)]
pub(super) struct Lines {
    items: LineItems,
    /// What the list holds, as the error for a `;` with no item before it names it.
    expected: NoteId,
    /// The item before the cursor was reported and skipped, so a `;` still ends it. After any
    /// other item, its own `;` is read with it.
    semi_ends_item: bool,
}

impl Lines {
    pub(super) fn of(expected: NoteId) -> Self {
        Self {
            items: LineItems::default(),
            expected,
            semi_ends_item: false,
        }
    }

    /// Reads what stands between two items, or, in an example, the placeholder for one left out,
    /// which a message calls `another`. Returns whether there was either.
    pub(super) fn between_items(&mut self, p: &mut Parser<'_>, another: NoteId) -> bool {
        if p.at(SyntaxKind::SEMI) && !self.semi_ends_item {
            self.items.skip_extra_semis(p, self.expected);
            return true;
        }
        let read = self.items.eat_end_or_placeholder(p, another);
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
    pub(super) fn finish(&mut self, p: &mut Parser<'_>, item: LineItem, another: NoteId) {
        self.items.finish(p, item, another);
    }

    /// Records that the text before the cursor was no item, and has its own error.
    pub(super) const fn skipped(&mut self) {
        self.items.separated();
        self.semi_ends_item = true;
    }
}

/// Reads the items of a `Fields(X)` list up to `close`, which it leaves: each with `read`, or, in
/// an example, the placeholder for one left out. `expected` is what the list holds, as the error
/// for a `;` or a `,` with no item before it names it.
pub(crate) fn parse_fields(
    p: &mut Parser<'_>,
    close: SyntaxKind,
    expected: NoteId,
    mut read: impl FnMut(&mut Parser<'_>),
) {
    while !p.at(close) && !p.at(SyntaxKind::EOF) && !p.at_enclosing_close_bracket() {
        // An item's own `;` or `,` was read with it.
        if p.at(SyntaxKind::SEMI) {
            LineItems::default().skip_extra_semis(p, expected);
            continue;
        }
        if p.at(SyntaxKind::COMMA) {
            skip_extra_commas(p, expected);
            continue;
        }
        let item = p.checkpoint();
        p.note_item_start();
        if !p.eat_placeholder_item() {
            read(p);
        }
        if !finish_field(p, item) {
            break;
        }
    }
}

/// [`Parser::skip_extra_commas`], for the lists of declarations and types.
pub(super) fn skip_extra_commas(p: &mut Parser<'_>, expected: NoteId) {
    p.skip_extra_commas(expected);
}

/// Ends the field begun at `item`: at a `,`, a `;` or a line break. Anything else up to the next
/// one is one error node, whose error is the item's own if it found a mistake. A field that took
/// no token is that text itself. A lambda whose head a string left open in the field swallowed has
/// its block here. Returns `false` where the list breaks off.
fn finish_field(p: &mut Parser<'_>, item: Checkpoint) -> bool {
    let read = p.consumed_since(item);
    p.eat_swallowed_block();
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
        p.error_expected(either(",", "}"));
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
