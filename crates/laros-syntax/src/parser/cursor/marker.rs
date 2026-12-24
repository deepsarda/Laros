//! Markers: a node opened in the event list, filled in with its kind when it completes.

use std::sync::Arc;

use laros_base::{TextRange, TextSize};

use crate::lexer::ts;
use crate::parser::event::{Event, replay};
use crate::parser::{Checkpoint, Parser};
use crate::tree::GreenRoot;
use crate::{SyntaxKind, SyntaxNode};

/// An open node whose kind is filled in when it completes. It knows the parser's progress
/// where it opened, so what the node took is measured from there.
#[derive(Debug)]
pub(crate) struct Marker {
    pos: u32,
    /// Where the innermost node [starts](Event::Start) that starts with the same token.
    innermost: u32,
    opened: Checkpoint,
    completed: bool,
}

/// A finished node that [`CompletedMarker::precede`] can wrap in a new parent.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CompletedMarker {
    pos: u32,
    /// Where the innermost node [starts](Event::Start) that starts with the same token.
    innermost: u32,
    /// Where its [`Event::Finish`] is.
    end: u32,
    opened: Checkpoint,
}

impl Parser<'_> {
    /// Runs `read`, a production that writes one node or none and gives nothing back, like a
    /// statement's, and gives back the node.
    pub(crate) fn node_of(&mut self, read: impl FnOnce(&mut Self)) -> Option<CompletedMarker> {
        let (pos, opened) = (self.event_pos(), self.checkpoint());
        read(self);
        let end = self.event_pos();
        (end > pos).then(|| CompletedMarker {
            pos,
            innermost: pos,
            end: end - 1,
            opened,
        })
    }
}

impl Marker {
    pub(super) const fn new(pos: u32, opened: Checkpoint) -> Self {
        Self::around(pos, pos, opened)
    }

    /// A node opened at `pos` around the one that starts at `innermost`.
    const fn around(pos: u32, innermost: u32, opened: Checkpoint) -> Self {
        Self {
            pos,
            innermost,
            opened,
            completed: false,
        }
    }

    /// The text of the tokens the node took so far: `None` when it took none.
    pub(crate) fn span(&self, p: &Parser<'_>) -> Option<TextRange> {
        p.span_since(self.opened)
    }

    pub(crate) fn complete(mut self, p: &mut Parser<'_>, kind: SyntaxKind) -> CompletedMarker {
        self.completed = true;
        if let Event::Start {
            kind: slot_kind, ..
        } = &mut p.events[self.pos as usize]
        {
            *slot_kind = kind;
        }
        let end = p.event_pos();
        p.push_node_event(Event::Finish);
        p.note_call(kind, self.opened);
        p.note_element(kind);
        CompletedMarker {
            pos: self.pos,
            innermost: self.innermost,
            end,
            opened: self.opened,
        }
    }

    /// Completes the node as `kind` when it took a token, and abandons it otherwise: an
    /// item that took nothing is no item, and no zero-width node stands for it. Its error
    /// stands at the token, which the list takes into an error node of its own.
    pub(crate) fn complete_unless_empty(
        self,
        p: &mut Parser<'_>,
        kind: SyntaxKind,
    ) -> Option<CompletedMarker> {
        if !p.consumed_since(self.opened) {
            self.abandon(p);
            None
        } else {
            Some(self.complete(p, kind))
        }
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
    /// The node's kind.
    pub(crate) fn kind(self, p: &Parser<'_>) -> SyntaxKind {
        match p.events[self.pos as usize] {
            Event::Start { kind, .. } => kind,
            _ => SyntaxKind::ERROR,
        }
    }

    /// The first token of the node after the one it starts with, for one that wraps another: the
    /// operator of a `BIN_EXPR`, and the `.` or `?.` of a `FIELD_EXPR`.
    pub(crate) fn own_token(self, p: &Parser<'_>) -> Option<SyntaxKind> {
        own_token_at(p, self.pos as usize)
    }

    /// The kind of the value that this node is, and [its own token](Self::own_token), without the
    /// parentheses around it.
    pub(crate) fn without_parens(self, p: &Parser<'_>) -> (SyntaxKind, Option<SyntaxKind>) {
        let mut at = self.pos as usize;
        loop {
            let kind = match p.events.get(at) {
                Some(Event::Start { kind, .. }) => *kind,
                _ => SyntaxKind::ERROR,
            };
            // The innermost node behind the `(`, and from there the one around all that starts there.
            let mut behind = (at + 1..p.events.len())
                .skip_while(|&at| !matches!(p.events[at], Event::Token { .. }));
            let is_start = |at: &usize| matches!(p.events[*at], Event::Start { .. });
            let inside = (kind == SyntaxKind::PAREN_EXPR).then(|| behind.find(is_start));
            let Some(mut outer) = inside.flatten() else {
                return (kind, own_token_at(p, at));
            };
            while let Event::Start {
                forward_parent: Some(delta),
                ..
            } = p.events[outer]
            {
                outer += delta as usize;
            }
            at = outer;
        }
    }

    /// Whether each node that starts with this one's first token, from the innermost to this one,
    /// is `allowed`, by its kind and [its own token](Self::own_token).
    pub(crate) fn is_chain_of(
        self,
        p: &Parser<'_>,
        allowed: fn(SyntaxKind, SyntaxKind) -> bool,
    ) -> bool {
        let mut at = self.innermost as usize;
        loop {
            let Some(Event::Start {
                kind,
                forward_parent,
            }) = p.events.get(at)
            else {
                return false;
            };
            if !own_token_at(p, at).is_some_and(|token| allowed(*kind, token)) {
                return false;
            }
            if at == self.pos as usize {
                return true;
            }
            let Some(delta) = forward_parent else {
                return false;
            };
            at += *delta as usize;
        }
    }

    /// The text from the node's first token through the last one taken: the node's own, straight
    /// after it.
    pub(crate) fn span(self, p: &Parser<'_>) -> Option<TextRange> {
        p.span_since(self.opened)
    }

    /// Whether a mistake was found since the node's first token: one in it, straight after it.
    pub(crate) fn has_mistake(self, p: &Parser<'_>) -> bool {
        p.found_mistake_since(self.opened)
    }

    /// The node as the finished tree has it, and the byte offset that its ranges count from. `None`
    /// when something was written after it.
    pub(crate) fn tree(self, p: &Parser<'_>) -> Option<(SyntaxNode, TextSize)> {
        let events = p.events.get(self.pos as usize..)?;
        let (mut depth, mut len) = (0_usize, 0_usize);
        for (at, event) in events.iter().enumerate() {
            match *event {
                Event::Start {
                    kind: SyntaxKind::EOF,
                    ..
                }
                | Event::Tombstone => {}
                Event::Start { .. } => depth += 1,
                Event::Token { len: more, .. } | Event::Trivia { len: more, .. } => {
                    len += usize::from(more);
                }
                Event::Finish => depth = depth.checked_sub(1)?,
            }
            let is_last = at + 1 == events.len();
            if (depth == 0) != is_last {
                return None;
            }
        }
        let start = p.offset().checked_sub(len)?;
        let node = replay(&p.text()[start..p.offset()], events.to_vec());
        let node = SyntaxNode::new_root(Arc::new(GreenRoot::new(node)));
        Some((node, ts(start)))
    }

    /// Whether `other` is this same node, so nothing has wrapped it.
    pub(crate) const fn is(self, other: Self) -> bool {
        self.pos == other.pos
    }

    /// Gives the node another kind, for one that the text read after it decides.
    pub(crate) fn restate(self, p: &mut Parser<'_>, new_kind: SyntaxKind) {
        if let Event::Start { kind, .. } = &mut p.events[self.pos as usize] {
            *kind = new_kind;
        }
    }

    /// Takes the node away and leaves what it holds in its place, for one that the text read
    /// after it makes no node of its own. Nothing may have wrapped it.
    pub(crate) fn dissolve(self, p: &mut Parser<'_>) {
        debug_assert!(
            matches!(
                p.events[self.pos as usize],
                Event::Start {
                    forward_parent: None,
                    ..
                }
            ),
            "a wrapped node can't be dissolved: its wrapper starts at it"
        );
        p.events[self.pos as usize] = Event::Tombstone;
        p.events[self.end as usize] = Event::Tombstone;
    }

    /// Opens the node again, for one that the token after it goes on with. It must be the last
    /// thing written.
    pub(crate) fn reopen(self, p: &mut Parser<'_>) -> Marker {
        debug_assert_eq!(self.end + 1, p.event_pos(), "written after the node");
        p.events.truncate(self.end as usize);
        Marker::around(self.pos, self.innermost, self.opened)
    }

    pub(crate) fn precede(self, p: &mut Parser<'_>) -> Marker {
        let new_pos = p.event_pos();
        p.push_node_event(Event::Start {
            kind: SyntaxKind::EOF,
            forward_parent: None,
        });
        if let Event::Start { forward_parent, .. } = &mut p.events[self.pos as usize] {
            *forward_parent = Some(new_pos - self.pos);
        }
        Marker::around(new_pos, self.innermost, self.opened)
    }
}

/// The first token after the start of the node at `pos`, among the parser's events. One that wraps
/// another starts after it.
fn own_token_at(p: &Parser<'_>, pos: usize) -> Option<SyntaxKind> {
    p.events[pos + 1..].iter().find_map(|event| match event {
        Event::Token { kind, .. } => Some(*kind),
        _ => None,
    })
}
