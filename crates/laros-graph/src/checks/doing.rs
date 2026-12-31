//! What a function does through each call in its block, in words, and the way there.

use laros_base::{ItemKey, Name};
use laros_diagnostics::{Anchor, Arg, Diagnostic, Link, Message, NoteId};

use crate::body_graph::{BodyPlace, NodeId};
use crate::chain::{Known, an_op, way_to};
use crate::facts::{Elem, ElemSet, Op, SessionOp, TagRef, called_in, step};

use super::App;

/// Something that a function does.
pub(super) struct Doing {
    /// The code in the function's own block.
    pub(super) at: Anchor,
    /// "calls `touch`, which writes `Orders`".
    pub(super) does: Arg,
    /// From the code that does it up to `at`.
    pub(super) way: Vec<Link>,
}

impl Doing {
    /// The first thing that `is_it` says yes to: in the block of `item`, or else in an `after response` there.
    pub(super) fn first(
        app: &App<'_>,
        item: &ItemKey,
        is_it: &dyn Fn(&Op) -> bool,
    ) -> Option<Self> {
        let Known { graph, facts } = (app.known)(item);
        let mut bodies = graph.bodies.iter().zip(&facts.bodies);
        let (refused, op) = bodies.find_map(|(body, facts)| {
            let (BodyPlace::Root | BodyPlace::AfterResponse(_)) = body.id.place else {
                return None;
            };
            let mut nodes = (0..).zip(&facts.nodes);
            nodes.find_map(|(index, facts)| {
                let op = for_sure(&facts.does.in_request).find(|op| is_it(op))?;
                let body = body.id.clone();
                Some((NodeId { body, index }, op))
            })
        })?;
        let nodes = way_to(app.db, app.known, &refused, &an_op(is_it));
        let way: Vec<Link> = nodes
            .iter()
            .rev()
            .map(|node| step(node, app.code_of))
            .collect();
        let (from, at) = (way.first()?.at.clone(), way.last()?.at.clone());
        let does = said(op, from);
        let does = match called_in(nodes.first()?, app.code_of) {
            Some(called) => Arg::Note(NoteId::CallsWhich, [called, does].into()),
            None => does,
        };
        Some(Self { at, does, way })
    }

    /// The error where the function does it. What it does by itself needs no way under it.
    pub(super) fn refused(self, message: impl Into<Message>) -> Diagnostic {
        let way = if self.way.len() > 1 {
            self.way
        } else {
            Vec::new()
        };
        Diagnostic::new(message, self.at).with_chain(way)
    }
}

/// What the code `from` does.
fn said(op: &Op, from: Anchor) -> Arg {
    let named = |note, name: Arg| Arg::Note(note, [name].into());
    match op {
        Op::Write(data) => match name_of(&data.tag) {
            Some(tag) => named(NoteId::WritesTag, tag.into()),
            None => NoteId::ChangesData.into(),
        },
        Op::Session(SessionOp::Start) => NoteId::StartsASession.into(),
        Op::Session(SessionOp::Update) => NoteId::ChangesTheSession.into(),
        Op::Session(SessionOp::Clear) => NoteId::EndsTheSession.into(),
        Op::Cookie(cookie) => named(
            NoteId::SetsTheCookie,
            cookie
                .name
                .ident()
                .cloned()
                .unwrap_or_else(Name::missing)
                .into(),
        ),
        Op::Read(_)
        | Op::InContext(_)
        | Op::Outside
        | Op::AsOwner
        | Op::IdempotencyKey
        | Op::RateLimit
        | Op::CountsByAddress
        | Op::Reports(_) => named(NoteId::Uses, Arg::Quote(from)),
    }
}

/// The elements of `set` that didn't come through code of an unknown type.
pub(super) fn for_sure<E: Ord + Clone>(set: &ElemSet<E>) -> impl Iterator<Item = &E> {
    set.iter().filter_map(|(elem, via_unknown)| match elem {
        Elem::Own(elem) if !via_unknown => Some(elem),
        Elem::Own(_) | Elem::Slot(_) => None,
    })
}

/// The name of a tag in code. What has no tag has none.
pub(super) fn name_of(tag: &TagRef) -> Option<&str> {
    match tag {
        TagRef::Untagged => None,
        TagRef::Tag(tag) => tag.name.ident().map(|name| name.as_str()),
        TagRef::Destination(service) => Some(service.as_str()),
    }
}
