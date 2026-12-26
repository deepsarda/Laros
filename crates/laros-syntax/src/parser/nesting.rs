//! The one count of open constructs: nesting depth, the 1,000-level limit, the brackets
//! that line-break rule 3 and recovery rule 2 look at, and a bracket's close
//! (Compiler → The front end → The parser → Where a statement ends, and → Recovery).

use std::ops::Range;

use laros_base::TextRange;
use laros_diagnostics::{
    Code, Edit,
    messages::{S019, S022, S148},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{code_at, end_on_line, ends_with_value};
use crate::parser::closes::{is_close, opener_text};
use crate::parser::indent::OpenEnd;
use crate::parser::stmt::past_parens::{read_past_parens, read_without_parens};
use crate::parser::{CompletedMarker, MAX_NESTING_DEPTH, Missing, Parser, stmt};

/// One kind of counted opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Nest {
    /// `(`: a parenthesised value, an argument or parameter list.
    Paren,
    /// `(` of a header, which a `{` with its body follows.
    Header,
    /// `[`: a list literal or an index.
    Bracket,
    /// `{` of a block, and the `{` of `@{ }`, which holds code.
    Block,
    /// `{` of a map or named braces, whose entries have a `,` between them.
    Map,
    /// `{` of a record literal, whose fields may end at a line break.
    Fields,
    /// An element's content.
    Element,
    /// `<` of a list of type arguments or type parameters.
    TypeArgs,
}

/// A counted opening around the cursor: what it opens, and where its opening token stands,
/// with what the second parse needs of it (Recovery, rule 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Open {
    pub(crate) nest: Nest,
    pub(crate) at: TextRange,
    /// In the first parse, how it ended.
    pub(super) end: OpenEnd,
    /// In the first parse, where the candidates found inside it start.
    pub(super) candidates_from: usize,
    /// In the second parse, for a suspect, its opening line's indentation, as a width.
    pub(super) suspect_indent: Option<usize>,
    /// The largest such indentation of the suspects around it and itself: a line further right
    /// ends none of them.
    pub(super) deepest_suspect: Option<usize>,
}

impl Nest {
    /// The token that closes this opening, if it's a bracket.
    pub(super) const fn close(self) -> Option<SyntaxKind> {
        match self {
            Self::Paren | Self::Header => Some(SyntaxKind::R_PAREN),
            Self::Bracket => Some(SyntaxKind::R_BRACKET),
            Self::Block | Self::Map | Self::Fields => Some(SyntaxKind::R_BRACE),
            Self::Element | Self::TypeArgs => None,
        }
    }

    /// The token that closes this opening, an element's closing tag aside: a list of type
    /// arguments closes at `>`.
    pub(super) const fn closing_kind(self) -> Option<SyntaxKind> {
        match self {
            Self::TypeArgs => Some(SyntaxKind::GT),
            _ => self.close(),
        }
    }
}

/// How a parenthesised header ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub(crate) enum HeaderEnd {
    /// At its `)`.
    Closed,
    /// Without its `)`: its `(` is missing or never closed. That's the header's one error,
    /// and a `{` missing after it is part of the same mistake: the statement broke at its
    /// header, and resumes at the next line that can start one (Recovery, rule 3).
    Broken,
}

impl Parser<'_> {
    /// Runs `inner` one nesting level deeper; `inner` starts at the opening token and
    /// consumes it. The level is popped however `inner` returns.
    ///
    /// At the opening that would make the depth 1,001, `inner` doesn't run: the opening
    /// gets the nesting error, and it and everything up to its matching close become one
    /// error node, found with a loop and never by recursing (Compiler → The front end →
    /// The parser → Recovery, "Nesting stops at 1,000 levels"). One construct reports this
    /// once, however many too-deep openings it holds.
    ///
    /// `inner` runs on a stack that grows, so 1,000 levels fit whatever they're made of and
    /// whichever functions a level goes through. A production that enters itself with no
    /// counted opening between, like a lambda's body, calls `maybe_grow` itself (Recovery,
    /// under "So two things keep the stack safe").
    pub(crate) fn nested<R>(
        &mut self,
        nest: Nest,
        inner: impl FnOnce(&mut Self) -> R,
    ) -> Result<R, CompletedMarker> {
        if self.nest.len() >= MAX_NESTING_DEPTH {
            let m = self.start();
            if !self.too_deep_reported {
                self.too_deep_reported = true;
                self.error_here(S019 {});
            }
            match nest {
                Nest::TypeArgs => self.skip_type_args(),
                Nest::Element => self.skip_element(),
                Nest::Paren
                | Nest::Header
                | Nest::Bracket
                | Nest::Block
                | Nest::Map
                | Nest::Fields => {
                    self.skip_construct();
                }
            }
            return Err(m.complete(self, SyntaxKind::ERROR));
        }
        let depth = self.nest.len();
        let at = self.current_range();
        let open = self.open_entry(nest, at);
        self.nest.push(open);
        let out = laros_base::maybe_grow(|| inner(self));
        while self.nest.len() > depth {
            if let Some(open) = self.nest.pop() {
                self.close_entry(open);
            }
        }
        // Only the construct at the deepest level holds too-deep openings, and this pop
        // leaves every such construct.
        self.too_deep_reported = false;
        Ok(out)
    }

    /// [`Self::nested`] for an `inner` that writes one node: that node, or the error
    /// node that stands for the whole construct.
    pub(crate) fn nested_node(
        &mut self,
        nest: Nest,
        inner: impl FnOnce(&mut Self) -> CompletedMarker,
    ) -> CompletedMarker {
        match self.nested(nest, inner) {
            Ok(node) | Err(node) => node,
        }
    }

    /// Eats the `)`, `]` or `}` that closes the innermost bracket. Where the text ends, or
    /// where a bracket further out closes first, before it, this bracket is never closed:
    /// its one error stands at it, as recovery rule 2 has an unclosed `(` met by an outer
    /// block's `}` close there "with an error at the `(`" (Compiler → The front end → The
    /// parser → Recovery).
    ///
    /// Anything else standing there is reported where it stands, once, and it and what
    /// follows it are one error node up to the close (rule 1), which still closes the
    /// bracket. Without a close after it, the bracket has the error. So it has when a line
    /// starts there and only another bracket's close follows, as in `if (ready⏎ go()⏎}`:
    /// that line isn't what's wrong. The run never takes a close of a bracket open around it
    /// (rule 2), nor goes past a line that can start a statement (rule 3), nor, inside `(` or
    /// `[`, past a `{` or `=>` that follows the brackets, as an argument's run doesn't: there
    /// the bracket is left unclosed. A closing tag that closes nothing is reported as itself,
    /// and what follows it is part of that mistake.
    pub(crate) fn expect_close(&mut self) -> bool {
        let Some(open) = self.nest.last().copied() else {
            debug_assert!(false, "expect_close outside any bracket");
            return false;
        };
        let Some(close) = open.nest.close() else {
            debug_assert!(false, "expect_close in an element or type arguments");
            return false;
        };
        let after_tag = self.take_closing_tags();
        if self.at(close) {
            return self.eat_close(open);
        }
        if self.at_bracket_run_end() {
            self.report_never_closed(open);
            return false;
        }
        // What stands there is wrong when the close comes after it, and else the close is missing before it.
        let unclosed = self.unclosed(open);
        let found = self.current_range();
        let starts_line = self.current_break_before();
        let before = self.checkpoint();
        if !after_tag {
            self.error_leftover_here();
        }
        let stops_at_body = close != SyntaxKind::R_BRACE;
        let run = self.start();
        let first = self.checkpoint();
        while !(self.at(close)
            || self.at_bracket_run_end()
            || (stops_at_body
                && matches!(self.current(), SyntaxKind::L_BRACE | SyntaxKind::FAT_ARROW))
            || (self.consumed_since(first)
                && self.current_break_before()
                && stmt::at_stmt_start(self)))
        {
            self.skip_construct();
        }
        run.complete_unless_empty(self, SyntaxKind::ERROR);
        let is_closed = self.at(close);
        if (!is_closed || (starts_line && self.raw_token(0).0 != close))
            && let Some(leftover) = self.error_since(before, Code::S020, found)
        {
            self.replace_by_unclosed(leftover, open, unclosed);
        }
        if is_closed {
            return self.eat_close(open);
        }
        self.note_unclosed(usize::from(open.at.start()));
        false
    }

    /// Eats the close of `open`, which stands at the cursor.
    fn eat_close(&mut self, open: Open) -> bool {
        let close_at = self.current_token_start();
        self.note_close(usize::from(open.at.start()), close_at);
        self.bump();
        true
    }

    /// Where a bracket can't close: the end of the text (a hole's line end is one, and so is a
    /// closing tag that ends the code), or a close of a bracket further out.
    fn at_bracket_run_end(&mut self) -> bool {
        self.at(SyntaxKind::EOF) || self.at_enclosing_close_bracket()
    }

    /// The parenthesised header of `if`, `while`, `for`, `match`, their markup forms and
    /// timers: `(`, `inner`, `)`, counted as one bracket. Without its `(`, one error, and
    /// `inner` still reads what stands there on the same line.
    pub(crate) fn paren_header(&mut self, inner: impl FnOnce(&mut Self)) -> HeaderEnd {
        if !self.at(SyntaxKind::L_PAREN) {
            return self.header_without_parens(None, inner);
        }
        let closed = self.nested(Nest::Header, |p| {
            p.bump(); // `(`
            inner(p);
            p.expect_close()
        });
        // One nested too deep was skipped with its body when a string left open took the `{`: the
        // skipped text ends at the body's `}` then, and at the header's `)` otherwise.
        let skipped_body = closed.is_err()
            && self
                .last_token_range()
                .is_some_and(|last| &self.text()[last] == "}");
        if skipped_body || matches!(closed, Ok(false)) {
            // From here on, a `{` that its string took is its body's again.
            let _ = self.at_swallowed_brace();
            return HeaderEnd::Broken;
        }
        // One `)` too many is skipped when the header's body or value follows it. Before anything
        // else, the `{` missing there is part of the same mistake.
        self.skip_extra_closes(|p, n| {
            let after = p.nth(n);
            after == SyntaxKind::L_BRACE
                || !(p.nth_break_before(n)
                    || matches!(
                        after,
                        SyntaxKind::EOF | SyntaxKind::SEMI | SyntaxKind::COMMA
                    )
                    || is_close(after))
        });
        HeaderEnd::Closed
    }

    /// [`Self::paren_header`] after `keyword`. After a markup keyword, written with its `@`
    /// (`@if`, `@for`, `@match`, `@catch`), a missing `(` has been reported already (`S025`,
    /// Language specification → Markup → Modes → Back to code with @, rules 2 and 3), so the
    /// header is read without it and with no second error: the
    /// `@if` is "parsed as an `@if` missing its parentheses" (Compiler → The front end →
    /// The parser → Where the grammar alone can't choose).
    pub(crate) fn keyword_paren_header(
        &mut self,
        keyword: &str,
        inner: impl FnOnce(&mut Self),
    ) -> HeaderEnd {
        if self.at(SyntaxKind::L_PAREN) {
            let open = self.checkpoint();
            let end = self.paren_header(inner);
            // The names in an `@catch`'s are no value, which no operator goes on with.
            let is_value = end == HeaderEnd::Closed && keyword != "@catch";
            return if is_value {
                read_past_parens(self, open, keyword)
            } else {
                end
            };
        }
        if keyword.starts_with('@') {
            self.header_without_parens(Some(keyword), inner)
        } else {
            read_without_parens(self, keyword, inner)
        }
    }

    /// The header at the cursor, whose `(` is missing: one error, unless the own error of the keyword `said`
    /// has said it. `inner` still reads what stands there on the same line. Where its parentheses would end
    /// is a guess, so what the header lacks is the same slip as they are: their one error stands for it.
    fn header_without_parens(
        &mut self,
        said: Option<&str>,
        inner: impl FnOnce(&mut Self),
    ) -> HeaderEnd {
        let (header, at) = (self.checkpoint(), self.current_range());
        let before = self.recorded_errors();
        let own = self.header_on_line();
        if said.is_none() {
            self.error_expected(Missing::Sign("("));
        }
        let at_close = is_close(self.current());
        let is_recorded = self.error_since(header, Code::S020, at).is_some() && !at_close;
        if self.at(SyntaxKind::L_BRACE) || self.at(SyntaxKind::EOF) || self.current_break_before() {
            return HeaderEnd::Broken;
        }
        self.bare_header(inner);
        let is_right = self.recorded_errors() == before + 1;
        let own = self.header_before_word(at).or(own);
        if let Some(own) = own.filter(|_| is_recorded || said.is_some())
            && self
                .header_to_show(said.unwrap_or_default(), own.clone(), is_right)
                .is_rewritten
        {
            let from = usize::from(at.end()).min(own.end);
            self.make_part_of_error([range_usize(from, own.end)]);
        }
        HeaderEnd::Broken
    }

    /// The header read from `first` on, when the `then` or the `do` of another language stands after
    /// it. Without the parentheses, that word is part of the same mistake, as Python's `:` is.
    pub(crate) fn header_before_word(&mut self, first: TextRange) -> Option<Range<usize>> {
        // Whoever reads an `if` reads its `then`.
        let is_do = self.at_contextual_kw("do") && self.nth(1) == SyntaxKind::L_BRACE;
        if !(is_do || self.at_contextual_kw("then")) || self.current_break_before() {
            return None;
        }
        let header = first.start().into()..self.last_token_range()?.end().into();
        let word = self.current_range();
        (header.start < header.end).then(|| {
            self.make_part_of_error([word]);
            if is_do {
                let err = self.start();
                self.bump();
                err.complete(self, SyntaxKind::ERROR);
            }
            header
        })
    }

    /// Reads a header with no parentheses at the cursor, with `inner`, for a caller whose one error
    /// stands for what's wrong in it.
    pub(crate) fn bare_header(&mut self, inner: impl FnOnce(&mut Self)) {
        let ctx = self.ctx().bare_header(self.nest.len());
        self.with_ctx(ctx, |p| {
            inner(p);
            // The `)` whose `(` is the one missing.
            p.skip_extra_closes(|p, n| p.nth(n) == SyntaxKind::L_BRACE);
        });
    }

    /// The header at the cursor that lacks its parentheses, when a value stands there with the `{`
    /// of its block after it on its line, or the `:` that Python writes for one.
    pub(in crate::parser) fn header_on_line(&mut self) -> Option<Range<usize>> {
        let start = self.current_token_start();
        let end = end_on_line(self, start);
        let next = code_at(self, end);
        let has_block = next.kind == SyntaxKind::L_BRACE
            || (next.kind == SyntaxKind::COLON && !next.break_before);
        let is_whole = has_block && ends_with_value(&self.text()[start..end]);
        is_whole.then_some(start..end)
    }

    /// Makes the innermost level one that no indentation ends: it was counted at its first token,
    /// since its opening is missing, and that token may be an opening of its own, like a tag's `<`.
    pub(super) fn leave_level_unopened(&mut self) {
        let around = self.nest.iter().rev().nth(1);
        let deepest = around.and_then(|open| open.deepest_suspect);
        if let Some(level) = self.nest.last_mut() {
            level.deepest_suspect = deepest;
            if level.suspect_indent.take().is_some() {
                self.open_suspects -= 1;
            }
        }
    }

    /// The innermost open bracket (elements and type arguments don't count).
    pub(crate) fn innermost_bracket(&self) -> Option<Nest> {
        self.nest
            .iter()
            .rev()
            .map(|open| open.nest)
            .find(|n| n.close().is_some())
    }

    /// Whether the cursor stands inside a header's `(`, with only other `(` and `[` open since:
    /// there, a `{` that opens no value is the header's body (Recovery, rule 1).
    pub(crate) fn in_header_brackets(&self) -> bool {
        let around = self.nest.iter().rev().map(|open| open.nest);
        around
            .into_iter()
            .find(|nest| !matches!(nest, Nest::Paren | Nest::Bracket))
            == Some(Nest::Header)
    }

    /// Makes the innermost bracket, read as a block's `{`, a map's.
    pub(crate) fn block_is_map(&mut self) {
        if let Some(open) = self.nest.last_mut() {
            debug_assert_eq!(open.nest, Nest::Block, "only a block becomes a map");
            open.nest = Nest::Map;
        }
    }

    /// Returns `true` if the current token closes a bracket open around the cursor
    /// (Recovery rule 2: brackets are never swallowed).
    pub(crate) fn at_enclosing_close_bracket(&mut self) -> bool {
        let k = self.current();
        self.closes_enclosing_bracket(k) && !self.at_extra_close()
    }

    /// The opener of the `)`, `]` or `}` at the cursor when it closes no bracket open around it, or
    /// is one too many before those that do.
    pub(crate) fn at_stray_close(&mut self) -> Option<&'static str> {
        let close = self.current();
        (is_close(close) && (!self.closes_enclosing_bracket(close) || self.at_extra_close()))
            .then(|| opener_text(close))
    }

    /// Reports the `)`, `]` or `}` at the cursor that closes nothing, as that bracket's one error
    /// (Language specification → How to read this specification → Grammar notation), if it
    /// is one. Whatever production stopped at it, this is the error it gets: that something is missing
    /// there would be a second message for the same mistake.
    pub(crate) fn report_stray_close(&mut self) -> bool {
        let Some(opener) = self.at_stray_close() else {
            return false;
        };
        let first = self.current_range();
        let close = self.quote(first);
        // A run of them is one mistake.
        let run = self.odd_run_len();
        let run = first.cover(self.nth_range(run - 1));
        let taken_out = self.anchor(self.with_blanks_beside(run));
        if self.at_extra_close() {
            self.error_here(S148 { close });
            self.fix_last_error(Edit::safe_replace(taken_out, ""));
        } else {
            self.error_here(S022 {
                close,
                open: opener,
            });
            self.fix_last_error(Edit::unsafe_replace(taken_out, ""));
        }
        true
    }

    /// Like [`Self::at_enclosing_close_bracket`], for a closing kind already known.
    pub(super) fn closes_enclosing_bracket(&self, kind: SyntaxKind) -> bool {
        self.nest.iter().any(|open| open.nest.close() == Some(kind))
    }
}
