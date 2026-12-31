//! An error of the graph in words: which code it is, and what it does there.

use std::sync::Arc;

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{E001, E002, E003, E004};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, BodyPart, BodyRef, Diagnostic, Link, Message, NoteId,
};
use laros_hir::visit::{BodyVisitor, walk_expr};
use laros_hir::{Body, ContextOp, Expr, ExprId, Stmt, ValueKind};
use laros_types::DeclDb;

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, LinkKind, Node, NodeId, NodeKind, Origin, StepKind,
};
use crate::contexts::Context;

use super::context_check::{GraphCase, GraphError};
use super::seeds::is_exposed;

/// The code of a declaration: its block, and the graph of that.
#[derive(Debug, Clone)]
pub struct CodeOf {
    pub body: Arc<Body>,
    pub graph: Arc<ItemGraph>,
}

/// The error for people. `code_of` gives the code of each declaration that it's about, and `way` leads from its one end
/// to the other. If they differ, each node on it has a line under the error, from the code that does it to the call.
#[must_use]
pub fn told(
    db: &dyn DeclDb,
    code_of: &dyn Fn(&ItemKey) -> CodeOf,
    error: &GraphError,
    way: &[NodeId],
) -> Diagnostic {
    let steps = way.iter().rev().filter(|_| way.len() > 1);
    let steps: Vec<Link> = steps.map(|node| Place::of(node, code_of).step()).collect();
    with_its_ends(db, code_of, error).with_chain(steps)
}

/// The error without the way between its two ends.
fn with_its_ends(
    db: &dyn DeclDb,
    code_of: &dyn Fn(&ItemKey) -> CodeOf,
    error: &GraphError,
) -> Diagnostic {
    let GraphCase::Context { context, op } = error.case;
    let refused = Place::of(&error.refused_at, code_of);
    let (marked, what) = refused.does(op);
    let marked = refused.anchor(marked);
    let around = refused.around();
    if error.from == error.refused_at {
        let does = match refused.which(db, op) {
            Some(which) => what.which(which.into()),
            None => what.said(),
        };
        return Diagnostic::new(message(context, op, around, does), marked);
    }
    let from = Place::of(&error.from, code_of);
    let (_, done) = from.does(op);
    if op == ContextOp::Waits
        && from.calls_a_server(db)
        && let (Some(name), Some(server)) = (refused.name_of_callee(), from.name_of_callee())
    {
        let who = around.said();
        return Diagnostic::new(E003::ForAServer { who, name, server }, marked);
    }
    let does = what.which(done.said());
    Diagnostic::new(message(context, op, around, does), marked)
}

/// The code around something that's refused.
enum Around {
    Markup,
    /// The start of a value of the component.
    Value(Arg),
    Code(NoteId),
}

impl Around {
    fn said(self) -> Arg {
        match self {
            Self::Markup => NoteId::Markup.into(),
            Self::Value(name) => name,
            Self::Code(name) => name.into(),
        }
    }
}

/// What some code does, like "assigns `total`".
struct Doing(NoteId, Arg);

impl Doing {
    fn said(self) -> Arg {
        Arg::Note(self.0, [self.1].into())
    }

    /// "calls `clear`, which assigns `text`".
    fn which(self, does: Arg) -> Arg {
        Arg::Note(NoteId::CallsWhich, [self.1, does].into())
    }
}

fn message(context: Context, op: ContextOp, around: Around, does: Arg) -> Message {
    let is_markup = matches!(around, Around::Markup);
    let who = around.said();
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

/// A node, and the code that it's in.
struct Place<'a> {
    id: &'a NodeId,
    code: CodeOf,
}

impl<'a> Place<'a> {
    fn of(id: &'a NodeId, code_of: &dyn Fn(&ItemKey) -> CodeOf) -> Self {
        let code = code_of(&id.body.item);
        Self { id, code }
    }

    fn graph(&self) -> &BodyGraph {
        let mut bodies = self.code.graph.bodies.iter();
        let graph = bodies.find(|graph| graph.id == self.id.body);
        graph.expect("an error is about a node that its graph has")
    }

    fn node(&self) -> &Node {
        &self.graph().nodes[self.id.index as usize]
    }

    fn anchor(&self, node: BodyNode) -> Anchor {
        let body = BodyRef {
            item: self.id.body.item.clone(),
            part: BodyPart::Block,
        };
        Anchor::Body { body, node }
    }

    fn around(&self) -> Around {
        match self.id.body.place {
            BodyPlace::Root if self.id.body.item.kind == ItemKind::Constant => {
                Around::Code(NoteId::TopConstant)
            }
            BodyPlace::Root | BodyPlace::AfterResponse(_) => {
                let value = value_around(&self.code.body, self.node().origin);
                value.map_or(Around::Markup, Around::Value)
            }
            // Any other function has the context of whoever calls it.
            BodyPlace::Function(_) | BodyPlace::Handed(_) | BodyPlace::Event(..) => {
                Around::Code(NoteId::Handler)
            }
            BodyPlace::Effect(_) => Around::Code(NoteId::AnEffect),
            BodyPlace::Mount(_) => Around::Code(NoteId::AMount),
            BodyPlace::Cleanup(_) => Around::Code(NoteId::ACleanup),
            BodyPlace::Timer(_) => Around::Code(NoteId::Timer),
        }
    }

    /// What the node does to need `op`, and the code to mark for it.
    fn does(&self, op: ContextOp) -> (BodyNode, Doing) {
        let (body, origin) = (&self.code.body, self.node().origin);
        let of = |note, code: BodyNode| Doing(note, Arg::Quote(self.anchor(code)));
        if self.node().kind == NodeKind::Step(StepKind::Assign)
            && let Origin::Stmt(stmt) = origin
            && let Stmt::Assign { target, .. } = body.stmts[stmt]
        {
            let target = BodyNode::Expr(target.into_raw());
            return (target, of(NoteId::Assigns, target));
        }
        let callee = self.callee();
        let mut links = self.graph().links.iter();
        let writes = links.any(|link| link.kind == LinkKind::Writes && link.from == self.id.index);
        if op == ContextOp::State
            && writes
            && let Some(callee) = callee
            && let Expr::Field { base, .. } = body.exprs[callee]
        {
            let changed = BodyNode::Expr(base.into_raw());
            return (changed, of(NoteId::Changes, changed));
        }
        let called = callee.map_or(origin.anchor(), |callee| BodyNode::Expr(callee.into_raw()));
        (origin.anchor(), of(NoteId::Calls, called))
    }

    /// The code of the node, with the function that it stands in. A lambda goes by the declaration around it.
    fn step(&self) -> Link {
        let own = if let BodyPlace::Function(id) = self.id.body.place {
            self.code.body.inner[id].name.clone()
        } else {
            None
        };
        let name = own.or_else(|| self.id.body.item.name.ident().cloned());
        Link {
            at: self.anchor(self.node().origin.anchor()),
            note: Arg::Note(NoteId::StandsIn, name.into_iter().map(Arg::from).collect()),
        }
    }

    /// The name or the value in front of the parentheses of a call.
    fn callee(&self) -> Option<ExprId> {
        if let Origin::Expr(call) = self.node().origin
            && let Expr::Call { callee, .. } = self.code.body.exprs[call]
        {
            Some(callee)
        } else {
            None
        }
    }

    fn calls_a_server(&self, db: &dyn DeclDb) -> bool {
        matches!(&self.node().kind, NodeKind::Call(Callee::Item(item)) if is_exposed(db, item))
    }

    /// What tells why a call needs `op`, where its name alone doesn't.
    fn which(&self, db: &dyn DeclDb, op: ContextOp) -> Option<NoteId> {
        match op {
            _ if self.calls_a_server(db) => Some(NoteId::IsAServerFunction),
            ContextOp::Waits => Some(NoteId::TakesTime),
            ContextOp::CallWrite => Some(NoteId::DoesThat),
            ContextOp::State | ContextOp::StartRead | ContextOp::StartRun | ContextOp::Dom => None,
        }
    }

    /// The name that the called function is declared with.
    fn name_of_callee(&self) -> Option<Name> {
        match &self.node().kind {
            NodeKind::Call(Callee::Item(item)) => item.name.ident().cloned(),
            NodeKind::Call(Callee::Inner(id)) => self.code.body.inner[*id].name.clone(),
            NodeKind::Call(_)
            | NodeKind::Value(_)
            | NodeKind::Part(_)
            | NodeKind::Step(_)
            | NodeKind::Sink(_) => None,
        }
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
