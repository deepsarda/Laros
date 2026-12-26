//! Parser error recovery: error nodes, a list's items and where it breaks off, and forward progress
//! (Compiler → 10. The front end → The parser → Recovery, rules 1 to 3). Rule 4, the second
//! parse, is in `indent.rs`.

use laros_diagnostics::Message;

use crate::SyntaxKind;
use crate::parser::{Checkpoint, Missing, Parser, stmt};

/// Where [`Parser::finish_list_item`] left a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListItemEnd {
    /// A `,` was read: the next item follows.
    Next,
    /// The list ends here: its close should follow, and its absence is still unreported.
    End,
    /// The list broke off with its error reported: its missing close needs no other.
    Broken,
}

impl Parser<'_> {
    /// Closes the innermost bracket after its list ended at `end`. A list that broke off
    /// already said what it expected there, so its bracket is only noted unclosed, for the
    /// second parse to place its end (Recovery, rule 4).
    pub(crate) fn close_list(&mut self, end: ListItemEnd) -> bool {
        if end != ListItemEnd::Broken {
            return self.expect_close();
        }
        if let Some(open) = self.nest.last().copied() {
            self.note_unclosed(usize::from(open.at.start()));
            self.note_cut_bracket(open.at);
        }
        false
    }
}

impl Parser<'_> {
    /// Wraps a single unexpected token into an `ERROR` node, reported with `message`.
    /// A token that opens a string or a hole takes the whole string or hole with it.
    pub(crate) fn error_bump(&mut self, message: impl Into<Message>) {
        if self.at(SyntaxKind::EOF) {
            return;
        }
        let m = self.start();
        self.error_here(message);
        self.bump_unit();
        m.complete(self, SyntaxKind::ERROR);
    }

    /// Wraps what stands at the cursor, which doesn't belong there, into an `ERROR` node with its error. A
    /// token that opens a string or a hole takes the whole string or hole with it.
    pub(crate) fn bump_leftover(&mut self) {
        if self.at(SyntaxKind::EOF) {
            return;
        }
        let from = self.checkpoint();
        let m = self.start();
        self.bump_unit();
        m.complete(self, SyntaxKind::ERROR);
        if let Some(range) = self.span_since(from) {
            self.error_leftover(range);
        }
    }

    /// [`Self::bump_leftover`] for one token that the line is right without: the quick fix takes it out.
    pub(crate) fn bump_leftover_to_remove(&mut self) {
        let m = self.start();
        let token = self.current_range();
        self.error_leftover_to_remove(token);
        self.bump();
        m.complete(self, SyntaxKind::ERROR);
    }

    /// Reads one item of a list closed by `close` with `read`, or, in an example, the
    /// placeholder for one left out, and what ends it ([`Self::finish_list_item`]). For a list
    /// whose items are no values: one of values reads a placeholder as any other.
    pub(crate) fn list_item(
        &mut self,
        close: SyntaxKind,
        read: impl FnOnce(&mut Self),
    ) -> ListItemEnd {
        let item = self.checkpoint();
        self.note_item_start();
        if !self.eat_placeholder_item() {
            read(self);
        }
        self.finish_list_item(item, close)
    }

    /// Ends one item of a list closed by `close` (arguments, parameters, a list, a map, a
    /// record literal): a `,` leads to the next item, and anything else before the next
    /// `,` or the close is one error node (Recovery rule 1, Compiler → 10. The front end → The
    /// parser → Recovery). The node reports an error only if the item, begun at `item`, found no
    /// mistake of its own. It never takes a bracket closing around the list (rule 2). A list in `( )`
    /// or `[ ]` also stops at a `{` or `=>`, which follows the brackets (a body, a lambda's arrow).
    /// A close that closes nothing is reported as itself, which says nothing of this list's
    /// own close, so a list it broke off still ends unclosed with an error of its own. So is a
    /// closing tag that closes nothing, and what ends the item follows it.
    ///
    /// A lambda whose head a string left open in the item swallowed has its block here.
    pub(crate) fn finish_list_item(&mut self, item: Checkpoint, close: SyntaxKind) -> ListItemEnd {
        self.eat_swallowed_block();
        self.take_closing_tags();
        if self.eat(SyntaxKind::COMMA) {
            return ListItemEnd::Next;
        }
        let stops_at_body = close != SyntaxKind::R_BRACE;
        let at_stop = |p: &mut Self| {
            p.at(SyntaxKind::COMMA)
                || p.at(close)
                || (stops_at_body
                    && matches!(p.current(), SyntaxKind::L_BRACE | SyntaxKind::FAT_ARROW))
                || p.at(SyntaxKind::EOF)
                || p.at_enclosing_close_bracket()
        };
        if at_stop(self) {
            return ListItemEnd::End;
        }
        if self.at_own_line() && self.consumed_since(item) {
            // The item lacks a value at its line's end, with its error there, and the next one starts
            // here. The `,` between them is missing with the value.
            return ListItemEnd::Next;
        }
        if self.at_broken_string_end() && self.consumed_since(item) {
            // The string left open swallowed the `,`. An item that read nothing isn't one it ended:
            // what stands there is skipped, so the list goes on.
            return ListItemEnd::Next;
        }
        let mut close_unsaid = false;
        let mut said = None;
        if !self.found_mistake_since(item) {
            close_unsaid = self.report_stray_close();
            if !close_unsaid {
                let open = self.nest.last().copied();
                let unclosed = open.map(|open| (open, self.unclosed(open)));
                if self.consumed_since(item) {
                    self.error_expected_here(Missing::Comma);
                } else {
                    self.error_leftover_here(); // no item starts with it
                }
                said = self.last_error().zip(unclosed);
            }
        }
        let m = self.start();
        while !at_stop(self) {
            self.skip_construct();
        }
        m.complete(self, SyntaxKind::ERROR);
        if let Some((error, (open, unclosed))) = said
            && !self.at(SyntaxKind::COMMA)
            && !self.at(close)
        {
            // What the item lacks isn't a `,`, then, but the bracket its close.
            self.replace_by_unclosed(error, open, unclosed);
        }
        if self.eat(SyntaxKind::COMMA) {
            ListItemEnd::Next
        } else if self.at(close) || close_unsaid {
            ListItemEnd::End
        } else {
            ListItemEnd::Broken
        }
    }

    /// Takes the `,` at the cursor, which no item of its list stands before, and the ones after it
    /// on its line, as one error node with one error (Language specification → How to read this
    /// specification → Grammar notation: two commas in a row are a syntax error).
    pub(crate) fn skip_extra_commas(&mut self) {
        let m = self.start();
        self.bump();
        while self.at(SyntaxKind::COMMA) && !self.current_break_before() {
            self.bump();
        }
        if let Some(commas) = m.span(self) {
            self.error_leftover_to_remove(commas);
        }
        m.complete(self, SyntaxKind::ERROR);
    }

    /// Reads a `Fields(X)` list, from after its `{` through its `}`: each item with `read`, which
    /// is given where the item began, or, in an example, the placeholder for one left out.
    pub(crate) fn field_list(&mut self, mut read: impl FnMut(&mut Self, Checkpoint)) {
        while !self.at(SyntaxKind::R_BRACE)
            && !self.at(SyntaxKind::EOF)
            && !self.at_enclosing_close_bracket()
        {
            if self.take_closing_tags_for_item() {
                continue;
            }
            if self.at(SyntaxKind::COMMA) {
                self.skip_extra_commas();
                continue;
            }
            let item = self.checkpoint();
            self.note_item_start();
            // Below a complete field, a line that starts with `-` could subtract from its value.
            if !stmt::refuse_minus_below(self, Self::skip_rest_of_field_item)
                && !self.eat_placeholder_item()
            {
                read(self, item);
            }
            if !self.finish_field_item(item) {
                break;
            }
        }
        self.expect_close();
    }

    /// Ends one item of a `Fields(X)` list in `{ }` (a record's fields, a record
    /// literal's, a `head`'s entries): `,`, `;` or a line break ends the item
    /// (Language specification → How to read this specification → Grammar notation). Anything else
    /// on the item's line before the next `,`, `;` or `}` is one error node, which reports an error
    /// only if the item, begun at `item`, found no mistake of its own. An item that took no
    /// token is junk itself. Returns `false` where the list breaks off.
    pub(crate) fn finish_field_item(&mut self, item: Checkpoint) -> bool {
        let moved = self.consumed_since(item);
        self.eat_swallowed_block();
        self.take_closing_tags();
        if self.eat(SyntaxKind::COMMA)
            || self.eat(SyntaxKind::SEMI)
            || (moved && (self.at(SyntaxKind::R_BRACE) || self.current_break_before()))
        {
            return true;
        }
        if self.at(SyntaxKind::EOF) || self.at_enclosing_close_bracket() {
            return false;
        }
        if !self.found_mistake_since(item) {
            self.error_expected(Missing::CommaOrNewLine);
        }
        let m = self.start();
        self.skip_construct();
        self.skip_rest_of_field_item();
        m.complete(self, SyntaxKind::ERROR);
        if !self.eat(SyntaxKind::COMMA) {
            self.eat(SyntaxKind::SEMI);
        }
        true
    }

    /// Skips what's left of a `Fields(X)` item, brackets whole, up to the `,`, `;`, `}` or line
    /// break that ends it, or a bracket closing around the list (Recovery rule 2).
    pub(crate) fn skip_rest_of_field_item(&mut self) {
        while !(matches!(
            self.current(),
            SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::R_BRACE | SyntaxKind::EOF
        ) || self.at_enclosing_close_bracket()
            || self.current_break_before())
        {
            self.skip_construct();
        }
    }

    /// Wraps what's left of a broken statement's line in one error node, with no error of
    /// its own: the statement's error is the one, and the next line starts afresh
    /// (Compiler → 10. The front end → The parser → Recovery). Brackets are skipped whole, and one
    /// around the statement is never taken (Recovery rule 2).
    pub(crate) fn recover_rest_of_statement(&mut self) {
        if self.at_line_item_end() {
            return;
        }
        let m = self.start();
        self.skip_rest_of_line();
        m.complete(self, SyntaxKind::ERROR);
    }

    /// Skips what's left of the line, in the node open around it: up to a line break, a `;`,
    /// a `}` or a bracket closing around it, which it never takes (Recovery, rules 2 and 3).
    /// Brackets are skipped whole.
    pub(crate) fn skip_rest_of_line(&mut self) {
        while !self.at_line_item_end() {
            self.skip_construct();
        }
    }

    /// Whether a line's item ends at the cursor: at the end of the text, a line break, a
    /// `;`, a `}`, or a bracket closing around it.
    pub(crate) fn at_line_item_end(&mut self) -> bool {
        self.at(SyntaxKind::EOF)
            || self.current_break_before()
            || self.at(SyntaxKind::SEMI)
            || self.at(SyntaxKind::R_BRACE)
            || self.at_enclosing_close_bracket()
    }

    /// Guarantees loop termination in delimited recovery loops: if an iteration begun at
    /// `before` consumed no token and is not at EOF, consumes one unexpected token inside an
    /// `ERROR` node with [its error](Self::bump_leftover).
    pub(crate) fn ensure_progress(&mut self, before: Checkpoint) {
        if !self.consumed_since(before) && !self.at(SyntaxKind::EOF) {
            self.bump_leftover();
        }
    }
}
