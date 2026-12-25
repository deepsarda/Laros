//! The parser's token cursor: bounded lookahead over the stateless lexer, and the events
//! it writes (Compiler → The front end → The parser → Its method).
//!
//! The parser's state is private to this module and its children: [`Ctx`], the context the
//! constructs around the cursor set, changes only through [`Parser::with_ctx`]; errors are
//! recorded through `errors`; nodes are opened through [`Marker`].

mod amend;
mod broken_string;
mod bump;
mod context;
mod error_args;
mod errors;
mod expected;
mod hole;
mod hole_quote;
mod hole_value;
mod last_call;
mod late_hole;
mod marker;
mod missing_value;
mod misspelled;
mod not_copied;
mod partial;
mod placeholder;
mod progress;
mod reach;
mod repeats;
mod steps;
mod string_below;
mod tokens;

use std::collections::VecDeque;

use laros_base::FilePath;
use laros_diagnostics::Diagnostic;

use crate::SyntaxKind;
use crate::lexer::{CommentEnds, Mode};
use crate::parser::ahead::NestedStrings;
use crate::parser::closes::OddCloses;
use crate::parser::event::Event;
use crate::parser::expr::{
    BraceScans, ElementEnds, OwnNames, QuestionScans, ReadOperation, ReadStep, SpareBraces,
};
use crate::parser::foreign::RefusedTypes;
use crate::parser::indent::{IndentRecovery, LinesAhead, SuspectLog, lines_of};
use crate::parser::markup::{ClosedBrackets, CutBrackets, LateCloses, OpenElement, QuoteBelow};
use crate::parser::nesting::Open;
use crate::parser::parts::BracketScans;
use crate::parser::stmt::{ConstantScans, EarlyReturn, LastReturn};
use crate::parser::type_scan::TypeScans;

pub(in crate::parser) use amend::ErrorId;
pub(crate) use broken_string::SwallowedElse;
use broken_string::{BrokenString, SwallowedBrackets};
pub(crate) use context::{ClosingTags, CodeOf, Ctx, MarkupBody};
pub(crate) use error_args::{either, expected_found, is_junk, note, quoted, token};
use errors::Errors;
use hole::OpenHole;
pub(crate) use hole::{HoleEnd, OuterEnd};
use hole_quote::LeftOpenHoles;
pub(crate) use last_call::Call;
use late_hole::LateHoles;
pub(crate) use marker::{CompletedMarker, Marker};
pub(crate) use missing_value::missing_after;
use misspelled::MisspelledWord;
pub(super) use not_copied::NotCopied;
pub(crate) use progress::Checkpoint;
use progress::Consumed;
pub(super) use reach::CodeFrom;
pub(super) use steps::Step;
use steps::Steps;
use tokens::CachedLexed;

#[derive(Debug)]
pub(crate) struct Parser<'a> {
    /// The file being parsed: where its errors, and the code they quote, are anchored.
    file: &'a FilePath,
    text: &'a str,
    comment_ends: CommentEnds<'a>,
    offset: usize,
    /// In a one-line hole, where the line ends that it's closed on, or cut at: nothing is
    /// [read](Self::lex_text) further.
    hole_end: Option<usize>,
    /// The one-line holes open around the cursor, innermost last.
    holes: Vec<OpenHole>,
    late_holes: LateHoles,
    /// Before which quote each hole ends that was read ahead so far.
    left_open_holes: LeftOpenHoles,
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
    /// Where the cursor stood when the last item of a list [started](Self::note_item_start).
    item_start: Option<usize>,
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
    /// Where the strings read ahead so far end that stand in others.
    pub(super) nested_strings: NestedStrings,
    /// The scans after a type's name and `<` in an `@{ }` made so far.
    pub(super) constant_scans: ConstantScans,
    /// The scans after a `?` made so far.
    pub(super) question_scans: QuestionScans,
    /// The `++` or the `--` that was read last, with what it changes.
    pub(super) last_step: Option<ReadStep>,
    /// The operator between two values that was read last, of those that only JavaScript has.
    pub(super) last_operation: Option<ReadOperation>,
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
            comment_ends: CommentEnds::of(text),
            offset: 0,
            hole_end: None,
            holes: Vec::new(),
            late_holes: LateHoles::default(),
            left_open_holes: LeftOpenHoles::default(),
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
            item_start: None,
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
            nested_strings: NestedStrings::default(),
            constant_scans: ConstantScans::default(),
            question_scans: QuestionScans::default(),
            last_step: None,
            last_operation: None,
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
        (
            self.events,
            self.errors.finish(self.text, &self.line_starts),
        )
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

    pub(crate) fn start(&mut self) -> Marker {
        let pos = self.event_pos();
        let opened = self.checkpoint();
        self.push_node_event(Event::Start {
            kind: SyntaxKind::EOF,
            forward_parent: None,
        });
        Marker::new(pos, opened)
    }
}
