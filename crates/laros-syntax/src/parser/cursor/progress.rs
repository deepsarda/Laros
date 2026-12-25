//! What a stretch of parsing consumed and found, measured from a [`Checkpoint`].
//!
//! A production decides by these facts, never by the error list: the list drops an error
//! said twice (at one token, or at the end of a file that ended inside an opening), so
//! its length says nothing of what the stretch took or found wrong. Every range a message
//! quotes for a stretch is built here, from the tokens the stretch consumed, never from
//! the cursor's lookahead, which stands past the trivia after them.

use laros_base::{TextRange, TextSize};

use super::last_call::Calls;
use super::not_copied::NotCopied;
use crate::SyntaxKind;
use crate::lexer::{Piece, range_usize};
use crate::parser::Parser;
use crate::parser::event::Event;
use crate::parser::tag_starts::TagStarts;

/// The parser's progress at one point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Checkpoint {
    /// How many tokens it had consumed.
    tokens: usize,
    /// How many mistakes it had found, without those of skipped tokens.
    mistakes: usize,
    /// How many errors it had recorded: where the next one recorded stands in the list.
    errors: usize,
}

impl Checkpoint {
    pub(in crate::parser) const fn errors(self) -> usize {
        self.errors
    }
}

/// Where each consumed token starts, and where the last one ends.
#[derive(Debug, Default)]
pub(super) struct Consumed {
    starts: Vec<TextSize>,
    last_end: usize,
    /// What advice doesn't copy of them and of the comments between them, in text order.
    pub(super) not_copied: Vec<NotCopied>,
    /// The call they hold that was read last.
    pub(super) calls: Calls,
    /// How many there were when the element read last was whole: 0 while there's none.
    through_element: usize,
    /// What they say of whether a tag can start next.
    tags: TagStarts,
}

impl Consumed {
    /// Records a token of `kind` consumed at `start..end`.
    pub(super) fn push(&mut self, kind: SyntaxKind, start: usize, end: usize) {
        self.starts.push(crate::lexer::ts(start));
        self.last_end = end;
        self.tags.pass(kind);
    }

    /// How many tokens were consumed.
    pub(super) fn count(&self) -> usize {
        self.starts.len()
    }
}

impl Parser<'_> {
    /// Emits `piece`, trivia that starts at byte `start`, and returns where it ends.
    pub(super) fn push_trivia(&mut self, piece: Piece, start: usize) -> usize {
        let Piece { kind, len } = piece;
        let end = start + usize::from(len);
        self.events.push(Event::Trivia { kind, len });
        if kind == SyntaxKind::COMMENT {
            let at = range_usize(start, end);
            self.consumed.not_copied.push(NotCopied {
                at,
                instead: None,
                mistake: Some(at),
            });
        }
        end
    }

    /// The parser's progress now.
    pub(crate) fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            tokens: self.consumed.count(),
            mistakes: self.mistakes_found(),
            errors: self.recorded_errors(),
        }
    }

    /// Whether a token was consumed since `cp`.
    pub(crate) fn consumed_since(&self, cp: Checkpoint) -> bool {
        self.consumed.count() > cp.tokens
    }

    /// The text of the tokens consumed since `cp`: from the first one's start to the last
    /// one's end, without the trivia before or after them. `None` when none was.
    pub(crate) fn span_since(&self, cp: Checkpoint) -> Option<TextRange> {
        let first = self.consumed.starts.get(cp.tokens)?;
        Some(range_usize(usize::from(*first), self.consumed.last_end))
    }

    /// Keeps that a node of `kind` is whole now, if it's an element.
    pub(super) fn note_element(&mut self, kind: SyntaxKind) {
        if kind == SyntaxKind::ELEMENT {
            self.consumed.through_element = self.consumed.count();
        }
    }

    /// Whether an element was read since `cp`, however deep in what was.
    pub(crate) fn read_element_since(&self, cp: Checkpoint) -> bool {
        self.consumed.through_element > cp.tokens
    }

    /// The token consumed last: `None` when none was.
    pub(crate) fn last_token_range(&self) -> Option<TextRange> {
        let start = self.consumed.starts.last()?;
        Some(range_usize(usize::from(*start), self.consumed.last_end))
    }

    /// Whether what was read ends at `end` with a token that something has to follow, like a `+`.
    pub(in crate::parser) fn breaks_off_at(&self, end: TextSize) -> bool {
        !self.last_token_can_end_stmt && usize::from(end) == self.consumed.last_end
    }

    /// Where the token starts that has `after` others consumed after it, if there's one.
    pub(in crate::parser) fn consumed_start(&self, after: usize) -> Option<usize> {
        let index = self.consumed.count().checked_sub(after + 1)?;
        Some(self.consumed.starts[index].into())
    }

    /// Whether the token consumed right before `node`, a node that was read, is a `,`.
    pub(in crate::parser) fn is_after_comma(&self, node: TextRange) -> bool {
        let starts = &self.consumed.starts;
        let index = starts.partition_point(|&start| start < node.start());
        index
            .checked_sub(1)
            .is_some_and(|before| self.text()[usize::from(starts[before])..].starts_with(','))
    }

    /// Whether the `<` that comes after the token consumed last, and ends at byte `at`, starts a tag
    /// by [what stands before it](TagStarts): for code that's skipped, where nothing else says so.
    pub(crate) fn tag_starts_after_last_token(&self, at: usize) -> bool {
        self.consumed.tags.starts_tag(self, at)
    }

    /// Whether a mistake was found since `cp`: one that only [repeats](laros_diagnostics::Diagnostic::repeats)
    /// another is still a mistake in the text that found it.
    pub(crate) fn found_mistake_since(&self, cp: Checkpoint) -> bool {
        self.mistakes_found() > cp.mistakes
    }

    /// Whether the stretch since `cp` consumed a token and found no mistake.
    pub(crate) fn clean_since(&self, cp: Checkpoint) -> bool {
        self.consumed_since(cp) && !self.found_mistake_since(cp)
    }
}
