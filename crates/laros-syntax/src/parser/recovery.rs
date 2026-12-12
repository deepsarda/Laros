//! Parser error recovery, nesting limits, and pass-2 indentation recovery
//! (`docs/design.md:28486-28564`).

use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::lexer::ts;
use crate::parser::event::Event;
use crate::parser::{BracketKind, MAX_NESTING_DEPTH, Parser};

/// Active second-pass indentation recovery configuration.
#[derive(Debug, Clone)]
pub(super) struct IndentRecovery {
    /// Byte offsets of suspect `{` or `<tag>` openings whose close should be
    /// inferred at the first dedented line.
    pub(super) suspects: Vec<usize>,
    pub(super) indent_unit: usize,
}

impl Parser<'_> {
    /// Checks whether entering a nested construct would exceed [`MAX_NESTING_DEPTH`].
    ///
    /// If so, reports `S019` and consumes balanced tokens up to the matching close
    /// with a non-recursive counter loop (`docs/design.md:28548`), returning `true`.
    pub(crate) fn check_and_skip_excess_nesting(
        &mut self,
        open: SyntaxKind,
        close: SyntaxKind,
    ) -> bool {
        if self.nesting_depth < MAX_NESTING_DEPTH {
            return false;
        }
        let m = self.start();
        self.error_here(Code::S019, []);
        let mut depth = 0usize;
        while !self.at(SyntaxKind::EOF) {
            let k = self.current();
            self.bump();
            if k == open {
                depth += 1;
            } else if k == close {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    break;
                }
            }
        }
        m.complete(self, SyntaxKind::ERROR);
        true
    }

    /// Records a suspect opening offset during pass 1 for potential pass-2 indentation recovery.
    pub(crate) fn note_suspect_if_indented_mismatch(
        &mut self,
        open_offset: usize,
        close_offset: usize,
    ) {
        if self.indent_recovery.is_some() {
            return;
        }
        let open_indent = line_indent_cols(self.text, open_offset);
        let close_indent = line_indent_cols(self.text, close_offset);
        if close_indent != open_indent {
            self.suspects.push(open_offset);
        }
    }

    /// During pass 2, returns `true` if `open_offset` is a suspect and the current token
    /// begins a new line at or left of `open_offset`'s indentation (and isn't the matching close).
    pub(crate) fn should_close_suspect_by_indent(
        &mut self,
        open_offset: usize,
        matching_close: SyntaxKind,
    ) -> bool {
        let indent_unit = match &self.indent_recovery {
            Some(rec) if rec.suspects.contains(&open_offset) => rec.indent_unit,
            _ => return false,
        };
        if !self.current_break_before() || self.at(matching_close) || self.at(SyntaxKind::EOF) {
            return false;
        }
        let open_steps = line_indent_steps(self.text, open_offset, indent_unit);
        let cur_start = self.current_token_start();
        let cur_steps = line_indent_steps(self.text, cur_start, indent_unit);
        cur_steps <= open_steps
    }

    /// During pass 2, checks if a suspect element's current `MARKUP_TEXT` token spans
    /// across a newline onto a dedented line (at or left of `open_offset`'s indentation)
    /// that isn't its own matching closing tag. If so, emits only the text before that
    /// newline, rewinds `self.offset` to the newline, and returns `true` so the element
    /// closes cleanly and the parent parses the dedented line.
    pub(crate) fn try_split_markup_text_for_suspect(
        &mut self,
        open_offset: usize,
        expected_tag: &str,
    ) -> bool {
        let indent_unit = match &self.indent_recovery {
            Some(rec) if rec.suspects.contains(&open_offset) => rec.indent_unit,
            _ => return false,
        };
        self.fill_lookahead(0);
        let token_start = self.lookahead[0].token_start;
        let next_offset = self.lookahead[0].next_offset;
        if self.lookahead[0].lexed.token.kind != SyntaxKind::MARKUP_TEXT {
            return false;
        }

        let open_steps = line_indent_steps(self.text, open_offset, indent_unit);
        let bytes = self.text.as_bytes();
        let mut pos = token_start;
        while pos < next_offset {
            if bytes[pos] == b'\n' {
                let cut_pos = if pos > token_start && bytes[pos - 1] == b'\r' {
                    pos - 1
                } else {
                    pos
                };
                let mut first_non_ws = pos + 1;
                while first_non_ws < bytes.len()
                    && (bytes[first_non_ws] == b' ' || bytes[first_non_ws] == b'\t')
                {
                    first_non_ws += 1;
                }
                if first_non_ws < bytes.len()
                    && bytes[first_non_ws] != b'\n'
                    && bytes[first_non_ws] != b'\r'
                {
                    let is_matching_close = self.text[first_non_ws..]
                        .strip_prefix("</")
                        .and_then(|rest| rest.strip_prefix(expected_tag))
                        .is_some_and(|after| {
                            after.is_empty()
                                || after.starts_with('>')
                                || after.starts_with([' ', '\t', '\r', '\n'])
                        });
                    if !is_matching_close
                        && line_indent_steps(self.text, first_non_ws, indent_unit) <= open_steps
                    {
                        let cached = self.lookahead.remove(0);
                        self.lookahead.clear();
                        for piece in &cached.lexed.trivia {
                            self.events.push(Event::Trivia {
                                kind: piece.kind,
                                len: piece.len,
                            });
                        }
                        for err in cached.lexed.errors {
                            self.errors.push(err.into());
                        }
                        let prefix_len = cut_pos - cached.token_start;
                        if prefix_len > 0 {
                            self.events.push(Event::Token {
                                kind: SyntaxKind::MARKUP_TEXT,
                                len: ts(prefix_len),
                            });
                            self.tokens_consumed += 1;
                        }
                        self.offset = cut_pos;
                        return true;
                    }
                }
            }
            pos += 1;
        }
        false
    }

    /// Returns `true` if the current token is a closing delimiter belonging to an
    /// enclosing bracket/block (Recovery rule 2: brackets are never swallowed).
    pub(crate) fn at_enclosing_close_bracket(&mut self) -> bool {
        let k = self.current();
        self.bracket_stack.iter().any(|&b| match b {
            BracketKind::Paren => k == SyntaxKind::R_PAREN,
            BracketKind::Bracket => k == SyntaxKind::R_BRACKET,
            BracketKind::BlockBrace | BracketKind::MapBrace => k == SyntaxKind::R_BRACE,
        })
    }

    /// Guarantees loop termination in delimited recovery loops: if an iteration
    /// made zero forward progress and is not at EOF, consumes one unexpected token
    /// inside an `ERROR` node with `S020`.
    pub(crate) fn ensure_progress(&mut self, before: usize, msg: &str, fix: &str) {
        if self.offset() == before && !self.at(SyntaxKind::EOF) {
            self.error_bump(msg, fix);
        }
    }
}

pub(super) fn detect_indent_unit(text: &str) -> usize {
    for line in text.lines() {
        let spaces = line.bytes().take_while(|&b| b == b' ').count();
        if spaces > 0 && spaces < line.len() {
            return spaces;
        }
    }
    2
}

fn line_indent_cols(text: &str, byte_offset: usize) -> usize {
    let clamped = byte_offset.min(text.len());
    let line_start = text[..clamped].rfind('\n').map_or(0, |i| i + 1);
    text.as_bytes()[line_start..clamped]
        .iter()
        .take_while(|&&b| b == b' ' || b == b'\t')
        .count()
}

fn line_indent_steps(text: &str, byte_offset: usize, indent_unit: usize) -> usize {
    let clamped = byte_offset.min(text.len());
    let line_start = text[..clamped].rfind('\n').map_or(0, |i| i + 1);
    let mut tabs = 0usize;
    let mut spaces = 0usize;
    for &b in &text.as_bytes()[line_start..clamped] {
        match b {
            b'\t' => tabs += 1,
            b' ' => spaces += 1,
            _ => break,
        }
    }
    tabs + spaces / indent_unit.max(1)
}
