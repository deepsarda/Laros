//! A body whose `{` is missing: the block of an `if`, the arms of a `match`, a declaration's body. That's
//! one mistake however long the body is, so it's still read, up to the `}` it was written with.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::{Nest, Parser};

impl Parser<'_> {
    /// Whether a `:` stands at the cursor where a body's `{` goes, as in Python, on the line of what's
    /// before it.
    pub(super) fn at_colon_for_brace(&mut self) -> bool {
        self.at(SyntaxKind::COLON) && !self.current_break_before()
    }

    /// Skips that `:`.
    pub(super) fn skip_colon_for_brace(&mut self) {
        let err = self.start();
        self.bump();
        err.complete(self, SyntaxKind::ERROR);
    }

    /// The [width of the indentation](Self::line_indent_width) of the cursor's line.
    pub(super) fn indent_here(&mut self) -> usize {
        let here = self.current_token_start();
        self.line_indent_width(here)
    }

    /// Whether the cursor starts a line that's indented further than the line of `header`.
    pub(super) fn at_deeper_line(&mut self, header: TextRange) -> bool {
        self.current_break_before()
            && !self.at(SyntaxKind::EOF)
            && self.indent_here() > self.line_indent_width(header.start().into())
    }

    /// Reads the body at the cursor, which has no `{`, as `read` does, and its `}`. Returns whether it has
    /// one.
    pub(super) fn read_unopened(&mut self, read: impl FnOnce(&mut Self)) -> bool {
        let is_closed = self.nested(Nest::Block, |p| {
            p.leave_level_unopened();
            read(p);
            p.eat_own_close()
        });
        is_closed.unwrap_or(false)
    }

    /// Takes the `}` at the cursor if the innermost body, whose `{` is missing, was written with it. The
    /// braces around that can't close before a bracket or an element in them does. Else the `}` is the
    /// body's where it starts a line that's indented further than theirs, or ends another line than theirs.
    pub(super) fn eat_own_close(&mut self) -> bool {
        if !self.at(SyntaxKind::R_BRACE) {
            return false;
        }
        let around = self.nest.iter().rev().nth(1).copied();
        let around = around.filter(|open| open.nest.close() == Some(SyntaxKind::R_BRACE));
        let end = self.current_range().end().into();
        let is_own = around.is_none_or(|around| {
            if self.current_break_before() {
                return self.at_deeper_line(around.at);
            }
            let line_end = self.end_of_line_at(end);
            self.text()[end..line_end].trim().is_empty()
                && self.end_of_line_at(around.at.start().into()) < line_end
        });
        if is_own {
            self.bump();
        }
        is_own
    }
}
