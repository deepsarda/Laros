//! Indentation, as a hint, on a second parse (Compiler → 10. The front end → The parser →
//! Recovery, rule 4).
//!
//! The first parse records suspects: each opening it left unclosed, at the end of the text
//! or met by a close further out, and, inside those, each opening whose close stands at
//! another indentation than its opening line. When it left something unclosed, the text is
//! parsed again, and there a suspect ends at the first line below it whose first token
//! stands at or left of its opening line's indentation. Code inside the suspect reads that
//! line as the end of the text, so whatever is still open there ends as it would at the end
//! of the file, the suspect with one error at its opening, and the line goes to the parent.
//! The close of the suspect, or of a construct open inside it, standing at the suspect's own
//! indentation, closes as usual; one further left is the parent's.
//!
//! Markup text is one token across lines, so an element's content finds the line itself
//! ([`Parser::try_split_markup_text_for_suspect`]); every other line is found here, at the
//! token that starts it ([`Parser::past_suspect_end`]).

use std::collections::VecDeque;

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::{Mode, line_break_at, tag_name_len};
use crate::parser::Parser;
use crate::parser::nesting::{Nest, Open};

/// The second parse's plan: the suspects the first found.
#[derive(Debug, Clone)]
pub(super) struct IndentRecovery {
    /// Where each suspect opens, sorted.
    pub(super) suspects: Vec<usize>,
}

/// How the first parse saw an opening end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum OpenEnd {
    /// At its close, on a line indented as its opening line is.
    #[default]
    Closed,
    /// At its close, on a line indented otherwise: a suspect when it's inside an opening
    /// left unclosed.
    ClosedAtOtherIndent,
    /// Without its close: a suspect, and the call for a second parse.
    Unclosed,
}

/// What the first parse records for the second.
#[derive(Debug, Default)]
pub(super) struct SuspectLog {
    /// The suspects found so far.
    found: Vec<usize>,
    /// Openings closed at another indentation, not yet known to be inside one left
    /// unclosed. Each opening's own start in this list is its [`Open::candidates_from`].
    candidates: Vec<usize>,
    /// Set once an opening stays unclosed.
    any_unclosed: bool,
}

/// The lines the lookahead reaches in the second parse, and whether one ends a suspect. Asking
/// it of a token takes no walk over the tokens before it, so a far lookahead costs one step for
/// each token it reads.
#[derive(Debug, Default)]
pub(super) struct LinesAhead {
    lines: VecDeque<Line>,
    /// How many of `lines` are known not to end a suspect open now.
    inside: usize,
    /// Where the line after those starts, once it's known to end one.
    end: Option<usize>,
}

/// A line, by its first token.
#[derive(Debug, Clone, Copy)]
struct Line {
    first: SyntaxKind,
    /// Where that token starts.
    at: usize,
    /// The line's indentation, as a width.
    indent: usize,
}

impl LinesAhead {
    /// Forgets what the lines are to the suspects: a construct opened or closed.
    fn ask_again(&mut self) {
        self.inside = 0;
        self.end = None;
    }

    /// Drops the lines that start before `cursor`.
    fn drop_before(&mut self, cursor: usize) {
        while self.lines.front().is_some_and(|line| line.at < cursor) {
            self.lines.pop_front();
            self.inside = self.inside.saturating_sub(1);
        }
        self.end = self.end.filter(|&end| end >= cursor);
    }
}

impl Parser<'_> {
    /// The counted opening `nest`, whose opening token is at `at`, as it goes on the stack:
    /// in the second parse a suspect knows its opening line's indentation.
    pub(super) fn open_entry(&mut self, nest: Nest, at: TextRange) -> Open {
        let start = usize::from(at.start());
        let suspect_indent = self
            .is_suspect(start)
            .then(|| self.line_indent_width(start));
        if suspect_indent.is_some() {
            self.open_suspects += 1;
        }
        self.lines_ahead.ask_again();
        let around = self.nest.last().and_then(|open| open.deepest_suspect);
        Open {
            nest,
            at,
            end: OpenEnd::Closed,
            candidates_from: self.suspect_log.candidates.len(),
            suspect_indent,
            deepest_suspect: around.max(suspect_indent),
        }
    }

    /// Takes `open` off the stack's books. In the first parse an opening left unclosed is a
    /// suspect, with every candidate inside it; one closed at another indentation is a
    /// candidate for the openings around it.
    pub(super) fn close_entry(&mut self, open: Open) {
        self.lines_ahead.ask_again();
        if open.suspect_indent.is_some() {
            self.open_suspects -= 1;
        }
        if self.indent_recovery.is_some() {
            return;
        }
        let start = usize::from(open.at.start());
        let log = &mut self.suspect_log;
        match open.end {
            OpenEnd::Unclosed => {
                log.found.push(start);
                let from = open.candidates_from.min(log.candidates.len());
                let inside: Vec<usize> = log.candidates.drain(from..).collect();
                log.found.extend(inside);
            }
            OpenEnd::ClosedAtOtherIndent => log.candidates.push(start),
            OpenEnd::Closed => {}
        }
    }

    /// Records, in the first parse, that the opening at `open` stays unclosed.
    pub(crate) fn note_unclosed(&mut self, open: usize) {
        if self.indent_recovery.is_some() {
            return;
        }
        self.suspect_log.any_unclosed = true;
        match self.open_entry_at(open) {
            Some(entry) => entry.end = OpenEnd::Unclosed,
            None => self.suspect_log.found.push(open),
        }
    }

    /// Records, in the first parse, that the opening at `open` closes at the token at
    /// `close`: when that line is indented otherwise, it's a candidate.
    pub(crate) fn note_close(&mut self, open: usize, close: usize) {
        if self.indent_recovery.is_some() {
            return;
        }
        if self.line_indent_width(open) == self.line_indent_width(close) {
            return;
        }
        if let Some(entry) = self.open_entry_at(open)
            && entry.end == OpenEnd::Closed
        {
            entry.end = OpenEnd::ClosedAtOtherIndent;
        }
    }

    /// The innermost opening on the stack whose opening token starts at `open`.
    fn open_entry_at(&mut self, open: usize) -> Option<&mut Open> {
        self.nest
            .iter_mut()
            .rev()
            .find(|entry| usize::from(entry.at.start()) == open)
    }

    /// The suspects the second parse may end by indentation, sorted, when the first parse
    /// left something unclosed; `None` when one parse is enough.
    pub(super) fn second_pass_suspects(&mut self) -> Option<Vec<usize>> {
        let log = std::mem::take(&mut self.suspect_log);
        if !log.any_unclosed || log.found.is_empty() {
            return None;
        }
        let mut suspects = log.found;
        suspects.sort_unstable();
        suspects.dedup();
        Some(suspects)
    }

    /// Whether lookahead token `n`, or one before it, starts a line that ends a suspect
    /// open around the cursor: the second parse reads it, and all after it, as the end of
    /// the text. Only code is read by lines: a string's text, markup and CSS never are.
    pub(super) fn past_suspect_end(&mut self, n: usize) -> bool {
        let at = self.nth_offset(n);
        self.suspect_end_up_to(at).is_some()
    }

    /// Where the first line starts that ends a suspect open around the cursor, if it's at or
    /// before `at`, where a lookahead token starts.
    pub(super) fn suspect_end_up_to(&mut self, at: usize) -> Option<usize> {
        if self.open_suspects == 0 || self.mode() != Mode::Code {
            return None;
        }
        self.lines_ahead.drop_before(self.offset());
        while self.lines_ahead.end.is_none()
            && let Some(&line) = self.lines_ahead.lines.get(self.lines_ahead.inside)
            && line.at <= at
        {
            if self.ends_open_suspect(line) {
                self.lines_ahead.end = Some(line.at);
            } else {
                self.lines_ahead.inside += 1;
            }
        }
        self.lines_ahead.end.filter(|&end| end <= at)
    }

    /// In the second parse, notes the line that the token of kind `first` at `at`, just lexed,
    /// starts.
    pub(super) fn note_line_ahead(&mut self, first: SyntaxKind, at: usize) {
        if self.indent_recovery.is_some() {
            let indent = self.line_indent_width(at);
            self.lines_ahead.lines.push_back(Line { first, at, indent });
        }
    }

    /// Whether the line whose first token, of kind `first`, is at `at` ends a suspect in the second
    /// parse: one open around the cursor, or the block opened at `opened_at`, which isn't yet.
    pub(super) fn line_ends_suspect_at(
        &mut self,
        opened_at: usize,
        first: SyntaxKind,
        at: usize,
    ) -> bool {
        let indent = self.line_indent_width(at);
        if self.open_suspects > 0 && self.ends_open_suspect(Line { first, at, indent }) {
            return true;
        }
        let own = self.line_indent_width(opened_at);
        self.is_suspect(opened_at)
            && (indent < own || (indent == own && first != SyntaxKind::R_BRACE))
    }

    /// Whether `line` starts at or left of an open suspect's opening line, and not with a close
    /// standing at that suspect's own indentation.
    fn ends_open_suspect(&self, line: Line) -> bool {
        let Line { first, indent, .. } = line;
        let deepest = self.nest.last().and_then(|open| open.deepest_suspect);
        if first == SyntaxKind::EOF || deepest.is_none_or(|deepest| indent > deepest) {
            return false;
        }
        let Some(ended) = self
            .nest
            .iter()
            .rposition(|open| open.suspect_indent.is_some_and(|own| indent <= own))
        else {
            return false;
        };
        let at_own_indent = self.nest[ended].suspect_indent == Some(indent);
        let closes_inside = self.nest[ended..]
            .iter()
            .any(|open| open.nest.closing_kind() == Some(first));
        !(at_own_indent && closes_inside)
    }

    /// During pass 2, returns `true` if `open_offset` is a suspect element and the current
    /// token begins a new line at or left of its opening line's indentation, and isn't its
    /// closing tag standing at that indentation.
    pub(crate) fn should_close_suspect_by_indent(
        &mut self,
        open_offset: usize,
        matching_close: SyntaxKind,
    ) -> bool {
        if !self.is_suspect(open_offset) || !self.current_break_before() || self.at(SyntaxKind::EOF)
        {
            return false;
        }
        let open_indent = self.line_indent_width(open_offset);
        let cur_start = self.current_token_start();
        let cur_indent = self.line_indent_width(cur_start);
        cur_indent < open_indent || (cur_indent == open_indent && !self.at(matching_close))
    }

    /// During pass 2, whether the current token, a close, starts a line at the indentation of the
    /// suspect that opens at `open_offset`: there it closes the suspect, whatever is open in it.
    pub(crate) fn closes_suspect_at_its_indent(&mut self, open_offset: usize) -> bool {
        self.is_suspect(open_offset) && self.current_break_before() && {
            let close = self.current_token_start();
            self.line_indent_width(close) == self.line_indent_width(open_offset)
        }
    }

    /// During pass 2, checks if a suspect element's current `MARKUP_TEXT` token spans
    /// across a newline onto a line at or left of `open_offset`'s indentation that isn't its
    /// own closing tag standing at that indentation. If so, emits only the text before that
    /// line, moves the cursor there, and returns `true` so the element closes and the
    /// parent parses the line.
    pub(crate) fn try_split_markup_text_for_suspect(&mut self, open_offset: usize) -> bool {
        if !self.is_suspect(open_offset) || !self.at(SyntaxKind::MARKUP_TEXT) {
            return false;
        }
        let range = self.current_range();
        let (token_start, token_end) = (usize::from(range.start()), usize::from(range.end()));

        let open_indent = self.line_indent_width(open_offset);
        let text = self.text();
        let bytes = text.as_bytes();
        // The element's text ends with its last line that holds anything: blank lines
        // before the line that ends it stay outside it, as the line break after its last
        // line does.
        let mut blank_run_cut: Option<usize> = None;
        for pos in token_start..token_end {
            if bytes[pos] != b'\n' {
                continue;
            }
            let line_cut = if pos > token_start && bytes[pos - 1] == b'\r' {
                pos - 1
            } else {
                pos
            };
            let cut_pos = *blank_run_cut.get_or_insert(line_cut);
            let first_non_ws = pos
                + 1
                + bytes[pos + 1..]
                    .iter()
                    .take_while(|&&b| b == b' ' || b == b'\t')
                    .count();
            if first_non_ws >= bytes.len() || line_break_at(bytes, first_non_ws) {
                continue;
            }
            let is_matching_close = text[first_non_ws..].strip_prefix("</").is_some_and(|rest| {
                let (name, after) = rest.split_at(tag_name_len(rest, 0));
                let element = self.open_elements.last();
                element.is_some_and(|open| open.is_closed_by(name))
                    && (after.is_empty() || after.starts_with(['>', ' ', '\t', '\r', '\n']))
            });
            let indent = self.line_indent_width(first_non_ws);
            if indent < open_indent || (indent == open_indent && !is_matching_close) {
                self.bump_prefix(SyntaxKind::MARKUP_TEXT, cut_pos - token_start);
                return true;
            }
            blank_run_cut = None;
        }
        false
    }

    /// Whether the second parse reads the opening at `open_offset` as a suspect.
    fn is_suspect(&self, open_offset: usize) -> bool {
        self.indent_recovery
            .as_ref()
            .is_some_and(|plan| plan.suspects.binary_search(&open_offset).is_ok())
    }

    /// The indentation of the line holding `byte_offset`, as a width: its spaces and tabs,
    /// each one column. Indentation is only ever compared, so two lines indented
    /// differently never read as indented alike, whatever the file's step. Of a place inside the
    /// indentation, it's the width before it.
    pub(super) fn line_indent_width(&mut self, byte_offset: usize) -> usize {
        let clamped = byte_offset.min(self.text().len());
        let line = self.next_line(clamped).saturating_sub(1);
        self.line_indents[line].min(clamped - self.line_starts[line])
    }

    /// Where the line holding the cursor ends: at its line break, or at the end of the text.
    pub(super) fn end_of_line(&mut self) -> usize {
        self.end_of_line_at(self.offset())
    }

    /// Where the line holding byte `at` ends, as [`Self::end_of_line`] says of the cursor's.
    pub(super) fn end_of_line_at(&mut self, at: usize) -> usize {
        let text = self.text();
        let next = self.next_line(at);
        let Some(&next_start) = self.line_starts.get(next) else {
            return text.len();
        };
        let line = &text[at..next_start];
        let line = line.strip_suffix('\n').unwrap_or(line);
        at + line.strip_suffix('\r').unwrap_or(line).len()
    }

    /// The index in `line_starts` of the line after the one holding `byte_offset`. Line starts and
    /// the lines' indentations are found once per parse, so each lookup is a binary search, never a
    /// scan, however long the line or its indentation is.
    pub(super) fn next_line(&mut self, byte_offset: usize) -> usize {
        if self.line_starts.is_empty() {
            let text = self.text();
            self.line_starts = std::iter::once(0)
                .chain(text.match_indices('\n').map(|(i, _)| i + 1))
                .collect();
            let is_blank = |&&b: &&u8| b == b' ' || b == b'\t';
            let indent = |&at: &usize| text.as_bytes()[at..].iter().take_while(is_blank).count();
            self.line_indents = self.line_starts.iter().map(indent).collect();
        }
        self.line_starts
            .partition_point(|&start| start <= byte_offset)
    }
}
