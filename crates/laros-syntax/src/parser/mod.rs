//! Resilient event-driven recursive-descent parser for Laros
//! (`docs/design.md:28368-28586`).

// Matching a subset of the 200+ `SyntaxKind` variants with a `_ =>` fallback is
// inherent to recursive-descent token dispatch.
#![allow(clippy::wildcard_enum_match_arm)]

mod decls;
mod event;
mod expr;
mod lookahead;
mod markup;
mod recovery;
mod stmt;

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};
use rowan::GreenNode;

use crate::lexer::{LexError, Lexed, Mode, lex, range_usize, ts};
use crate::parser::event::{Event, replay};
use crate::parser::recovery::{IndentRecovery, detect_indent_unit};
use crate::{SyntaxKind, SyntaxNode};

/// Maximum nesting depth of brackets, blocks, type arguments, elements, and holes
/// (`docs/design.md:7265, 28548`).
pub const MAX_NESTING_DEPTH: usize = 1_000;

/// One syntax error emitted by the lexer, parser, or structural validator.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SyntaxError {
    pub code: Code,
    pub range: TextRange,
    pub args: Box<[Arg]>,
    pub safe_replacement: Option<String>,
}

impl From<LexError> for SyntaxError {
    fn from(value: LexError) -> Self {
        Self {
            code: value.code,
            range: value.range,
            args: value.args,
            safe_replacement: value.safe_replacement,
        }
    }
}

/// Result of parsing a Laros source file (or snippet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parse {
    green: GreenNode,
    errors: Vec<SyntaxError>,
}

impl Parse {
    /// Creates a red [`SyntaxNode`] cursor at the root of the CST.
    #[must_use]
    pub fn syntax(&self) -> SyntaxNode {
        SyntaxNode::new_root(self.green.clone())
    }

    /// Returns all lexical and syntax errors collected during parsing.
    #[must_use]
    pub fn errors(&self) -> &[SyntaxError] {
        &self.errors
    }

    /// Formats the **entire lossless syntax tree** deterministically (every node,
    /// token, trivia piece, error node, and exact byte range) for full-tree assertions.
    #[must_use]
    pub fn dump_tree(&self) -> String {
        let root = self.syntax();
        let mut out = String::new();
        dump_node(&root, &mut out);
        out
    }
}

fn dump_node(root: &SyntaxNode, out: &mut String) {
    use std::fmt::Write as _;

    let mut stack: Vec<(usize, rowan::NodeOrToken<SyntaxNode, crate::SyntaxToken>)> =
        vec![(0, rowan::NodeOrToken::Node(root.clone()))];

    while let Some((indent, elem)) = stack.pop() {
        for _ in 0..indent {
            out.push_str("  ");
        }
        match elem {
            rowan::NodeOrToken::Node(node) => {
                let range = node.text_range();
                let _ = writeln!(
                    out,
                    "{:?}@{}..{}",
                    node.kind(),
                    u32::from(range.start()),
                    u32::from(range.end())
                );
                let start_len = stack.len();
                for child in node.children_with_tokens() {
                    stack.push((indent + 1, child));
                }
                stack[start_len..].reverse();
            }
            rowan::NodeOrToken::Token(tok) => {
                let tr = tok.text_range();
                let _ = writeln!(
                    out,
                    "{:?}@{}..{} {:?}",
                    tok.kind(),
                    u32::from(tr.start()),
                    u32::from(tr.end()),
                    tok.text()
                );
            }
        }
    }
}

/// Parses a complete `.lr` source file into a lossless CST.
#[must_use]
pub fn parse_file(text: &str) -> Parse {
    parse_with_entry(text, false, decls::parse_source_file)
}

/// Test-only entry: parses a body's statements with `...`/`…` placeholders enabled.
#[must_use]
pub fn parse_body_snippet(text: &str) -> Parse {
    parse_with_entry(text, true, |p| {
        let m = p.start();
        stmt::parse_stmt_list(p, SyntaxKind::EOF, false);
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

/// Test-only entry: parses a `match`'s arms with `...`/`…` placeholders enabled.
#[must_use]
pub fn parse_match_arms_snippet(text: &str) -> Parse {
    parse_with_entry(text, true, |p| {
        let m = p.start();
        while !p.at(SyntaxKind::EOF) {
            let before = p.offset();
            expr::parse_match_arm(p);
            p.eat(SyntaxKind::SEMI);
            p.ensure_progress(
                before,
                "unexpected token in match arm",
                "Write `Pattern => value`.",
            );
        }
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

/// Test-only entry: parses markup content with `...`/`…` placeholders enabled.
#[must_use]
pub fn parse_content_snippet(text: &str) -> Parse {
    parse_with_entry(text, true, |p| {
        let m = p.start();
        p.switch_mode(Mode::Content);
        markup::parse_content_until(p, None);
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

/// Test-only entry: parses `config { ... }` entries with `...`/`…` placeholders enabled.
#[must_use]
pub fn parse_config_snippet(text: &str) -> Parse {
    parse_with_entry(text, true, |p| {
        let m = p.start();
        decls::parse_config_entries(p, SyntaxKind::EOF);
        p.consume_eof_trivia();
        m.complete(p, SyntaxKind::SOURCE_FILE);
    })
}

fn parse_with_entry(
    text: &str,
    allow_placeholders: bool,
    entry: impl Fn(&mut Parser<'_>),
) -> Parse {
    let mut first = Parser::new(text, allow_placeholders, None);
    entry(&mut first);

    // Second-pass indentation recovery (`docs/design.md:28527-28545`):
    // Only re-runs when the first parse left at least one block/element unclosed
    // AND recorded indentation-mismatched suspects.
    if first.has_unclosed_construct && !first.suspects.is_empty() {
        let indent_unit = detect_indent_unit(text);
        let mut second = Parser::new(
            text,
            allow_placeholders,
            Some(IndentRecovery {
                suspects: first.suspects,
                indent_unit,
            }),
        );
        entry(&mut second);
        let green = replay(text, second.events);
        return Parse {
            green,
            errors: second.errors,
        };
    }

    let green = replay(text, first.events);
    Parse {
        green,
        errors: first.errors,
    }
}

/// Opening bracket kind tracked for line-break statement termination rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BracketKind {
    Paren,
    Bracket,
    BlockBrace,
    MapBrace,
}

/// Lookahead cache entry keeping both the `Lexed` result and its exact byte offsets.
#[derive(Debug, Clone)]
struct CachedLexed {
    lexed: Lexed,
    /// Byte offset where trivia starts.
    trivia_start: usize,
    /// Byte offset where the non-trivia token starts.
    token_start: usize,
    /// Byte offset immediately after the token.
    next_offset: usize,
}

pub(crate) struct Marker {
    pos: u32,
    completed: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CompletedMarker {
    pos: u32,
}

impl Marker {
    pub(crate) fn complete(mut self, p: &mut Parser<'_>, kind: SyntaxKind) -> CompletedMarker {
        self.completed = true;
        if let Event::Start {
            kind: slot_kind, ..
        } = &mut p.events[self.pos as usize]
        {
            *slot_kind = kind;
        }
        p.events.push(Event::Finish);
        CompletedMarker { pos: self.pos }
    }

    pub(crate) fn abandon(mut self, p: &mut Parser<'_>) {
        self.completed = true;
        if self.pos as usize == p.events.len() - 1 {
            p.events.pop();
        } else {
            p.events[self.pos as usize] = Event::Tombstone;
        }
    }
}

impl Drop for Marker {
    fn drop(&mut self) {
        debug_assert!(
            self.completed || std::thread::panicking(),
            "parser Marker was dropped without calling complete() or abandon()"
        );
    }
}

impl CompletedMarker {
    pub(crate) fn precede(self, p: &mut Parser<'_>) -> Marker {
        let new_pos = p.events.len() as u32;
        p.events.push(Event::Start {
            kind: SyntaxKind::EOF,
            forward_parent: None,
        });
        if let Event::Start { forward_parent, .. } = &mut p.events[self.pos as usize] {
            *forward_parent = Some(new_pos - self.pos);
        }
        Marker {
            pos: new_pos,
            completed: false,
        }
    }
}

pub(crate) struct Parser<'a> {
    text: &'a str,
    offset: usize,
    mode: Mode,
    lookahead: Vec<CachedLexed>,
    events: Vec<Event>,
    errors: Vec<SyntaxError>,
    pub(crate) allow_placeholders: bool,
    pub(crate) last_token_can_end_stmt: bool,
    pub(crate) bracket_stack: Vec<BracketKind>,
    pub(crate) open_elements: Vec<String>,
    pub(crate) nesting_depth: usize,
    /// Set if any block/bracket/element stayed unclosed at EOF (triggers pass 2).
    pub(crate) has_unclosed_construct: bool,
    /// Opening byte offsets of suspect blocks/elements collected during pass 1.
    pub(crate) suspects: Vec<usize>,
    /// Active indentation recovery plan during pass 2 (`None` during pass 1).
    indent_recovery: Option<IndentRecovery>,
    /// Monotonic count of non-EOF tokens consumed (used to suppress duplicate `S020` at the same stuck token).
    tokens_consumed: usize,
    /// `(range, tokens_consumed)` of the most recently emitted `S020` diagnostic.
    last_s020: Option<(TextRange, usize)>,
}

impl<'a> Parser<'a> {
    fn new(
        text: &'a str,
        allow_placeholders: bool,
        indent_recovery: Option<IndentRecovery>,
    ) -> Self {
        Self {
            text,
            offset: 0,
            mode: Mode::Code,
            lookahead: Vec::with_capacity(8),
            events: Vec::with_capacity(text.len() / 2 + 16),
            errors: Vec::new(),
            allow_placeholders,
            last_token_can_end_stmt: false,
            bracket_stack: Vec::new(),
            open_elements: Vec::new(),
            nesting_depth: 0,
            has_unclosed_construct: false,
            suspects: Vec::new(),
            indent_recovery,
            tokens_consumed: 0,
            last_s020: None,
        }
    }

    pub(crate) fn text(&self) -> &'a str {
        self.text
    }

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    /// Switches the active lexer mode, dropping any lookahead cached for the old mode
    /// (zero trivia lost or double-lexed since `self.offset` points right after the last
    /// consumed token).
    pub(crate) fn switch_mode(&mut self, mode: Mode) {
        if self.mode != mode {
            self.lookahead.clear();
            self.mode = mode;
        }
    }

    /// Ensures `self.lookahead[n]` is populated in the current mode.
    fn fill_lookahead(&mut self, n: usize) {
        while self.lookahead.len() <= n {
            let start = self.lookahead.last().map_or(self.offset, |c| c.next_offset);
            let lexed = lex(self.mode, self.text, ts(start));
            let trivia_len: usize = lexed.trivia.iter().map(|p| usize::from(p.len)).sum();
            let token_start = start + trivia_len;
            let next_offset = token_start + usize::from(lexed.token.len);
            self.lookahead.push(CachedLexed {
                lexed,
                trivia_start: start,
                token_start,
                next_offset,
            });
        }
    }

    pub(crate) fn nth(&mut self, n: usize) -> SyntaxKind {
        self.fill_lookahead(n);
        self.lookahead[n].lexed.token.kind
    }

    pub(crate) fn current(&mut self) -> SyntaxKind {
        self.nth(0)
    }

    pub(crate) fn nth_text(&mut self, n: usize) -> &'a str {
        self.fill_lookahead(n);
        let c = &self.lookahead[n];
        &self.text[c.token_start..c.next_offset]
    }

    pub(crate) fn current_text(&mut self) -> &'a str {
        self.nth_text(0)
    }

    pub(crate) fn nth_range(&mut self, n: usize) -> TextRange {
        self.fill_lookahead(n);
        let c = &self.lookahead[n];
        range_usize(c.token_start, c.next_offset)
    }

    pub(crate) fn current_range(&mut self) -> TextRange {
        self.nth_range(0)
    }

    pub(crate) fn current_token_start(&mut self) -> usize {
        self.fill_lookahead(0);
        self.lookahead[0].token_start
    }

    pub(crate) fn current_break_before(&mut self) -> bool {
        self.fill_lookahead(0);
        self.lookahead[0].lexed.token.break_before
    }

    /// Returns `true` if token `n` has zero trivia separating it from token `n - 1`
    /// (e.g. `>` immediately followed by `=` for `>=`, or `<` immediately followed by a tag name).
    pub(crate) fn nth_is_contiguous_with_prev(&mut self, n: usize) -> bool {
        debug_assert!(n > 0);
        self.fill_lookahead(n);
        self.lookahead[n].trivia_start == self.lookahead[n].token_start
    }

    /// Returns `true` if the current token has zero trivia before it since `self.offset`.
    pub(crate) fn current_is_contiguous(&mut self) -> bool {
        self.fill_lookahead(0);
        self.lookahead[0].trivia_start == self.lookahead[0].token_start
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

    pub(crate) fn start(&mut self) -> Marker {
        let pos = self.events.len() as u32;
        self.events.push(Event::Start {
            kind: SyntaxKind::EOF,
            forward_parent: None,
        });
        Marker {
            pos,
            completed: false,
        }
    }

    /// Consumes the current token (emitting its leading trivia and any lexer errors),
    /// optionally remapping its `SyntaxKind` (e.g. `ATTR_NAME` -> `TAG_NAME`).
    pub(crate) fn bump_remap(&mut self, remap: Option<SyntaxKind>) {
        self.fill_lookahead(0);
        let cached = self.lookahead.remove(0);

        for piece in &cached.lexed.trivia {
            self.events.push(Event::Trivia {
                kind: piece.kind,
                len: piece.len,
            });
        }
        for err in cached.lexed.errors {
            self.errors.push(err.into());
        }

        let kind = remap.unwrap_or(cached.lexed.token.kind);
        let len = cached.lexed.token.len;
        if kind != SyntaxKind::EOF {
            if kind == SyntaxKind::PLACEHOLDER && !self.allow_placeholders {
                self.error_at(
                    Code::S020,
                    range_usize(cached.token_start, cached.next_offset),
                    [
                        Arg::Text("`...` isn't valid Laros code".into()),
                        Arg::Text("Replace `...` with real code or `todo()`.".into()),
                    ],
                );
            }
            self.events.push(Event::Token { kind, len });
            self.last_token_can_end_stmt = kind.can_end_statement();
            self.tokens_consumed += 1;
        }
        self.offset = cached.next_offset;
    }

    pub(crate) fn bump(&mut self) {
        self.bump_remap(None);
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
        if self.offset < self.text.len() {
            self.fill_lookahead(0);
            if self.lookahead[0].lexed.token.kind == SyntaxKind::EOF {
                self.bump();
            }
        }
        if self.offset < self.text.len() {
            // Switch to Code mode if any remaining bytes exist (defensive lossless guarantee).
            self.switch_mode(Mode::Code);
            while self.offset < self.text.len() {
                if self.at(SyntaxKind::EOF) {
                    self.bump();
                    break;
                }
                let m = self.start();
                self.bump();
                m.complete(self, SyntaxKind::ERROR);
            }
        }
    }

    pub(crate) fn error_at(&mut self, code: Code, range: TextRange, args: impl Into<Box<[Arg]>>) {
        if code == Code::S020 {
            if self.last_s020 == Some((range, self.tokens_consumed)) {
                return;
            }
            self.last_s020 = Some((range, self.tokens_consumed));
        }
        self.errors.push(SyntaxError {
            code,
            range,
            args: args.into(),
            safe_replacement: None,
        });
    }

    pub(crate) fn error_here(&mut self, code: Code, args: impl Into<Box<[Arg]>>) {
        let range = self.current_range();
        self.error_at(code, range, args);
    }

    pub(crate) fn expect(&mut self, kind: SyntaxKind, desc: &str) -> bool {
        if self.eat(kind) {
            return true;
        }
        let found = self.current_text();
        let msg = if self.at(SyntaxKind::EOF) {
            format!("expected {desc}, found end of file")
        } else {
            format!("expected {desc}, found `{found}`")
        };
        let fix = format!("Add {desc} here.");
        self.error_here(Code::S020, [Arg::Text(msg.into()), Arg::Text(fix.into())]);
        false
    }

    /// Wraps a single unexpected token into an `ERROR` node with `S020`.
    pub(crate) fn error_bump(&mut self, msg: &str, fix: &str) {
        if self.at(SyntaxKind::EOF) {
            return;
        }
        let m = self.start();
        self.error_here(Code::S020, [Arg::Text(msg.into()), Arg::Text(fix.into())]);
        self.bump();
        m.complete(self, SyntaxKind::ERROR);
    }

    pub(crate) fn nth_break_before(&mut self, n: usize) -> bool {
        let _ = self.nth(n);
        self.lookahead[n].lexed.token.break_before
    }
}
