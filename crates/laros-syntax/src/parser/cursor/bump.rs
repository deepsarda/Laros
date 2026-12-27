//! Consuming tokens: each goes into the tree with the trivia before it and with its lexer's errors, and
//! the cursor moves past it.

use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize};
use crate::parser::Parser;
use crate::parser::cursor::tokens::CachedLexed;
use crate::parser::event::Event;

impl Parser<'_> {
    /// Consumes the current token (emitting its leading trivia and its lexer errors),
    /// optionally remapping its `SyntaxKind` (e.g. `ATTR_NAME` -> `TAG_NAME`).
    pub(crate) fn bump_remap(&mut self, remap: Option<SyntaxKind>) {
        self.fill_lookahead(0);
        self.report_wrong_close();
        let cached = self
            .lookahead
            .pop_front()
            .expect("lookahead was just filled");

        if cached.is_swallowed() {
            // The tree has it in the string's text.
            let kind = cached.lexed.token.kind;
            self.consumed
                .push(kind, cached.next_offset, cached.next_offset);
            self.last_token_can_end_stmt = false;
            self.leave_broken_string();
            return;
        }

        let mut at = cached.trivia_start;
        for piece in &cached.lexed.trivia {
            at = self.push_trivia(*piece, at);
        }
        for err in cached.lexed.errors {
            self.errors.push_from_token(err, self.text);
        }

        let kind = remap.unwrap_or(cached.lexed.token.kind);
        let len = cached.lexed.token.len;
        if kind != SyntaxKind::EOF {
            if kind == SyntaxKind::PLACEHOLDER && !self.allow_placeholders {
                self.report_placeholder(range_usize(cached.token_start, cached.next_offset));
            }
            self.events.push(Event::Token { kind, len });
            self.last_token_can_end_stmt = kind.can_end_statement();
            self.consumed
                .push(kind, cached.token_start, cached.next_offset);
        }
        self.offset = cached.next_offset;
        // Behind a quote, the tokens read ahead are those past its string.
        let is_next = |next: &CachedLexed| next.trivia_start == self.offset;
        if !self.lookahead.front().is_none_or(is_next) {
            self.drop_lookahead();
        }
    }

    pub(crate) fn bump(&mut self) {
        self.bump_remap(None);
    }

    /// Consumes the current token as an error node of its own. What's wrong with it is the caller's to say.
    pub(crate) fn bump_as_error(&mut self) {
        let err = self.start();
        self.bump();
        err.complete(self, SyntaxKind::ERROR);
    }

    /// Emits the current token and the `count - 1` tokens after it, which touch it with no
    /// trivia between, as one token of `kind`: in an expression, `>` `=` is one `>=` and
    /// `<` `<` one refused `<<` (the lexer can't join them, since a `>` may close type
    /// arguments). The tree stays lossless: the joined token holds exactly their text.
    pub(crate) fn bump_joined(&mut self, kind: SyntaxKind, count: usize) {
        self.bump_remap(Some(kind));
        for _ in 1..count {
            self.fill_lookahead(0);
            let cached = self
                .lookahead
                .pop_front()
                .expect("lookahead was just filled");
            debug_assert!(
                cached.lexed.trivia.is_empty() && cached.lexed.token.kind != SyntaxKind::EOF,
                "only tokens that touch are joined"
            );
            for err in cached.lexed.errors {
                self.errors.push_from_token(err, self.text);
            }
            let Some(Event::Token { len, .. }) = self.events.last_mut() else {
                unreachable!("`bump_remap` just pushed the first token");
            };
            *len += cached.lexed.token.len;
            self.consumed
                .push(kind, cached.token_start, cached.next_offset);
            self.offset = cached.next_offset;
        }
        self.last_token_can_end_stmt = kind.can_end_statement();
    }

    pub(crate) fn eat(&mut self, kind: SyntaxKind) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    pub(crate) fn eat_contextual_kw(&mut self, kw: &str) -> bool {
        if self.at_contextual_kw(kw) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Consumes trailing trivia at EOF so the root node covers 100% of bytes.
    pub(crate) fn consume_eof_trivia(&mut self) {
        // Ensure we drain any trailing bytes in Code mode if mode stopped early.
        if self.offset < self.text.len() && self.at(SyntaxKind::EOF) {
            self.bump();
        }
        if self.offset < self.text.len() {
            // Switch to Code mode if any remaining bytes exist (defensive lossless guarantee).
            self.switch_mode(Mode::Code);
            while self.offset < self.text.len() {
                if self.at(SyntaxKind::EOF) {
                    self.bump();
                    break;
                }
                self.bump_as_error();
            }
        }
    }
}
