//! The walk over a typed body that makes its graph. It goes through the code as it's written, and each row of the
//! design's walk table is a branch in here, for a statement, or in one of the modules below: `reads` for a value,
//! `calls` for a call and `markup` for what's shown.

mod calls;
mod markup;
mod reads;

use laros_base::{ArenaMap, ItemKey};
use laros_hir::{
    BlockId, BlockRole, Body, BodyResolution, ExprId, FileKind, LocalId, Stmt, StmtId, ValueKind,
};
use laros_types::{BodyTypes, DeclDb, Ty};

use crate::contexts::Context;

use super::model::{
    BodyGraph, BodyId, ItemGraph, Link, LinkEnd, LinkKind, Node, NodeKind, Origin, Region,
    ValueNode,
};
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
    let own_context = own_context(file);
    let mut walk = Walk {
        db,
        of,
        graph: BodyGraph {
            id: BodyId::Root,
            nodes: Vec::new(),
            links: Vec::new(),
            regions: Vec::new(),
            own_context,
        },
        links: Vec::new(),
        locals: ArenaMap::new(),
        entered: 0,
        around: Around::default(),
    };
    if !item.kind.has_component_body() {
        let region = own_context.map_or(Region::Callers, Region::Fixed);
        walk.around.region = Some(walk.region(region));
    }
    for &param in &of.body.params {
        walk.declare(ValueNode::Param, param, None);
    }
    walk.block(of.body.root);
    ItemGraph {
        bodies: vec![walk.finish()],
    }
}

/// The context that a file of the kind `file` fixes for its functions.
fn own_context(file: FileKind) -> Option<Context> {
    match file {
        FileKind::RouteServer | FileKind::Server | FileKind::Database => Some(Context::Server),
        FileKind::Worker => Some(Context::Worker),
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
    graph: BodyGraph,
    /// The links so far, each with the place of its cause.
    links: Vec<(u32, Link)>,
    /// What each name stands for: its own node, or for one that a pattern binds, what the pattern matched.
    locals: ArenaMap<LocalId, Vec<Read>>,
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
    /// The nearest node that decides whether this code runs.
    decided_by: Option<u32>,
}

/// Code that made a node or a link, and its place among all the code of the body.
#[derive(Debug, Clone, Copy)]
struct Cause {
    origin: Origin,
    place: u32,
}

impl Walk<'_> {
    fn finish(mut self) -> BodyGraph {
        self.links.sort_by_key(|(place, link)| (*place, link.kind));
        self.graph.links = self.links.into_iter().map(|(_, link)| link).collect();
        self.graph
    }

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

    fn region(&mut self, region: Region) -> u32 {
        let regions = &mut self.graph.regions;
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
        let node = number(self.graph.nodes.len());
        self.graph.nodes.push(Node {
            kind,
            origin: cause.origin,
            region,
            ty,
        });
        if let Some(part) = self.around.part.filter(|_| is_part) {
            self.link(LinkKind::Inside, part, LinkEnd::Node(node), cause);
        }
        if let Some(condition) = self.around.decided_by {
            self.link(LinkKind::Control, condition, LinkEnd::Node(node), cause);
        }
        node
    }

    fn link(&mut self, kind: LinkKind, from: u32, to: LinkEnd, cause: Cause) {
        let link = Link {
            kind,
            from,
            to,
            fields: Box::default(),
            is_awaited: false,
            cause: cause.origin,
        };
        self.links.push((cause.place, link));
    }

    /// Links the node to each value that it's made from.
    fn uses(&mut self, reads: &[Read], node: u32) {
        self.take(LinkKind::Uses, reads, node);
    }

    fn take(&mut self, kind: LinkKind, reads: &[Read], node: u32) {
        for read in reads {
            let link = Link {
                kind,
                from: read.node,
                to: LinkEnd::Node(node),
                fields: read.fields.clone().into_boxed_slice(),
                is_awaited: read.is_awaited,
                cause: read.cause.origin,
            };
            self.links.push((read.cause.place, link));
        }
    }

    fn block(&mut self, block: BlockId) {
        let of = self.of;
        let block = &of.body.blocks[block];
        for &stmt in &block.stmts {
            laros_base::maybe_grow(|| self.stmt(stmt, block.role));
        }
    }

    fn stmt(&mut self, stmt: StmtId, role: BlockRole) {
        let of = self.of;
        match &of.body.stmts[stmt] {
            &Stmt::Value {
                kind, local, init, ..
            } => self.value(kind, local, init),
            &Stmt::Expr(value) if role == BlockRole::Markup => self.shown(value),
            &Stmt::Expr(value) => {
                self.reads(value);
            }
            &Stmt::Markup(element) => self.element(element),
            // The rows of the walk table that aren't built yet.
            Stmt::Ref { .. }
            | Stmt::Mount { .. }
            | Stmt::Effect { .. }
            | Stmt::Function(_)
            | Stmt::Assign { .. }
            | Stmt::If { .. }
            | Stmt::For { .. }
            | Stmt::While { .. }
            | Stmt::Return(_)
            | Stmt::AfterResponse(_)
            | Stmt::Head(_)
            | Stmt::Assert(_)
            | Stmt::Mock { .. }
            | Stmt::Provide(_)
            | Stmt::Setting { .. }
            | Stmt::EnvDefault { .. }
            | Stmt::Catch { .. } => {}
            Stmt::Break | Stmt::Continue | Stmt::Style(_) | Stmt::Refused(_) | Stmt::Missing => {}
        }
    }

    /// A value that's declared.
    fn value(&mut self, kind: ValueKind, local: LocalId, init: Option<ExprId>) {
        let ty = self.of.types.local_ty.get(local);
        let is_live = ty.is_some_and(Ty::is_live);
        let starts_reads = is_live || matches!(kind, ValueKind::Derived | ValueKind::Source);
        let context = if starts_reads {
            Context::Initializer
        } else {
            Context::Pure
        };
        let region = self.around.region;
        let region = region.unwrap_or_else(|| self.region(Region::Fixed(context)));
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
        self.within(around, |this| this.declare(kind, local, init));
    }

    /// Makes the node of a name that's bound to a value of its own.
    fn declare(&mut self, kind: ValueNode, local: LocalId, init: Option<ExprId>) {
        let cause = self.enter(Origin::Local(local));
        let ty = self.of.types.local_ty.get(local).cloned();
        let node = self.node(NodeKind::Value(kind), cause, ty);
        if let Some(init) = init {
            let reads = self.reads(init);
            self.uses(&reads, node);
        }
        self.locals.insert(local, vec![Read::whole(node, cause)]);
    }
}

fn number(at: usize) -> u32 {
    u32::try_from(at).expect("a body has fewer than 2^32 nodes")
}
