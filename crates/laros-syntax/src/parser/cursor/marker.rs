//! Markers: a node opened in the event list, filled in with its kind when it completes.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::event::Event;
use crate::parser::{Checkpoint, Parser};

/// An open node whose kind is filled in when it completes. It knows the parser's progress
/// where it opened, so what the node took is measured from there.
#[derive(Debug)]
pub(crate) struct Marker {
    pos: u32,
    opened: Checkpoint,
    completed: bool,
}

/// A finished node that [`CompletedMarker::precede`] can wrap in a new parent.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CompletedMarker {
    pos: u32,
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
            end: end - 1,
            opened,
        })
    }
}

impl Marker {
    pub(super) const fn new(pos: u32, opened: Checkpoint) -> Self {
        Self {
            pos,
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

    /// Leaves what the node took to the error recorded last, if it goes on below that one's line: most likely it
    /// was no code then. So every other error found in it repeats that one, and it becomes an error node with its
    /// tokens and no node in it, where later nothing looks even at the names. Not so where the last error repeats
    /// another itself.
    pub(crate) fn leave_to_last_error(self, p: &mut Parser<'_>) {
        let text = p.text();
        let end = self.span(p).map_or(0, |taken| taken.end().into());
        let [others @ .., last] = &mut p.errors.list[self.opened.errors()..] else {
            return self.abandon(p);
        };
        let taken = text.get(last.range.start().into()..end);
        if last.error.repeats || !taken.is_some_and(|taken| taken.contains('\n')) {
            return self.abandon(p);
        }
        others.iter_mut().for_each(|rec| rec.error.repeats = true);
        let read = p.events[self.pos as usize + 1..].iter_mut();
        read.filter(|event| matches!(event, Event::Start { .. } | Event::Finish))
            .for_each(|event| *event = Event::Tombstone);
        self.complete(p, SyntaxKind::ERROR);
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

    /// The text from the node's first token through the last one taken: the node's own, straight
    /// after it.
    pub(crate) fn span(self, p: &Parser<'_>) -> Option<TextRange> {
        p.span_since(self.opened)
    }

    /// Whether a mistake was found since the node's first token: one in it, straight after it.
    pub(crate) fn has_mistake(self, p: &Parser<'_>) -> bool {
        p.found_mistake_since(self.opened)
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
        Marker::new(self.pos, self.opened)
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
        Marker::new(new_pos, self.opened)
    }
}
