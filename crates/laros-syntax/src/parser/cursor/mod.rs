//! The parser's token cursor: bounded lookahead over the stateless lexer, and the events
//! it writes (Compiler → The front end → The parser → Its method).
//!
//! The parser's state is private to this module and its children: [`Ctx`], the context the
//! constructs around the cursor set, changes only through [`Parser::with_ctx`]; errors are
//! recorded through `errors`; nodes are opened through [`Marker`].

mod broken_string;
mod context;
mod error_args;
mod errors;
mod hole;
mod last_call;
mod late_hole;
mod marker;
mod missing_value;
mod misspelled;
mod not_copied;
mod partial;
mod placeholder;
mod progress;
mod quiet;
mod reach;
mod steps;

use std::collections::VecDeque;

use laros_base::{FilePath, TextRange};
use laros_diagnostics::Diagnostic;

use crate::SyntaxKind;
use crate::lexer::{Lexed, Mode, range_usize};
use crate::parser::closes::{OddCloses, is_close};
use crate::parser::event::Event;
use crate::parser::expr::{BraceScans, ElementEnds, OwnNames, QuestionScans, SpareBraces};
use crate::parser::foreign::RefusedTypes;
use crate::parser::indent::{IndentRecovery, LinesAhead, SuspectLog, lines_of};
use crate::parser::markup::{ClosedBrackets, CutBrackets, LateCloses, OpenElement, QuoteBelow};
use crate::parser::nesting::Open;
use crate::parser::parts::BracketScans;
use crate::parser::stmt::{ConstantScans, EarlyReturn, LastReturn};
use crate::parser::type_scan::TypeScans;

pub(crate) use broken_string::SwallowedElse;
use broken_string::{BrokenString, SwallowedBrackets};
pub(crate) use context::{ClosingTags, CodeOf, Ctx, MarkupBody};
pub(crate) use error_args::{either, expected_found, is_junk, note, quoted, token};
use errors::Errors;
pub(super) use errors::is_whole_comment;
use hole::OpenHole;
pub(crate) use hole::{HoleEnd, OuterEnd};
pub(crate) use last_call::Call;
use late_hole::LateHoles;
pub(crate) use marker::{CompletedMarker, Marker};
pub(crate) use missing_value::missing_after;
use misspelled::MisspelledWord;
pub(super) use not_copied::NotCopied;
pub(crate) use progress::Checkpoint;
use progress::Consumed;
pub(crate) use quiet::Swallowed;
pub(super) use reach::CodeFrom;
pub(super) use steps::Step;
use steps::Steps;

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

impl CachedLexed {
    /// The token's text.
    fn range(&self) -> TextRange {
        range_usize(
            self.token_start,
            self.token_start + usize::from(self.lexed.token.len),
        )
    }

    /// Whether the token is one that a string left open swallowed: its text is the string's, before
    /// the cursor.
    const fn is_swallowed(&self) -> bool {
        self.token_start < self.trivia_start
    }
}

#[derive(Debug)]
pub(crate) struct Parser<'a> {
    /// The file being parsed: where its errors, and the code they quote, are anchored.
    file: &'a FilePath,
    text: &'a str,
    offset: usize,
    /// In a one-line hole, where its line ends: nothing is [read](Self::lex_text) further.
    hole_end: Option<usize>,
    /// The one-line holes open around the cursor, innermost last.
    holes: Vec<OpenHole>,
    late_holes: LateHoles,
    mode: Mode,
    lookahead: VecDeque<CachedLexed>,
    events: Vec<Event>,
    errors: Errors,
    /// Whether `...` and `…` stand for code left out: only for an example's text.
    allow_placeholders: bool,
    pub(crate) last_token_can_end_stmt: bool,
    /// Every counted opening around the cursor, innermost last
    /// (Compiler → The front end → The parser → Recovery, "Nesting stops at 1,000 levels").
    pub(super) nest: Vec<Open>,
    /// Set once the construct at the deepest allowed level has reported `S019`, so a
    /// second too-deep opening in it (the `{` after an `if`'s `(`) adds no other.
    pub(super) too_deep_reported: bool,
    /// Where each line of the text starts.
    pub(super) line_starts: Vec<usize>,
    /// How wide the indentation of each of those lines is.
    pub(super) line_indents: Vec<usize>,
    ctx: Ctx,
    /// Where the last complete tag ended. A `<` right there, directly followed by a name,
    /// starts another tag (Language specification → Markup → Modes → Where a tag can
    /// start, rule 1).
    tag_end: Option<usize>,
    /// Where the cursor stood when its line was told to be [one of its own](Self::at_own_line).
    own_line: Option<usize>,
    /// The elements open around the cursor, innermost last.
    pub(crate) open_elements: Vec<OpenElement>,
    /// The late closes of content that no element is open around.
    pub(super) late_closes: LateCloses,
    /// The brackets that the last closing tag to end the code around it left open.
    pub(super) cut_brackets: CutBrackets,
    /// The brackets that close on their line, of the line whose attributes' values were read last.
    pub(super) closed_brackets: ClosedBrackets,
    /// What the first parse records for a second one (Recovery, rule 4).
    pub(super) suspect_log: SuspectLog,
    /// The second parse's plan (`None` in the first parse).
    pub(super) indent_recovery: Option<IndentRecovery>,
    /// How many suspects are open around the cursor in the second parse: while any is,
    /// a line that ends one reads as the end of the text.
    pub(super) open_suspects: usize,
    /// In the second parse, the lines `lookahead` reaches.
    pub(super) lines_ahead: LinesAhead,
    /// The long scans over types made so far.
    pub(super) type_scans: TypeScans,
    /// The types refused for a `?` too many so far, that no other holds.
    pub(super) refused_types: RefusedTypes,
    /// The scans over braces in headers made so far.
    pub(super) brace_scans: BraceScans,
    /// Where the brackets read ahead so far end, that may take a value apart.
    pub(super) bracket_scans: BracketScans,
    /// The names that the file declares or imports.
    pub(super) own_names: OwnNames<'a>,
    /// How many constructs were open at each list of a `match`'s arms around the cursor.
    pub(super) arm_lists: Vec<usize>,
    /// How many `}`s close nothing and weren't skipped, in the code whose `match`es asked.
    pub(super) spare_braces: SpareBraces,
    /// Where the elements read ahead so far end.
    pub(super) element_ends: ElementEnds,
    /// The scans after a type's name and `<` in an `@{ }` made so far.
    pub(super) constant_scans: ConstantScans,
    /// The scans after a `?` made so far.
    pub(super) question_scans: QuestionScans,
    /// The `"` found last below a quoted attribute value's line.
    pub(super) quote_below: QuoteBelow,
    /// What was found of the closes that no bracket of their kind waits for.
    pub(super) odd_closes: OddCloses,
    /// Set while a construct is skipped, whose own brackets `nest` doesn't hold: a close then
    /// always reads as it's written.
    pub(super) reads_closes_as_written: bool,
    /// Whether the text is code of a fix line, read only to see whether it's right.
    pub(super) reads_back: bool,
    /// The string left open whose end the cursor stands at.
    broken_string: Option<BrokenString>,
    /// The brackets in the text of the string left open last.
    swallowed: SwallowedBrackets,
    /// The word read last as the keyword it misspells.
    misspelled: Option<MisspelledWord>,
    /// The refused `return`s that nothing stands below yet, as far as the statements are read.
    pub(super) early_returns: Vec<EarlyReturn>,
    /// The refused `return`s that stand last in the block of a value, as far as it's read.
    pub(super) last_returns: Vec<LastReturn>,
    /// The tokens consumed so far (an error said at a token is said once while none is).
    consumed: Consumed,
    /// How long the parser has gone on without moving the cursor.
    steps: Steps,
}

impl<'a> Parser<'a> {
    pub(super) fn new(
        file: &'a FilePath,
        text: &'a str,
        allow_placeholders: bool,
        indent_recovery: Option<IndentRecovery>,
    ) -> Self {
        let (line_starts, line_indents) = lines_of(text);
        Self {
            file,
            text,
            offset: 0,
            hole_end: None,
            holes: Vec::new(),
            late_holes: LateHoles::default(),
            mode: Mode::Code,
            lookahead: VecDeque::with_capacity(8),
            events: Vec::with_capacity(text.len() / 2 + 16),
            errors: Errors::default(),
            allow_placeholders,
            last_token_can_end_stmt: false,
            nest: Vec::new(),
            too_deep_reported: false,
            line_starts,
            line_indents,
            ctx: Ctx::default(),
            tag_end: None,
            own_line: None,
            open_elements: Vec::new(),
            late_closes: LateCloses::default(),
            cut_brackets: CutBrackets::default(),
            closed_brackets: ClosedBrackets::default(),
            suspect_log: SuspectLog::default(),
            indent_recovery,
            open_suspects: 0,
            lines_ahead: LinesAhead::default(),
            type_scans: TypeScans::default(),
            refused_types: RefusedTypes::default(),
            brace_scans: BraceScans::default(),
            bracket_scans: BracketScans::default(),
            own_names: OwnNames::default(),
            arm_lists: Vec::new(),
            spare_braces: SpareBraces::default(),
            element_ends: ElementEnds::default(),
            constant_scans: ConstantScans::default(),
            question_scans: QuestionScans::default(),
            quote_below: QuoteBelow::default(),
            odd_closes: OddCloses::default(),
            reads_closes_as_written: false,
            reads_back: false,
            broken_string: None,
            swallowed: SwallowedBrackets::default(),
            misspelled: None,
            early_returns: Vec::new(),
            last_returns: Vec::new(),
            consumed: Consumed::default(),
            steps: Steps::for_text(text),
        }
    }

    /// Ends parsing, handing over the event list and the errors found.
    pub(super) fn finish(self) -> (Vec<Event>, Vec<Diagnostic>) {
        (self.events, self.errors.finish(self.text))
    }

    /// Records that a complete tag ends at the cursor.
    pub(crate) fn note_tag_end(&mut self) {
        self.tag_end = Some(self.offset);
    }

    /// Whether the last token taken ends a tag, so a word after it is text.
    pub(crate) fn after_tag(&self) -> bool {
        self.tag_end == Some(self.offset)
    }

    /// Whether the cursor stands at the `<` of a tag, right after a
    /// complete tag. Markup is never compared, so that `<` starts another tag, never
    /// less-than or type arguments (Language specification → Markup → Modes → Where a tag
    /// can start, rule 1).
    pub(crate) fn at_tag_after_tag(&mut self) -> bool {
        self.after_tag() && self.at_tag_start()
    }

    fn event_pos(&self) -> u32 {
        u32::try_from(self.events.len()).expect("event count fits in u32")
    }

    pub(crate) fn file(&self) -> &'a FilePath {
        self.file
    }

    pub(crate) fn text(&self) -> &'a str {
        self.text
    }

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(super) fn set_offset(&mut self, offset: usize) {
        self.drop_lookahead();
        self.offset = offset;
    }

    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    /// Switches the active lexer mode, dropping any lookahead cached for the old mode
    /// (zero trivia lost or double-lexed since `self.offset` points right after the last
    /// consumed token).
    ///
    /// A `/*` left open that a mistake was left to is read first. In `<p>@if (a /* b</p>` the
    /// missing `)` is that comment's, and to markup, which goes on after the `@if`, a `/*` is text,
    /// so nothing would be an error.
    pub(crate) fn switch_mode(&mut self, mode: Mode) {
        if self.mode != mode {
            if self.left_to_waiting_comment() {
                self.bump_trivia();
            }
            self.drop_lookahead();
            self.mode = mode;
        }
    }

    /// Forgets the tokens lexed ahead of the cursor: what follows it is to be lexed otherwise.
    fn drop_lookahead(&mut self) {
        self.lookahead.clear();
        self.lines_ahead = LinesAhead::default();
    }

    /// Ensures `self.lookahead[n]` is populated in the current mode.
    pub(super) fn fill_lookahead(&mut self, n: usize) {
        self.count_step(Step::Look);
        if let Some(brace) = self.offered_brace() {
            self.lookahead.push_back(brace);
        }
        while self.lookahead.len() <= n {
            let last = self.lookahead.back();
            if last.is_some_and(|c| c.lexed.token.kind == SyntaxKind::EOF) {
                self.count_step(Step::PastEnd);
            }
            let start = last.map_or(self.offset, |c| c.next_offset);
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
    pub(super) fn raw_token(&mut self, n: usize) -> (SyntaxKind, usize, bool) {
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
    pub(super) fn nth_offset(&mut self, n: usize) -> usize {
        self.fill_lookahead(n);
        self.lookahead[n].token_start
    }

    /// The index of the first lookahead token that starts at `offset` or after it.
    pub(super) fn nth_at_offset(&mut self, offset: usize) -> usize {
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

    pub(crate) fn start(&mut self) -> Marker {
        let pos = self.event_pos();
        let opened = self.checkpoint();
        self.push_node_event(Event::Start {
            kind: SyntaxKind::EOF,
            forward_parent: None,
        });
        Marker::new(pos, opened)
    }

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
            self.record_token_error(err);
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
    }

    pub(crate) fn bump(&mut self) {
        self.bump_remap(None);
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
                self.record_token_error(err);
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
                let m = self.start();
                self.bump();
                m.complete(self, SyntaxKind::ERROR);
            }
        }
    }
}
