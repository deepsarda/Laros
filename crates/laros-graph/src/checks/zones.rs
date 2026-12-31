//! Functions that ask for the visitor's time zone although no browser may have called them (API reference → 3.3 time).
//! That of a page's `head` belongs to the rules about what a server has to know.

use laros_base::{ItemKey, Name};
use laros_diagnostics::messages::E008;
use laros_diagnostics::{Arg, Diagnostic, Message, NoteId};
use laros_hir::{Ambient, METHODS, Runs};
use laros_types::decl::is_marked;

use crate::body_graph::{BodyGraph, BodyPlace, Callee, Node, NodeId, NodeKind};
use crate::chain::way_to;
use crate::facts::{Elem, Facts, Input, Knowing, called_in, is_exposed};
use crate::summary::Summary;

use super::App;

/// Why nobody may be there whose zone it is.
#[derive(Debug, Clone, Copy)]
enum Caller {
    /// Laros itself, for `@schedule`.
    Schedule,
    /// Any program, at a public address.
    Program,
    /// The same at a raw route that doesn't ask who is signed in.
    ProgramWithoutSession,
}

/// The first call in `item` that leads to the visitor's zone, if there may be no visitor.
pub(super) fn zone_without_a_visitor(app: &App<'_>, item: &ItemKey) -> Option<Diagnostic> {
    let caller = caller_of(app, item)?;
    let graph = (app.known)(item).graph;
    let start = graph.bodies.iter().find_map(|body| {
        // What a function in the block does is said there, and not at a call of it.
        let is_inner = |node: &Node| matches!(node.kind, NodeKind::Call(Callee::Inner(_)));
        let mut nodes = (0..).zip(&body.nodes);
        let (index, _) =
            nodes.find(|(_, node)| !is_inner(node) && leads_to_the_zone(app, body, node))?;
        let body = body.id.clone();
        Some(NodeId { body, index })
    })?;
    let hands_on = |body: &BodyGraph, node: &Node, _: &Facts| leads_to_the_zone(app, body, node);
    let way = way_to(app.db, app.known, &start, &hands_on);
    let called = |node: &NodeId| called_in(node, app.code_of);
    let does = Arg::Note(NoteId::Calls, [called(way.last()?)?].into());
    let does = if way.len() > 1 {
        Arg::Note(NoteId::CallsWhich, [called(&start)?, does].into())
    } else {
        does
    };
    let function = item.name.ident()?.clone();
    Some(app.refused(caller.message(function, does), &start, way))
}

/// Who calls `item` in place of a visitor's browser. `None` for a function that only code of the app calls, and for one
/// that knows its visitor.
fn caller_of(app: &App<'_>, item: &ItemKey) -> Option<Caller> {
    let declared = app.db.item(item)?;
    if is_marked(&declared, "schedule") {
        return Some(Caller::Schedule);
    }
    if !METHODS.iter().any(|method| is_marked(&declared, method)) {
        return None;
    }
    if is_exposed(app.db, item) {
        return Some(Caller::Program);
    }
    let knows = (app.known)(item).facts.written.knows.clone();
    let has_a_session = knows.via_unknown(&Elem::Own(Knowing::Session)).is_some();
    (!has_a_session).then_some(Caller::ProgramWithoutSession)
}

impl Caller {
    fn message(self, function: Name, does: Arg) -> Message {
        match self {
            Self::Schedule => E008::Schedule { function, does }.into(),
            Self::Program => E008::PublicAddress { function, does }.into(),
            Self::ProgramWithoutSession => E008::RawRoute { function, does }.into(),
        }
    }
}

/// Whether the node `node` of `body` is `time.zone()`, or calls a function that asks for the zone. A call that only gets
/// it as an argument isn't one.
fn leads_to_the_zone(app: &App<'_>, body: &BodyGraph, node: &Node) -> bool {
    let NodeKind::Call(callee) = &node.kind else {
        return false;
    };
    match callee {
        Callee::Api(key) => Runs::of(key).is_some_and(|it| it.reads == Some(Ambient::Zone)),
        Callee::Item(item) => asks(&(app.known)(item).facts.summary()),
        Callee::Inner(function) => {
            let of = (app.known)(&body.id.item);
            let place = BodyPlace::Function(*function);
            let bodies = of.graph.bodies.iter().zip(&of.facts.bodies);
            let mut bodies = bodies.filter(|(body, _)| body.id.place == place);
            bodies.any(|(_, solved)| asks(&solved.whole))
        }
        // Nothing of the browser runs in server code.
        Callee::OfStore(..)
        | Callee::Package(_)
        | Callee::Imported(_)
        | Callee::BuiltIn(_)
        | Callee::Param(_)
        | Callee::Method { .. }
        | Callee::Held
        | Callee::Unknown => false,
    }
}

/// Whether a function with this summary asks for the zone of whoever its request comes from.
fn asks(summary: &Summary) -> bool {
    let key = &summary.facts.key.direct;
    let zone = [Input::Zone, Input::Ambient(Ambient::Zone)];
    let mut zone = zone.into_iter().map(Elem::Own);
    zone.any(|input| key.via_unknown(&input) == Some(false))
}
