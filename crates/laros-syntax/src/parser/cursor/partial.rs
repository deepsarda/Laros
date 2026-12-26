//! Taking only part of what the lexer read ahead: a token's first bytes, the trivia before it, or
//! part of that. The rest is lexed again, often in another mode, and reports its own errors then.

use laros_base::TextRange;

use super::Parser;
use crate::SyntaxKind;
use crate::lexer::{Lexed, ts};
use crate::parser::event::Event;

impl Parser<'_> {
    /// Emits the first `len` bytes of the current token as a token of `kind`, with the
    /// current token's trivia and the errors found in those bytes, and moves the cursor just
    /// past them.
    pub(in crate::parser) fn bump_prefix(&mut self, kind: SyntaxKind, len: usize) {
        let start = self.current_token_start();
        let end = start + len;
        let read = self.take_lookahead();
        self.push_trivia_before(&read, start);
        self.push_errors_before(read, end);
        if len > 0 {
            self.events.push(Event::Token { kind, len: ts(len) });
            self.last_token_can_end_stmt = kind.can_end_statement();
            self.consumed.push(kind, start, end);
        }
        self.set_offset(end);
    }

    /// Reads the first `len` bytes of the text at the cursor as a token of `kind`.
    pub(in crate::parser) fn read_text_as(&mut self, kind: SyntaxKind, len: usize) {
        self.fill_lookahead(0);
        let read = &mut self.lookahead[0];
        read.lexed.token.kind = kind;
        read.lexed.token.len = ts(len);
        read.next_offset = read.token_start + len;
    }

    /// Emits the current token's leading trivia, with the errors found in it, and moves the
    /// cursor to the token: for a construct whose first token another mode reads, like a tag's
    /// `<` in code, so the trivia before it stays what the mode around it read (a refused `//`
    /// comment, never two `/` of a tag).
    pub(crate) fn bump_trivia(&mut self) {
        self.bump_prefix(SyntaxKind::EOF, 0);
    }

    /// [`Self::bump_trivia`], but only the pieces of it that start before byte `end`: for a
    /// comment without the line break after it, which the next mode may have a use for.
    pub(crate) fn bump_trivia_before(&mut self, end: usize) {
        self.current();
        let read = self.take_lookahead();
        let taken = self.push_trivia_before(&read, end);
        self.push_errors_before(read, taken);
        self.set_offset(taken);
    }

    /// Emits the white space from the cursor to byte `end`, and moves the cursor there. What stands
    /// at `end` isn't read, as a comment there would be.
    pub(in crate::parser) fn bump_blanks_to(&mut self, end: usize) {
        let read = self.lex_text(self.mode(), self.offset, Some(end));
        let taken = self.push_trivia_before(&read, end);
        self.set_offset(taken);
    }

    /// The token read ahead at the cursor, with its trivia. The caller emits what it takes of it.
    fn take_lookahead(&mut self) -> Lexed {
        let cached = self.lookahead.pop_front();
        cached.expect("the current token was just read").lexed
    }

    /// Emits the pieces of `read`'s trivia that start before byte `end`, and returns where the
    /// last one ends.
    fn push_trivia_before(&mut self, read: &Lexed, end: usize) -> usize {
        let mut at = self.offset;
        for piece in &read.trivia {
            if at >= end {
                break;
            }
            at = self.push_trivia(*piece, at);
        }
        at
    }

    /// Records the errors found in `read` that start before byte `end`.
    fn push_errors_before(&mut self, read: Lexed, end: usize) {
        for error in read.errors {
            let start = error.anchor.direct_range().map(TextRange::start);
            if start.is_some_and(|start| usize::from(start) < end) {
                self.errors.push_from_token(error, self.text);
            }
        }
    }
}
