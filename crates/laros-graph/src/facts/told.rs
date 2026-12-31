//! An error of the graph in words: which code it is, and what it does there.

use laros_base::ItemKind;
use laros_diagnostics::messages::{E001, E002, E003, E004};
use laros_diagnostics::{Anchor, Arg, BodyNode, BodyPart, BodyRef, Diagnostic, Message, NoteId};
use laros_hir::visit::{BodyVisitor, walk_expr};
use laros_hir::{Body, ContextOp, Expr, ExprId, Stmt, ValueKind};
use laros_types::DeclDb;

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, LinkKind, NodeId, NodeKind, Origin, StepKind,
};
use crate::contexts::Context;

use super::context_check::{GraphCase, GraphError};
use super::seeds::is_exposed;

/// The error for people. `graph` is the one that it was found in, and `body` the block of the same declaration.
#[must_use]
pub fn told(db: &dyn DeclDb, body: &Body, graph: &BodyGraph, error: &GraphError) -> Diagnostic {
    let GraphCase::Context { context, op } = error.case;
    let (marked, does) = does(db, body, graph, &error.refused_at, op);
    let around = around(body, graph, &error.refused_at);
    let message = message(context, op, around, does);
    Diagnostic::new(message, at(&error.refused_at, marked))
}

fn at(node: &NodeId, code: BodyNode) -> Anchor {
    let body = BodyRef {
        item: node.body.item.clone(),
        part: BodyPart::Block,
    };
    Anchor::Body { body, node: code }
}

/// The code around something that's refused.
enum Around {
    Markup,
    /// The start of a value of the component.
    Value(Arg),
    Code(NoteId),
}

fn message(context: Context, op: ContextOp, around: Around, does: Arg) -> Message {
    let is_markup = matches!(around, Around::Markup);
    let who = match around {
        Around::Markup => NoteId::Markup.into(),
        Around::Value(name) => name,
        Around::Code(name) => name.into(),
    };
    let may_start_runs = context.rule().allows(ContextOp::StartRun);
    match op {
        ContextOp::State if context == Context::Effect => E001::Effect { who, does }.into(),
        ContextOp::State if context == Context::Task => E001::Task { who, does }.into(),
        ContextOp::State => E001::ByItself { who, does }.into(),
        ContextOp::StartRead if is_markup => E002::Markup { does }.into(),
        ContextOp::StartRead => E002::Value { who, does }.into(),
        ContextOp::StartRun => E002::Run { who, does }.into(),
        ContextOp::CallWrite if may_start_runs => E002::Write { who, does }.into(),
        ContextOp::CallWrite => E002::WriteByItself { who, does }.into(),
        ContextOp::Waits if is_markup => E003::Markup { does }.into(),
        ContextOp::Waits => E003::Waits { who, does }.into(),
        ContextOp::Dom if context == Context::Server => E004::Server { does }.into(),
        ContextOp::Dom if context == Context::Worker => E004::Worker { does }.into(),
        ContextOp::Dom => E004::Shown { who, does }.into(),
    }
}

fn around(body: &Body, graph: &BodyGraph, node: &NodeId) -> Around {
    match node.body.place {
        BodyPlace::Root if node.body.item.kind == ItemKind::Constant => {
            Around::Code(NoteId::TopConstant)
        }
        BodyPlace::Root | BodyPlace::AfterResponse(_) => {
            let origin = graph.nodes[node.index as usize].origin;
            value_around(body, origin).map_or(Around::Markup, Around::Value)
        }
        // Any other function has the context of whoever calls it.
        BodyPlace::Function(_) | BodyPlace::Event(..) => Around::Code(NoteId::Handler),
        BodyPlace::Effect(_) => Around::Code(NoteId::AnEffect),
        BodyPlace::Mount(_) => Around::Code(NoteId::AMount),
        BodyPlace::Cleanup(_) => Around::Code(NoteId::ACleanup),
        BodyPlace::Timer(_) => Around::Code(NoteId::Timer),
    }
}

/// What an error calls the value of the component that starts with the code `origin`. What's declared in a branch
/// belongs to the markup.
fn value_around(body: &Body, origin: Origin) -> Option<Arg> {
    let Origin::Expr(code) = origin else {
        return None;
    };
    body.blocks[body.root].stmts.iter().find_map(|&stmt| {
        let Stmt::Value {
            kind,
            local,
            init: Some(init),
            ..
        } = body.stmts[stmt]
        else {
            return None;
        };
        holds(body, init, code).then(|| match kind {
            ValueKind::Derived => NoteId::ADerived.into(),
            ValueKind::Source => NoteId::ASource.into(),
            ValueKind::Const | ValueKind::Mut | ValueKind::UrlMut | ValueKind::LocalMut => {
                let name = body.locals[local].name.clone();
                Arg::Note(NoteId::FirstValue, [name.into()].into())
            }
        })
    })
}

/// Whether `inner` stands somewhere in `outer`.
fn holds(body: &Body, outer: ExprId, inner: ExprId) -> bool {
    struct Search {
        wanted: ExprId,
        is_found: bool,
    }
    impl BodyVisitor for Search {
        fn visit_expr(&mut self, body: &Body, expr: ExprId) {
            self.is_found |= expr == self.wanted;
            if !self.is_found {
                walk_expr(self, body, expr);
            }
        }
    }
    let mut search = Search {
        wanted: inner,
        is_found: false,
    };
    search.visit_expr(body, outer);
    search.is_found
}

/// What the node does, like "assigns `total`", and the code to mark for it.
fn does(
    db: &dyn DeclDb,
    body: &Body,
    graph: &BodyGraph,
    node: &NodeId,
    op: ContextOp,
) -> (BodyNode, Arg) {
    let (kind, origin) = {
        let node = &graph.nodes[node.index as usize];
        (&node.kind, node.origin)
    };
    let quoted = |code: ExprId| Arg::Quote(at(node, BodyNode::Expr(code.into_raw())));
    let marking = |note, code: ExprId| {
        let marked = BodyNode::Expr(code.into_raw());
        (marked, Arg::Note(note, [quoted(code)].into()))
    };
    if *kind == NodeKind::Step(StepKind::Assign)
        && let Origin::Stmt(stmt) = origin
        && let Stmt::Assign { target, .. } = body.stmts[stmt]
    {
        return marking(NoteId::Assigns, target);
    }
    let callee = if let Origin::Expr(call) = origin
        && let Expr::Call { callee, .. } = body.exprs[call]
    {
        Some(callee)
    } else {
        None
    };
    let mut links = graph.links.iter();
    let writes = links.any(|link| link.kind == LinkKind::Writes && link.from == node.index);
    if op == ContextOp::State
        && writes
        && let Some(callee) = callee
        && let Expr::Field { base, .. } = body.exprs[callee]
    {
        return marking(NoteId::Changes, base);
    }
    let why = match (kind, op) {
        (NodeKind::Call(Callee::Item(item)), _) if is_exposed(db, item) => {
            Some(NoteId::IsAServerFunction)
        }
        (_, ContextOp::Waits) => Some(NoteId::TakesTime),
        (_, ContextOp::CallWrite) => Some(NoteId::DoesThat),
        (_, ContextOp::State | ContextOp::StartRead | ContextOp::StartRun | ContextOp::Dom) => None,
    };
    let called = callee.map_or_else(|| Arg::Quote(at(node, origin.anchor())), quoted);
    let does = match why {
        Some(why) => Arg::Note(NoteId::CallsWhich, [called, why.into()].into()),
        None => Arg::Note(NoteId::Calls, [called].into()),
    };
    (origin.anchor(), does)
}
