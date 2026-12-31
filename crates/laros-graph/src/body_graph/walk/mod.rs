//! The walk over a typed body that makes its graph. It goes through the code as it's written, and each row of the
//! design's walk table is a branch in here, or in one of the modules below: `blocks` for a statement, `bodies` for a
//! function, `reads` for a value, `calls` for a call and `markup` for what's shown.

mod blocks;
mod bodies;
mod calls;
mod failures;
mod given;
mod handed;
mod markup;
mod reads;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use laros_base::{ArenaMap, ItemKey, ItemKind};
use laros_hir::{
    Body, BodyResolution, Expr, ExprId, FileKind, InnerBodyId, Item, LocalId, Stmt, ValueKind,
};
use laros_types::{BodyTypes, DeclDb, ItemSignatureKind, Ty};

use crate::contexts::Context;
use crate::facts::{Term, TermRoot};

use super::model::{
    BodyPlace, Branch, ItemGraph, Link, LinkEnd, LinkKind, Node, NodeKind, OnFailure, Origin,
    Region, Taker, ValueNode,
};
use bodies::{Capture, Draft, Gives, Making, Source, functions_of};
use failures::on_failure_in;
use reads::Read;

/// A body with what the front end and type checking found out about it.
#[derive(Debug, Clone, Copy)]
pub struct TypedBody<'a> {
    pub body: &'a Body,
    pub names: &'a BodyResolution,
    pub types: &'a BodyTypes,
}

/// The graph of the block of the declaration `item`, in a file of the kind `file`.
#[must_use]
pub fn graph_of(db: &dyn DeclDb, item: &ItemKey, file: FileKind, of: TypedBody<'_>) -> ItemGraph {
    let mut walk = Walk {
        db,
        of,
        item,
        bodies: Vec::new(),
        here: 0,
        functions: functions_of(of),
        on_failure: on_failure_in(of),
        fixed: BTreeMap::new(),
        run_at_once: HashMap::new(),
        declared: ArenaMap::new(),
        locals: ArenaMap::new(),
        homes: ArenaMap::new(),
        captures: Vec::new(),
        terms: ArenaMap::new(),
        own: None,
        deciding: Vec::new(),
        entered: 0,
        around: Around::default(),
    };
    let own = own_context(db, item, file);
    let has_one_region = !item.kind.has_component_body();
    let region = has_one_region.then(|| own.map_or(Region::Callers, Region::Fixed));
    walk.body_at(BodyPlace::Root, region, own, None, |walk| {
        for (at, &param) in (0..).zip(&of.body.params) {
            walk.declare(ValueNode::Param, param, None);
            walk.terms.insert(param, Term::new(TermRoot::Param(at), []));
        }
        walk.declare_self();
        let gives = if let ItemSignatureKind::Function(function) = &db.signature(item).kind {
            Gives::of(&function.return_ty)
        } else {
            Gives::Value
        };
        walk.body(of.body.root, gives);
    });
    let mut graph = walk.finish();
    if item.kind == ItemKind::Store {
        let stmts = of.body.blocks[of.body.root].stmts.iter();
        let functions = stmts.filter_map(|&stmt| {
            let Stmt::Function(function) = of.body.stmts[stmt] else {
                return None;
            };
            Some((of.body.inner[function].name.clone()?, function))
        });
        graph.functions = functions.collect();
    }
    graph
}

/// The context that the code of `item` runs in, if its place fixes one: what it is, or else its `file`.
fn own_context(db: &dyn DeclDb, item: &ItemKey, file: FileKind) -> Option<Context> {
    let is_a_check = |item: Arc<Item>| item.attrs.iter().any(|it| it.as_str() == "validate");
    let of_the_file = context_of_a_file(file);
    // The value of a constant in a worker's file may wait for something.
    if of_the_file != Some(Context::Worker)
        && (item.kind == ItemKind::Constant || db.item(item).is_some_and(is_a_check))
    {
        return Some(Context::Pure);
    }
    of_the_file
}

/// The context that a file of the kind `file` fixes for its functions.
pub(crate) const fn context_of_a_file(file: FileKind) -> Option<Context> {
    match file {
        FileKind::Worker => Some(Context::Worker),
        FileKind::RouteServer | FileKind::Server | FileKind::Database => Some(Context::Server),
        FileKind::Test => Some(Context::Test),
        FileKind::Page
        | FileKind::Layout
        | FileKind::NotFound
        | FileKind::Forbidden
        | FileKind::Client
        | FileKind::Component
        | FileKind::Store
        | FileKind::Content
        | FileKind::Tokens
        | FileKind::Config
        | FileKind::Ordinary
        | FileKind::Ignored => None,
    }
}

struct Walk<'a> {
    db: &'a dyn DeclDb,
    of: TypedBody<'a>,
    item: &'a ItemKey,
    /// All bodies so far, in written order.
    bodies: Vec<Making>,
    /// The one that's being walked, by its place among them.
    here: usize,
    /// Which function each name of one stands for.
    functions: ArenaMap<LocalId, InnerBodyId>,
    /// What becomes of a failure of each call, by the call, where the code says it.
    on_failure: ArenaMap<ExprId, OnFailure>,
    /// The context of each function that's handed to something that fixes it.
    fixed: BTreeMap<InnerBodyId, Context>,
    /// Each body that a call runs right away, with the body and the region of that call: it runs there too.
    run_at_once: HashMap<BodyPlace, (usize, u32)>,
    /// The body and the node of each function that's declared in a block.
    declared: ArenaMap<LocalId, (usize, u32)>,
    /// What each name stands for: its own node, or for one that a pattern binds, what the pattern matched.
    locals: ArenaMap<LocalId, Vec<Read>>,
    /// The body that declares each function of a block, which code may name in front of it.
    homes: ArenaMap<LocalId, usize>,
    captures: Vec<Capture>,
    /// Which value a name stands for, where the code says it: a parameter of the declaration, and a constant that's set
    /// to one or to `Viewer`.
    terms: ArenaMap<LocalId, Term>,
    /// The `self` of a method.
    own: Option<Read>,
    /// The nodes that decide whether the code runs that's being walked, those of the code around a part too.
    deciding: Vec<(u32, Branch)>,
    /// How many pieces of code the walk has gone into.
    entered: u32,
    around: Around,
}

/// What the code that's being walked stands in.
#[derive(Debug, Clone, Copy, Default)]
struct Around {
    /// `None` straight in a component's body, where each statement has its own.
    region: Option<u32>,
    part: Option<u32>,
    /// Where in [`Walk::deciding`] those begin that count here. A branch in markup is a part, which the nodes around it
    /// decide about, and it decides alone about what it holds.
    decided_from: usize,
}

/// Code that made a node or a link, and its place among all the code of the body.
#[derive(Debug, Clone, Copy)]
struct Cause {
    origin: Origin,
    place: u32,
}

impl Walk<'_> {
    /// Goes into the code `origin`. What's gone into first stands first in the file.
    fn enter(&mut self, origin: Origin) -> Cause {
        let place = self.entered;
        self.entered += 1;
        Cause { origin, place }
    }

    /// Walks a piece of code with `around` around it.
    fn within<T>(&mut self, around: Around, walk: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::replace(&mut self.around, around);
        let result = walk(self);
        self.around = outer;
        result
    }

    /// Walks the code in the branch `branch` of what the nodes `by` decide.
    fn decided(&mut self, by: &[u32], branch: Branch, walk: impl FnOnce(&mut Self)) {
        let outer = self.deciding.len();
        for &node in by {
            let decides = (node, branch);
            if !self.deciding[self.around.decided_from..].contains(&decides) {
                self.deciding.push(decides);
            }
        }
        walk(self);
        self.deciding.truncate(outer);
    }

    fn region(&mut self, region: Region) -> u32 {
        let regions = &mut self.bodies[self.here].graph.regions;
        let known = regions.iter().position(|it| *it == region);
        let at = known.unwrap_or_else(|| {
            regions.push(region);
            regions.len() - 1
        });
        number(at)
    }

    /// Makes a node, and the links that each one gets by where it stands.
    fn node(&mut self, kind: NodeKind, cause: Cause, ty: Option<Ty>) -> u32 {
        let region = match self.around.region {
            Some(region) => region,
            None => self.region(Region::Fixed(Context::Pure)),
        };
        let is_part = matches!(kind, NodeKind::Part(_));
        let nodes = &mut self.bodies[self.here].graph.nodes;
        let node = number(nodes.len());
        nodes.push(Node {
            kind,
            origin: cause.origin,
            region,
            ty,
            on_failure: None,
            given: Box::default(),
            may_fail: false,
        });
        if let Some(part) = self.around.part.filter(|_| is_part) {
            self.link(LinkKind::Inside, part, LinkEnd::Node(node), cause);
        }
        for at in self.around.decided_from..self.deciding.len() {
            let (by, branch) = self.deciding[at];
            self.link(LinkKind::Control(branch), by, LinkEnd::Node(node), cause);
        }
        node
    }

    fn link(&mut self, kind: LinkKind, from: u32, to: LinkEnd, cause: Cause) {
        let body = self.here;
        let from = Source::Node { body, node: from };
        let draft = Draft::plain(kind, from, to, cause);
        self.bodies[body].links.push(draft);
    }

    /// Links the node to each value that it's made from.
    fn uses(&mut self, reads: &[Read], node: u32) {
        self.take(LinkKind::Uses, reads, node, None);
    }

    /// The same where the `taker` in the node gets the values.
    fn take(&mut self, kind: LinkKind, reads: &[Read], node: u32, taker: Option<Taker>) {
        let links = reads.iter().map(|read| Draft {
            from: read.from,
            link: Link {
                fields: read.fields.as_slice().into(),
                is_awaited: read.is_awaited,
                is_condition: read.is_condition,
                taker,
                status: read.status,
                ..Link::plain(kind, LinkEnd::Node(node), read.cause.origin)
            },
            place: read.cause.place,
        });
        self.bodies[self.here].links.extend(links);
    }

    /// Reads the node of this body.
    fn read_of(&self, node: u32, cause: Cause) -> Read {
        let body = self.here;
        Read::whole(Source::Node { body, node }, cause)
    }

    /// The nodes of this body among those that code reads.
    fn nodes_of(&self, reads: &[Read]) -> Vec<u32> {
        let node = |read: &Read| match read.from {
            Source::Node { body, node } if body == self.here => Some(node),
            Source::Node { .. } | Source::Function(_) => None,
        };
        reads.iter().filter_map(node).collect()
    }

    /// A value that's declared.
    fn value(&mut self, kind: ValueKind, local: LocalId, init: Option<ExprId>) {
        let ty = self.of.types.local_ty.get(local);
        let is_live = ty.is_some_and(Ty::is_live);
        let starts_reads = match kind {
            ValueKind::Derived | ValueKind::Source => true,
            ValueKind::Const => is_live,
            ValueKind::Mut | ValueKind::UrlMut | ValueKind::LocalMut => false,
        };
        let context = if starts_reads {
            Context::Initializer
        } else {
            Context::Pure
        };
        let region = self.around.region;
        let region = region.unwrap_or_else(|| self.region(Region::Fixed(context)));
        if kind == ValueKind::Const
            && let Some(init) = init
        {
            let term = self.term_of(init);
            self.terms.insert(local, term);
        }
        let kind = match kind {
            _ if is_live => ValueNode::Live,
            ValueKind::Const => ValueNode::Const,
            ValueKind::Mut => ValueNode::Mut,
            ValueKind::Derived => ValueNode::Derived,
            ValueKind::Source => ValueNode::Source,
            ValueKind::UrlMut => ValueNode::UrlMut,
            ValueKind::LocalMut => ValueNode::LocalMut,
        };
        let around = Around {
            region: Some(region),
            ..self.around
        };
        self.within(around, |this| {
            this.declare(kind, local, init);
        });
    }

    /// Makes the node for the `self` of a method, if its code reads it.
    fn declare_self(&mut self) {
        let mut code = self.of.body.exprs.iter();
        let own = code.find(|(_, it)| **it == Expr::SelfValue);
        if let Some((own, _)) = own.filter(|_| self.item.container.is_some()) {
            let cause = self.enter(Origin::Expr(own));
            let ty = self.of.types.expr_ty.get(own).cloned();
            let node = self.node(NodeKind::Value(ValueNode::Param), cause, ty);
            self.own = Some(self.read_of(node, cause));
        }
    }

    /// Makes the node of a name that's bound to a value of its own.
    fn declare(&mut self, kind: ValueNode, local: LocalId, init: Option<ExprId>) -> u32 {
        let cause = self.enter(Origin::Local(local));
        let ty = self.of.types.local_ty.get(local).cloned();
        let node = self.node(NodeKind::Value(kind), cause, ty);
        if let Some(init) = init {
            let reads = self.reads(init);
            self.uses(&reads, node);
        }
        let read = self.read_of(node, cause);
        self.locals.insert(local, vec![read]);
        node
    }
}

fn number(at: usize) -> u32 {
    u32::try_from(at).expect("a body has fewer than 2^32 nodes, and a `match` fewer arms")
}
