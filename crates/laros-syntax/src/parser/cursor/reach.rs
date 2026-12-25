//! How far the text is read from where the cursor stands: to its end, or, in a one-line hole, to the
//! end of the hole's line ([`hole`](super::hole)).
//!
//! **The cursor and what reads ahead of it both read their tokens here.** So a look ahead tells of
//! nothing that the cursor won't come to in its hole, whoever looks. What stands outside the hole is
//! asked for by name, with [`Parser::with_whole_text`].
//!
//! Markup is told by its characters in places, and what tells it may be a line below. Those places
//! read [`Parser::text_in_reach`], for the same reason.

use crate::lexer::{Lexed, Mode, Src, blanks_end, lex_src};
use crate::parser::Parser;

/// The code from a byte on, as far as it was read. What a look ahead finds is kept by this, so that
/// no text is read twice.
///
/// The byte alone doesn't tell it: a look from outside a string goes on through its holes, and past
/// the line of one left open, where a look from inside that hole ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::parser) struct CodeFrom {
    at: usize,
    hole_end: Option<usize>,
}

impl<'a> Parser<'a> {
    /// The code from byte `at` on, as far as it's read from the cursor.
    pub(in crate::parser) const fn code_from(&self, at: usize) -> CodeFrom {
        CodeFrom {
            at,
            hole_end: self.hole_end,
        }
    }

    /// Where the text ends that's read from the cursor: its own end, or that of the hole's line.
    pub(in crate::parser) fn text_end(&self) -> usize {
        self.hole_end.unwrap_or(self.text.len())
    }

    /// The text up to [there](Self::text_end). A place in it is the same place in the whole text.
    pub(in crate::parser) fn text_in_reach(&self) -> &'a str {
        &self.text[..self.text_end()]
    }

    /// Where the spaces, line breaks and comments that start at byte `at` end.
    pub(in crate::parser) fn blanks_end(&self, at: usize) -> usize {
        blanks_end(self.src_to(self.text_end()), at)
    }

    /// The text to byte `end`, for the lexer.
    fn src_to(&self, end: usize) -> Src<'_> {
        Src {
            file: self.file,
            text: &self.text[..end],
            comments: Some(&self.comment_ends),
        }
    }

    /// The next token at or after byte `at`, read in `mode`. The text ends at byte `end` where one is
    /// given, unless it ends before that from here. From its end on there's only the end.
    pub(in crate::parser) fn lex_text(&self, mode: Mode, at: usize, end: Option<usize>) -> Lexed {
        let text_end = self.text_end();
        let end = end.map_or(text_end, |end| end.min(text_end));
        lex_src(self.src_to(end), mode, at.min(end))
    }

    /// Asks `ask` with all of the text to read, from inside a one-line hole too: for what isn't the
    /// hole's, like a type the file declares or the line below. `ask` only looks: it leaves the cursor
    /// where it is.
    pub(in crate::parser) fn with_whole_text<R>(&mut self, ask: impl FnOnce(&mut Self) -> R) -> R {
        self.with_end(None, ask)
    }

    /// Asks `ask` with the text to read only to byte `end`, where the line ends of a hole ahead of the
    /// cursor. It's read as it will be from inside that hole, and what's kept of it is kept for there too.
    /// `ask` only looks, as in [`Self::with_whole_text`].
    pub(in crate::parser) fn with_text_to<R>(
        &mut self,
        end: usize,
        ask: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.with_end(Some(end.min(self.text_end())), ask)
    }

    fn with_end<R>(&mut self, end: Option<usize>, ask: impl FnOnce(&mut Self) -> R) -> R {
        if self.hole_end == end {
            return ask(self);
        }
        let hole_end = std::mem::replace(&mut self.hole_end, end);
        // What's read ahead of the cursor ends where the text does.
        let lookahead = std::mem::take(&mut self.lookahead);
        let lines_ahead = std::mem::take(&mut self.lines_ahead);
        let cursor = self.offset;
        let answer = ask(self);
        debug_assert_eq!(self.offset, cursor, "a look ahead leaves the cursor");
        self.lookahead = lookahead;
        self.lines_ahead = lines_ahead;
        self.hole_end = hole_end;
        answer
    }
}
