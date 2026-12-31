//! An error of the graph in words: which code it is, and what it does there.

mod around;
mod elsewhere;
mod failure;

use std::sync::Arc;

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{E001, E002, E003, E004, E009};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, BodyPart, BodyRef, Diagnostic, Link, Message, NoteId,
};
use laros_hir::{Body, ContextOp, Expr, ExprId, Stmt};
use laros_types::DeclDb;

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, LinkEnd, LinkKind, Node, NodeId, NodeKind, Origin,
    StepKind, ValueNode,
};
use crate::contexts::Context;

use super::context_check::{GraphCase, GraphError};
use super::seeds::is_exposed;
use around::Around;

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
    let steps: Vec<Link> = steps.map(|node| step(node, code_of)).collect();
    with_its_ends(db, code_of, error).with_chain(steps)
}

/// The line for `node` in the way of an error.
pub(crate) fn step(node: &NodeId, code_of: &dyn Fn(&ItemKey) -> CodeOf) -> Link {
    Place::of(node, code_of).step()
}

/// The code in front of the parentheses, if `node` is a call.
pub(crate) fn called_in(node: &NodeId, code_of: &dyn Fn(&ItemKey) -> CodeOf) -> Option<Arg> {
    let of = Place::of(node, code_of);
    let called = of.callee()?;
    Some(Arg::Quote(of.anchor(BodyNode::Expr(called.into_raw()))))
}

/// The value that the function is called on, if `node` is such a call: `turnOn` in `turnOn.run()`.
pub(crate) fn called_on(node: &NodeId, code_of: &dyn Fn(&ItemKey) -> CodeOf) -> Option<Arg> {
    let of = Place::of(node, code_of);
    let Expr::Field { base, .. } = of.code.body.exprs[of.callee()?] else {
        return None;
    };
    Some(Arg::Quote(of.anchor(BodyNode::Expr(base.into_raw()))))
}

/// The error without the way between its two ends.
fn with_its_ends(
    db: &dyn DeclDb,
    code_of: &dyn Fn(&ItemKey) -> CodeOf,
    error: &GraphError,
) -> Diagnostic {
    let refused = Place::of(&error.refused_at, code_of);
    let (context, op) = match &error.case {
        &GraphCase::Context { context, op } => (context, op),
        GraphCase::WrongPlace(why) => {
            let from = Place::of(&error.from, code_of);
            return elsewhere::told(db, &refused, &from, why);
        }
        GraphCase::Question => return refused.question(),
    };
    let (marked, what) = refused.does(op == ContextOp::State);
    let marked = refused.anchor(marked);
    let around = Around::of(&refused.code, refused.id, context);
    if error.from == error.refused_at {
        let does = match refused.which(db, op) {
            Some(which) => what.which(which.into()),
            None => what.said(),
        };
        return Diagnostic::new(message(context, op, around, does), marked);
    }
    let from = Place::of(&error.from, code_of);
    let (_, done) = from.does(op == ContextOp::State);
    if op == ContextOp::Waits
        && !matches!(around, Around::Question(_))
        && from.calls_a_server(db)
        && let (Some(name), Some(server)) = (refused.name_of_callee(), from.name_of_callee())
    {
        let who = around.said();
        return Diagnostic::new(E003::ForAServer { who, name, server }, marked);
    }
    let does = what.which(done.said());
    Diagnostic::new(message(context, op, around, does), marked)
}

/// What some code does, like "assigns `total`".
struct Doing(NoteId, Arg);

impl Doing {
    fn said(self) -> Arg {
        Arg::Note(self.0, [self.1].into())
    }

    /// "calls `clear`, which assigns `text`".
    fn which(self, does: Arg) -> Arg {
        let note = if self.0 == NoteId::Reads {
            NoteId::ReadsWhich
        } else {
            NoteId::CallsWhich
        };
        Arg::Note(note, [self.1, does].into())
    }
}

fn message(context: Context, op: ContextOp, around: Around, does: Arg) -> Message {
    let is_markup = matches!(around, Around::Markup);
    let is_question = matches!(around, Around::Question(_));
    let who = around.said();
    let may_start_runs = context.rule().allows(ContextOp::StartRun);
    match op {
        ContextOp::State if context == Context::Effect => E001::Effect { who, does }.into(),
        ContextOp::State if context == Context::Task => E001::Task { who, does }.into(),
        ContextOp::State if is_question => E001::Question { who, does }.into(),
        ContextOp::State => E001::ByItself { who, does }.into(),
        ContextOp::StartRead | ContextOp::StartRun | ContextOp::CallWrite if is_question => {
            E002::Question { who, does }.into()
        }
        ContextOp::StartRead if is_markup => E002::Markup { does }.into(),
        ContextOp::StartRead => E002::Value { who, does }.into(),
        ContextOp::StartRun => E002::Run { who, does }.into(),
        ContextOp::CallWrite if may_start_runs => E002::Write { who, does }.into(),
        ContextOp::CallWrite => E002::WriteByItself { who, does }.into(),
        ContextOp::Waits if is_question => E003::Question { who, does }.into(),
        ContextOp::Waits if is_markup => E003::Markup { does }.into(),
        ContextOp::Waits => E003::Waits { who, does }.into(),
        ContextOp::Dom if context == Context::Server => E004::Server { does }.into(),
        ContextOp::Dom if context == Context::Worker => E004::Worker { does }.into(),
        ContextOp::Dom => E004::Shown { who, does }.into(),
        ContextOp::ShowPrompt if context == Context::Task => E009::PromptInARun { who }.into(),
        ContextOp::Asks | ContextOp::ShowPrompt => E009::Prompt { who }.into(),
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

    /// What the node does, and the code to mark for it. `changes` says that it's about state.
    fn does(&self, changes: bool) -> (BodyNode, Doing) {
        let (body, origin) = (&self.code.body, self.node().origin);
        let of = |note, code: BodyNode| Doing(note, Arg::Quote(self.anchor(code)));
        if self.node().kind == NodeKind::Step(StepKind::Assign)
            && let Origin::Stmt(stmt) = origin
            && let Stmt::Assign { target, .. } = body.stmts[stmt]
        {
            let target = BodyNode::Expr(target.into_raw());
            return (target, of(NoteId::Assigns, target));
        }
        if self.node().kind == NodeKind::Value(ValueNode::Dom) {
            let used = self.read_of_the_page();
            return (used, of(NoteId::Uses, used));
        }
        let callee = self.callee();
        let mut links = self.graph().links.iter();
        let writes = links.any(|link| link.kind == LinkKind::Writes && link.from == self.id.index);
        if changes
            && writes
            && matches!(self.node().kind, NodeKind::Call(_))
            && let Some(callee) = callee
            && let Expr::Field { base, .. } = body.exprs[callee]
        {
            let changed = BodyNode::Expr(base.into_raw());
            return (changed, of(NoteId::Changes, changed));
        }
        let whole = origin.anchor();
        let Some(callee) = callee else {
            // Neither has parentheses, and nor have a tag and a function that's a handler itself: `on:click=@{start}`.
            let is_a_constant = matches!(&self.node().kind, NodeKind::Call(Callee::Item(item))
                if item.kind == ItemKind::Constant);
            let is_a_variable = matches!(&self.node().kind, NodeKind::Value(_));
            let does = if is_a_constant || is_a_variable {
                NoteId::Reads
            } else {
                NoteId::Calls
            };
            return (whole, of(does, whole));
        };
        (whole, of(NoteId::Calls, BodyNode::Expr(callee.into_raw())))
    }

    /// The code that reads the node of `dom` or of an element, as far as it goes: `dom.window.innerWidth`, and
    /// `dom.window.confirm` of a call.
    fn read_of_the_page(&self) -> BodyNode {
        let mut links = self.graph().links.iter();
        let Some(link) = links.find(|link| link.from == self.id.index) else {
            return self.node().origin.anchor();
        };
        if let LinkEnd::Node(index) = link.to
            && let taker = &self.graph().nodes[index as usize]
            && matches!(taker.kind, NodeKind::Call(Callee::Package(_)))
            && let Origin::Expr(call) = taker.origin
            && let Expr::Call { callee, .. } = self.code.body.exprs[call]
            && let Expr::Field { base, .. } = self.code.body.exprs[callee]
            && link.cause == Origin::Expr(base)
        {
            return BodyNode::Expr(callee.into_raw());
        }
        link.cause.anchor()
    }

    /// The code of the node, with the function that it stands in. A lambda and a block go by the function around them.
    fn step(&self) -> Link {
        let bodies = &self.code.graph.bodies;
        let around = |place: &BodyPlace| bodies.iter().find(|it| it.id.place == *place)?.around;
        let mut places = std::iter::successors(Some(self.id.body.place), around);
        let own = places.find_map(|place| {
            let BodyPlace::Function(id) = place else {
                return None;
            };
            self.code.body.inner[id].name.clone()
        });
        let name = own.or_else(|| self.id.body.item.name.ident().cloned());
        Link {
            at: self.anchor(if self.node().kind == NodeKind::Value(ValueNode::Dom) {
                self.read_of_the_page()
            } else {
                self.node().origin.anchor()
            }),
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
            ContextOp::State
            | ContextOp::StartRead
            | ContextOp::StartRun
            | ContextOp::Dom
            | ContextOp::Asks
            | ContextOp::ShowPrompt => None,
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
