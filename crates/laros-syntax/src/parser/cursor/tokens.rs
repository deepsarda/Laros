//! The tokens ahead of the cursor: each is lexed when it's first asked for, in the mode of the code
//! there, and kept until the cursor passes it or the mode changes.
//!
//! **What a string holds is no token of the code**: after the quote that opens one, the next token is
//! the first behind its closing quote. A string left open has none, so the line's rest is read as code.

use laros_base::TextRange;

use super::hole;
use super::steps::Step;
use crate::SyntaxKind;
use crate::lexer::{Lexed, Mode, range_usize};
use crate::parser::Parser;
use crate::parser::ahead::rest_of_string;
use crate::parser::closes::is_close;
use crate::parser::indent::LinesAhead;

/// Lookahead cache entry keeping both the `Lexed` result and its exact byte offsets.
#[derive(Debug, Clone)]
pub(super) struct CachedLexed {
    pub(super) lexed: Lexed,
    /// Byte offset where trivia starts.
    pub(super) trivia_start: usize,
    /// Byte offset where the non-trivia token starts.
    pub(super) token_start: usize,
    /// Byte offset immediately after the token.
    pub(super) next_offset: usize,
}

impl CachedLexed {
    /// The token's text.
    pub(super) fn range(&self) -> TextRange {
        range_usize(
            self.token_start,
            self.token_start + usize::from(self.lexed.token.len),
        )
    }

    /// Whether the token is one that a string left open swallowed: its text is the string's, before
    /// the cursor.
    pub(super) const fn is_swallowed(&self) -> bool {
        self.token_start < self.trivia_start
    }
}

impl<'a> Parser<'a> {
    /// Forgets the tokens lexed ahead of the cursor: what follows it is to be lexed otherwise.
    pub(super) fn drop_lookahead(&mut self) {
        self.lookahead.clear();
        self.lines_ahead = LinesAhead::default();
    }

    /// Ensures `self.lookahead[n]` is populated in the current mode.
    pub(in crate::parser) fn fill_lookahead(&mut self, n: usize) {
        self.count_step(Step::Look);
        if let Some(brace) = self.offered_brace() {
            self.lookahead.push_back(brace);
        }
        while self.lookahead.len() <= n {
            let last = self.lookahead.back();
            if last.is_some_and(|c| c.lexed.token.kind == SyntaxKind::EOF) {
                self.count_step(Step::PastEnd);
            }
            let start = last.map_or(self.offset, |last| self.end_ahead(last));
            let mut lexed = self.lex_text(self.mode, start, None);
            if self.in_one_line_hole() {
                hole::end_comments_with_line(&mut lexed, self.text_in_reach());
            }
            let trivia_len: usize = lexed.trivia.iter().map(|p| usize::from(p.len)).sum();
            let token_start = start + trivia_len;
            let next_offset = token_start + usize::from(lexed.token.len);
            if lexed.token.break_before {
                self.note_line_ahead(lexed.token.kind, token_start);
            }
            if let Some(word) = self.misspelled.filter(|word| word.starts_at(token_start)) {
                lexed.token.kind = SyntaxKind::from_keyword(word.keyword);
            }
            self.lookahead.push_back(CachedLexed {
                lexed,
                trivia_start: start,
                token_start,
                next_offset,
            });
        }
    }

    /// Where what `token` starts ends, read ahead: the token, or the whole string that it opens in
    /// code, if that one is closed.
    fn end_ahead(&self, token: &CachedLexed) -> usize {
        let mode = match token.lexed.token.kind {
            SyntaxKind::STRING_OPEN if self.mode == Mode::Code => Mode::StringSingle,
            SyntaxKind::MULTILINE_STRING_OPEN => Mode::StringMulti,
            _ => return token.next_offset,
        };
        let (end, is_closed) = rest_of_string(self, mode, token.next_offset);
        if is_closed { end } else { token.next_offset }
    }

    /// The kind of lookahead token `n`. In the second parse, a token at or past a line that
    /// ends a suspect open around the cursor reads as the end of the text (Recovery, rule 4).
    /// At the end of a string left open, the brackets opened on its line end too, so inside them
    /// every token there reads as that end (rule 3). So does, to code, a closing tag at the cursor
    /// that belongs to the markup around it: every construct open in that code ends there. A close
    /// at the cursor that was typed in place of the innermost bracket's own reads as that one
    /// (rule 2).
    pub(crate) fn nth(&mut self, n: usize) -> SyntaxKind {
        self.fill_lookahead(n);
        if (self.open_suspects > 0 && self.past_suspect_end(n)) || self.ends_with_its_string() {
            return SyntaxKind::EOF;
        }
        let kind = self.lookahead[n].lexed.token.kind;
        match kind {
            SyntaxKind::LT if n == 0 && self.closing_tag_ends_code() => SyntaxKind::EOF,
            _ if n == 0 && is_close(kind) => self.close_reads_as(kind),
            _ => kind,
        }
    }

    /// Lookahead token `n` as lexed, whatever line ends a suspect: its kind, where it
    /// starts, and whether a line break stands before it.
    pub(in crate::parser) fn raw_token(&mut self, n: usize) -> (SyntaxKind, usize, bool) {
        self.fill_lookahead(n);
        let cached = &self.lookahead[n];
        (
            cached.lexed.token.kind,
            cached.token_start,
            cached.lexed.token.break_before,
        )
    }

    /// Whether the cursor stands at the end of the text itself, not at a line the second
    /// parse reads as the end of a suspect, nor at the end of a hole's line.
    pub(crate) fn at_text_end(&mut self) -> bool {
        self.hole_end.is_none() && self.raw_token(0).0 == SyntaxKind::EOF
    }

    /// Where lookahead token `n` starts.
    pub(in crate::parser) fn nth_offset(&mut self, n: usize) -> usize {
        self.fill_lookahead(n);
        self.lookahead[n].token_start
    }

    /// Where what lookahead token `n` starts ends: the token, or the whole string that it opens.
    pub(in crate::parser) fn nth_end(&mut self, n: usize) -> usize {
        self.fill_lookahead(n);
        self.end_ahead(&self.lookahead[n])
    }

    /// The index of the first lookahead token that starts at `offset` or after it.
    pub(in crate::parser) fn nth_at_offset(&mut self, offset: usize) -> usize {
        while self
            .lookahead
            .back()
            .is_none_or(|c| c.token_start < offset && c.lexed.token.kind != SyntaxKind::EOF)
        {
            self.fill_lookahead(self.lookahead.len());
        }
        self.lookahead.partition_point(|c| c.token_start < offset)
    }

    pub(crate) fn current(&mut self) -> SyntaxKind {
        self.nth(0)
    }

    /// The text of lookahead token `n`, or the keyword it's [read as](Self::read_word_as).
    pub(crate) fn nth_text(&mut self, n: usize) -> &'a str {
        let range = self.nth_range(n);
        self.misspelled
            .filter(|word| word.is_at(range))
            .map_or(&self.text[range], |word| word.keyword)
    }

    pub(crate) fn current_text(&mut self) -> &'a str {
        self.nth_text(0)
    }

    pub(crate) fn nth_range(&mut self, n: usize) -> TextRange {
        self.fill_lookahead(n);
        self.lookahead[n].range()
    }

    pub(crate) fn current_range(&mut self) -> TextRange {
        self.nth_range(0)
    }

    /// What stands at the cursor after spaces, line breaks and comments, and whether it's a
    /// character no token of the mode takes, which the lexer gives as trivia before the token.
    pub(crate) fn first_after_blanks(&mut self) -> (TextRange, bool) {
        self.fill_lookahead(0);
        let cached = &self.lookahead[0];
        let mut start = cached.trivia_start;
        for piece in &cached.lexed.trivia {
            let end = start + usize::from(piece.len);
            if piece.kind == SyntaxKind::ERROR_CHAR {
                return (range_usize(start, end), true);
            }
            start = end;
        }
        (cached.range(), false)
    }

    pub(crate) fn current_token_start(&mut self) -> usize {
        self.fill_lookahead(0);
        self.lookahead[0].token_start
    }

    pub(crate) fn current_break_before(&mut self) -> bool {
        self.nth_break_before(0)
    }

    pub(crate) fn nth_break_before(&mut self, n: usize) -> bool {
        self.fill_lookahead(n);
        self.lookahead[n].lexed.token.break_before
    }

    /// Returns `true` if token `n` has zero trivia separating it from token `n - 1`
    /// (e.g. `>` immediately followed by `=` for `>=`, or `<` immediately followed by a tag name).
    pub(crate) fn nth_is_contiguous_with_prev(&mut self, n: usize) -> bool {
        debug_assert!(n > 0);
        self.fill_lookahead(n);
        self.lookahead[n].trivia_start == self.lookahead[n].token_start
    }

    /// Whether a space, a line break or a comment stands before the current token.
    pub(crate) fn blank_before_current(&mut self) -> bool {
        self.current_token_start() > self.offset
    }

    pub(crate) fn at(&mut self, kind: SyntaxKind) -> bool {
        self.current() == kind
    }

    pub(crate) fn at_contextual_kw(&mut self, kw: &str) -> bool {
        self.current() == SyntaxKind::NAME && self.current_text() == kw
    }

    pub(crate) fn nth_is_contextual_kw(&mut self, n: usize, kw: &str) -> bool {
        self.nth(n) == SyntaxKind::NAME && self.nth_text(n) == kw
    }

    /// After `.` or `?.`, a name or a reserved keyword names a member (Language specification →
    /// Lexical structure → Statements and line breaks).
    pub(crate) fn at_member_name(&mut self) -> bool {
        self.at(SyntaxKind::NAME) || self.current().is_reserved_keyword()
    }
}
