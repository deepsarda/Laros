//! The one count of open constructs: nesting depth, the 1,000-level limit, the brackets
//! that line-break rule 3 and recovery rule 2 look at, and a bracket's close
//! (Compiler → The front end → The parser → Where a statement ends, and → Recovery).

use std::ops::Range;

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, Code,
    messages::{S019, S020, S021, S022, S148},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{code_at, end_on_line};
use crate::parser::closes::{is_close, opener_text};
use crate::parser::indent::OpenEnd;
use crate::parser::stmt::past_parens::read_past_parens;
use crate::parser::{CompletedMarker, MAX_NESTING_DEPTH, Parser, stmt, token};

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

/// What the error of a header without its parentheses says to write.
#[derive(Debug)]
pub(crate) enum WithoutParens<'a> {
    /// Nothing: the own error of this keyword has said it.
    IsSaid(&'a str),
    /// The `(` alone.
    Add,
    /// The whole line, which starts with this keyword and has the header's own text.
    Around(&'a str),
    /// What this advice says.
    Write(Arg),
}

impl<'a> WithoutParens<'a> {
    /// The keyword of the header, where what it holds is shown as it's written.
    const fn keyword(&self) -> Option<&'a str> {
        match *self {
            Self::IsSaid(keyword) | Self::Around(keyword) => Some(keyword),
            Self::Add | Self::Write(_) => None,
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

/// How a `)`, `]` or `}` is written.
pub(crate) const fn close_text(close: SyntaxKind) -> &'static str {
    match close {
        SyntaxKind::R_PAREN => ")",
        SyntaxKind::R_BRACKET => "]",
        _ => "}",
    }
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
    /// bracket. The run never takes a close of a bracket open around it (rule 2), nor goes
    /// past a line that can start a statement (rule 3), nor, inside `(` or `[`, past a `{`
    /// or `=>` that follows the brackets, as an argument's run doesn't: there the bracket
    /// is left unclosed. A closing tag that closes nothing is reported as itself, and what
    /// follows it is part of that mistake.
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
        let close_text = close_text(close);
        if self.at_bracket_run_end() {
            let opener = self.quote(open.at);
            self.report_unclosed(
                S021 {
                    open: opener,
                    close: token(close_text),
                },
                open.at,
            );
            return false;
        }
        if !after_tag {
            self.error_expected(token(close_text));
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
        if self.at(close) {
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
            return self.header_without_parens(WithoutParens::Add, inner);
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
        let without = if keyword.starts_with('@') {
            WithoutParens::IsSaid(keyword)
        } else {
            WithoutParens::Around(keyword)
        };
        self.header_without_parens(without, inner)
    }

    /// The header at the cursor, whose `(` is missing: one error, as `without` says, and `inner`
    /// still reads what stands there on the same line. Where its parentheses would end is a guess,
    /// so what the header lacks is the same slip as they are: their one error stands for it.
    pub(crate) fn header_without_parens(
        &mut self,
        without: WithoutParens<'_>,
        inner: impl FnOnce(&mut Self),
    ) -> HeaderEnd {
        let header = self.checkpoint();
        let (at, found) = (self.current_range(), self.found());
        let before = self.recorded_errors();
        let own = self.header_on_line();
        let is_said = matches!(without, WithoutParens::IsSaid(_));
        if !is_said {
            self.error_expected(token("("));
        }
        let at_close = is_close(self.current());
        let recorded = self.error_since(header, Code::S020, at);
        let recorded = recorded.filter(|_| !at_close);
        if self.at(SyntaxKind::L_BRACE) || self.at(SyntaxKind::EOF) || self.current_break_before() {
            return HeaderEnd::Broken;
        }
        self.bare_header(inner);
        let read = self.span_since(header);
        let is_right = self.recorded_errors() == before + 1;
        let own = self.header_before_word(at).or(own);
        let keyword = without.keyword().unwrap_or_default();
        let shown = own.clone();
        let shown = shown.map(|own| self.header_to_show(keyword, own, is_right));
        let is_rewritten = shown.as_ref().is_some_and(|shown| shown.is_rewritten);
        let said = is_rewritten && (recorded.is_some() || is_said);
        if let Some(own) = own.as_ref().filter(|_| said) {
            let from = usize::from(at.end()).min(own.end);
            self.make_part_of_error([range_usize(from, own.end)]);
        }
        let advice = match without {
            WithoutParens::Around(keyword) => shown.map(|shown| shown.laros.write_instead(keyword)),
            WithoutParens::Write(advice) => Some(advice),
            WithoutParens::Add | WithoutParens::IsSaid(_) => None,
        };
        if let Some((advice, recorded)) = advice.zip(recorded) {
            // The `{ a, b }` of `names as { a, b }` is the header's too, though it ends what's seen ahead.
            let whole = own.map_or(at, |own| {
                let seen = range_usize(own.start, own.end);
                read.map_or(seen, |read| seen.cover(read))
            });
            self.replace_error(
                recorded,
                S020 {
                    expected: token("("),
                    found,
                    fix: advice,
                },
                whole,
            );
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
    fn header_on_line(&mut self) -> Option<Range<usize>> {
        let start = self.current_token_start();
        let end = end_on_line(self, start);
        let next = code_at(self, end);
        let has_block = next.kind == SyntaxKind::L_BRACE
            || (next.kind == SyntaxKind::COLON && !next.break_before);
        // After an operator, the `{` is a value's.
        let ends_value = |c: char| c.is_ascii_alphanumeric() || "_)]\"?".contains(c);
        let is_whole = has_block && end > start && self.text()[start..end].ends_with(ends_value);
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
    /// is one. Whatever production stopped at it, this is the error it gets: "expected …"
    /// or "a value is missing" at the same token would be a second message for the same
    /// mistake.
    pub(crate) fn report_stray_close(&mut self) -> bool {
        let Some(opener) = self.at_stray_close() else {
            return false;
        };
        let range = self.current_range();
        let found = self.quote(range);
        if self.at_extra_close() {
            self.error_here(S148 { close: found });
        } else {
            self.error_here(S022 {
                close: found,
                open: opener,
            });
        }
        true
    }

    /// Like [`Self::at_enclosing_close_bracket`], for a closing kind already known.
    pub(super) fn closes_enclosing_bracket(&self, kind: SyntaxKind) -> bool {
        self.nest.iter().any(|open| open.nest.close() == Some(kind))
    }
}
