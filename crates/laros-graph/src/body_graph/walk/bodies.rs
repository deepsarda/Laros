//! The bodies inside a body: functions and lambdas, whose code runs when something calls them, and what they read of the
//! code around them.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_hir::{Expr, ExprId, InnerBodyId, LocalId, Resolution, StatusPart, Stmt, ValueKind};
use laros_types::Ty;

use super::super::model::{
    BodyGraph, BodyId, BodyPlace, ItemGraph, Link, LinkEnd, LinkKind, Node, NodeId, NodeKind,
    Origin, Region, ValueNode,
};
use super::failures::is_unfinished;
use super::reads::Read;
use super::{ArenaMap, Around, Cause, TypedBody, Walk, number};
use crate::contexts::Context;

/// A body whose graph is being made.
#[derive(Debug)]
pub(super) struct Making {
    pub(super) graph: BodyGraph,
    pub(super) links: Vec<Draft>,
    /// The body around it, by its place among all of them.
    around: Option<usize>,
    /// The node in the body around it that holds it as a value.
    value: Option<u32>,
    /// The node in here for each value of a body around it that it reads.
    captured: BTreeMap<Outer, u32>,
    pub(super) gives: Gives,
}

/// What a body gives to whoever runs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Gives {
    Nothing,
    Value,
    /// It's walked as markup, so it makes the parts that it would make in a component.
    Markup,
}

impl Gives {
    /// What a body gives whose value has the type `ty`.
    pub(super) fn of(ty: &Ty) -> Self {
        if *ty == Ty::Void {
            Self::Nothing
        } else if is_markup(ty) {
            Self::Markup
        } else {
            Self::Value
        }
    }
}

/// Whether a value of the type `ty` is markup, if there is one.
pub(super) fn is_markup(ty: &Ty) -> bool {
    laros_types::is_std_named(ty.behind_null(), "Markup")
}

/// A link before it's known where a function that it comes from is declared, since code may name one in front of it.
#[derive(Debug)]
pub(super) struct Draft {
    /// Where `link` starts.
    pub(super) from: Source,
    pub(super) link: Link,
    /// The place of its cause among the code of the body.
    pub(super) place: u32,
}

impl Draft {
    pub(super) fn plain(kind: LinkKind, from: Source, to: LinkEnd, cause: Cause) -> Self {
        Self {
            from,
            link: Link::plain(kind, to, cause.origin),
            place: cause.place,
        }
    }
}

/// The node that a value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Source {
    Node {
        body: usize,
        node: u32,
    },
    /// That of a function that's declared in the block.
    Function(LocalId),
}

/// What code reads of a body around it: a value, and whether that's only the answer in it, see [`Read::is_answer`].
type Outer = (Source, bool);

/// A name of a body around the code that reads it.
#[derive(Debug)]
pub(super) struct Capture {
    of: Outer,
    reader: usize,
    fields: Vec<Name>,
    status: Option<StatusPart>,
    cause: Cause,
}

impl Capture {
    /// The code only reads what `read` does of it.
    pub(super) fn goes_on(&mut self, read: &Read) {
        self.fields.clone_from(&read.fields);
        self.status = read.status;
        self.cause = read.cause;
    }
}

/// What a function holds: which one, by the place of its body, and what of which value.
type Held = (usize, Source, Vec<Name>, Option<StatusPart>);

/// Which function each name stands for: that of a `function` in the block, and a constant that's set to a lambda or to
/// such a name.
pub(super) fn functions_of(of: TypedBody<'_>) -> ArenaMap<LocalId, InnerBodyId> {
    let mut functions = ArenaMap::new();
    for (id, inner) in of.body.inner.iter() {
        if let Some(local) = inner.local {
            functions.insert(local, id);
        }
    }
    for (_, stmt) in of.body.stmts.iter() {
        let &Stmt::Value {
            kind: ValueKind::Const,
            local,
            init: Some(init),
            ..
        } = stmt
        else {
            continue;
        };
        let function = match (&of.body.exprs[init], of.names.expr_resolutions.get(init)) {
            (&Expr::Lambda(lambda), _) => Some(lambda),
            (Expr::Path(_), Some(&Resolution::Local(named))) => functions.get(named).copied(),
            _ => None,
        };
        if let Some(function) = function {
            functions.insert(local, function);
        }
    }
    functions
}

impl Walk<'_> {
    /// Walks the body `place`, whose code sits in the region `region`, if in one alone. `value` is the node that holds it.
    pub(super) fn body_at(
        &mut self,
        place: BodyPlace,
        region: Option<Region>,
        own_context: Option<Context>,
        value: Option<u32>,
        walk: impl FnOnce(&mut Self),
    ) {
        let outer = self.here;
        let around = self.bodies.get(outer).filter(|_| place != BodyPlace::Root);
        let around = around.map(|body| body.graph.id.place);
        self.here = self.bodies.len();
        self.bodies.push(Making {
            graph: BodyGraph {
                id: self.id(place),
                around,
                nodes: Vec::new(),
                links: Vec::new(),
                regions: Vec::new(),
                own_context,
                result: None,
            },
            links: Vec::new(),
            around: around.map(|_| outer),
            value,
            captured: BTreeMap::new(),
            gives: Gives::Nothing,
        });
        let around = Around {
            region: region.map(|region| self.region(region)),
            part: None,
            decided_from: self.deciding.len(),
        };
        self.within(around, walk);
        self.here = outer;
    }

    /// Walks a body that's a block, or another piece of code that runs at its own time, always in the context `context`.
    pub(super) fn block_at(
        &mut self,
        place: BodyPlace,
        context: Context,
        value: Option<u32>,
        walk: impl FnOnce(&mut Self),
    ) {
        self.body_at(place, Some(Region::Fixed(context)), None, value, walk);
    }

    pub(super) fn id(&self, place: BodyPlace) -> BodyId {
        BodyId {
            item: self.item.clone(),
            place,
        }
    }

    /// A function that's declared in the block.
    pub(super) fn nested_function(&mut self, id: InnerBodyId) {
        let Some(local) = self.of.body.inner[id].local else {
            return;
        };
        let cause = self.enter(Origin::Local(local));
        let ty = self.of.types.local_ty.get(local).cloned();
        let node = self.function(id, cause, ty);
        self.declared.insert(local, (self.here, node));
    }

    pub(super) fn lambda(&mut self, expr: ExprId, id: InnerBodyId, cause: Cause) -> Read {
        let ty = self.of.types.expr_ty.get(expr).cloned();
        let node = self.function(id, cause, ty);
        self.read_of(node, cause)
    }

    /// Makes the node of a function as a value, and walks its body.
    fn function(&mut self, id: InnerBodyId, cause: Cause, ty: Option<Ty>) -> u32 {
        let of = self.of;
        let inner = &of.body.inner[id];
        let gives = if let Some(Ty::Fn(function)) = &ty {
            Gives::of(&function.ret)
        } else {
            Gives::Value
        };
        let node = self.node(NodeKind::Value(ValueNode::Function(id)), cause, ty);
        let region = self
            .fixed
            .get(&id)
            .map_or(Region::Callers, |&it| Region::Fixed(it));
        let place = BodyPlace::Function(id);
        self.body_at(place, Some(region), None, Some(node), |this| {
            let params = inner.params.iter();
            let params = params.map(|&(it, _)| (it, this.declare(ValueNode::Param, it, None)));
            let params: BTreeMap<_, _> = params.collect();
            for (param, default) in &inner.param_defaults {
                let reads = this.reads(*default);
                this.uses(&reads, params[param]);
            }
            this.body(inner.block, gives);
        });
        node
    }

    /// Reads a name that stands for `read`. One of a body around this one is read through a node of its own in here.
    pub(super) fn read_name(&mut self, read: &Read, cause: Cause) -> Read {
        let mut read = Read {
            cause,
            ..read.clone()
        };
        let captured = self
            .home_of(read.from)
            .and_then(|home| self.captured(self.here, home, (read.from, read.is_answer), cause));
        if let Some(node) = captured {
            read.capture = Some(self.captures.len());
            self.captures.push(Capture {
                of: (read.from, read.is_answer),
                reader: self.here,
                fields: read.fields.clone(),
                status: read.status,
                cause,
            });
            read.from = Source::Node {
                body: self.here,
                node,
            };
        }
        read
    }

    /// Notes that code calls a function of the block by its name. That's no read of its value, but a lambda around the call
    /// holds what the function holds.
    pub(super) fn name_called(&mut self, callee: ExprId) {
        let Some(&Resolution::Local(local)) = self.of.names.expr_resolutions.get(callee) else {
            return;
        };
        let read = self.locals.get(local).and_then(|reads| reads.first());
        let from = read.map_or(Source::Function(local), |read| read.from);
        let cause = self.enter(Origin::Expr(callee));
        let Some(home) = self.home_of(from) else {
            return;
        };
        let mut reader = self.here;
        while reader != home
            && let Some(around) = self.bodies[reader].around
        {
            if self.bodies[reader].value.is_some() {
                let of = (from, false);
                self.captured(around, home, of, cause);
                self.captures.push(Capture {
                    of,
                    reader,
                    fields: Vec::new(),
                    status: None,
                    cause,
                });
                return;
            }
            reader = around;
        }
    }

    /// The body whose node `from` is.
    fn home_of(&self, from: Source) -> Option<usize> {
        match from {
            Source::Node { body, .. } => Some(body),
            Source::Function(local) => self.homes.get(local).copied(),
        }
    }

    /// The node in the body `at` for what it reads `of` the body `home` around it. Each body between has one too, so
    /// that no link crosses more than one border. `None` in `home` itself.
    fn captured(&mut self, at: usize, home: usize, of: Outer, cause: Cause) -> Option<u32> {
        if at == home {
            return None;
        }
        if let Some(&node) = self.bodies[at].captured.get(&of) {
            return Some(node);
        }
        let around = self.bodies[at].around?;
        let outer = laros_base::maybe_grow(|| self.captured(around, home, of, cause));
        let (from, is_answer) = of;
        let outer = outer.map_or(from, |node| Source::Node { body: around, node });
        let ty = match (from, cause.origin) {
            (_, Origin::Expr(name)) if is_answer => self.of.types.expr_ty.get(name).cloned(),
            (Source::Node { body, node }, _) => {
                self.bodies[body].graph.nodes[node as usize].ty.clone()
            }
            (Source::Function(_), _) => None,
        };
        let graph = &mut self.bodies[at].graph;
        let node = number(graph.nodes.len());
        graph.nodes.push(Node {
            kind: NodeKind::Value(ValueNode::Captured),
            origin: cause.origin,
            region: 0,
            ty,
            on_failure: None,
            given: Box::default(),
            may_fail: false,
        });
        let to = LinkEnd::Inner(NodeId {
            body: graph.id.clone(),
            index: node,
        });
        self.bodies[at].captured.insert(of, node);
        self.bodies[around]
            .links
            .push(Draft::plain(LinkKind::Uses, outer, to, cause));
        Some(node)
    }

    /// Sets the region of each function that was handed over, now that it's known who took it. The body around one
    /// stands in front of it.
    fn place_the_handed(&mut self) {
        for at in 0..self.bodies.len() {
            let place = self.bodies[at].graph.id.place;
            // The action may stand behind the function that's its task.
            let context = if let BodyPlace::Function(function) = place {
                self.fixed.get(&function)
            } else {
                None
            };
            let region = match (context, self.run_at_once.get(&place)) {
                (Some(&context), _) => Region::Fixed(context),
                (None, Some(&(around, region))) => {
                    self.bodies[around].graph.regions[region as usize]
                }
                (None, None) => continue,
            };
            self.bodies[at].graph.regions[0] = region;
        }
    }

    pub(super) fn finish(mut self) -> ItemGraph {
        self.place_the_handed();
        let mut held = BTreeSet::new();
        for capture in std::mem::take(&mut self.captures) {
            self.hold(&capture, &mut held);
        }
        let is_unfinished = is_unfinished(self.of);
        let declared = self.declared;
        let bodies = self.bodies.into_iter().enumerate();
        let bodies = bodies.map(
            |(
                at,
                Making {
                    mut graph,
                    mut links,
                    ..
                },
            )| {
                links.sort_by_key(|draft| (draft.place, draft.link.kind));
                let links = links.into_iter().filter_map(|draft| {
                    let (body, from) = placed(&declared, draft.from)?;
                    (body == at).then_some(Link { from, ..draft.link })
                });
                graph.links = links.collect();
                graph
            },
        );
        ItemGraph {
            bodies: bodies.collect(),
            functions: Vec::new(),
            is_unfinished,
        }
    }

    /// Links what a function reads around it with the function's value, which holds it wherever it goes. `held` are the
    /// links that are there already.
    fn hold(&mut self, capture: &Capture, held: &mut BTreeSet<Held>) {
        let home = self.home_of(capture.of.0);
        let mut at = capture.reader;
        while let Some(around) = self.bodies[at].around
            && home != Some(at)
        {
            let node = self.bodies[around].captured.get(&capture.of);
            let from = node.map_or(capture.of.0, |&node| Source::Node { body: around, node });
            // A function that calls itself holds nothing by that.
            let value = self.bodies[at].value;
            let value =
                value.filter(|&value| placed(&self.declared, from) != Some((around, value)));
            if let Some(value) = value
                && held.insert((at, from, capture.fields.clone(), capture.status))
            {
                let to = LinkEnd::Node(value);
                let mut draft = Draft::plain(LinkKind::Uses, from, to, capture.cause);
                draft.link.fields = capture.fields.as_slice().into();
                draft.link.status = capture.status;
                self.bodies[around].links.push(draft);
            }
            at = around;
        }
    }
}

/// The body and the node of a value. A function has none where an error took its declaration out.
fn placed(declared: &ArenaMap<LocalId, (usize, u32)>, from: Source) -> Option<(usize, u32)> {
    match from {
        Source::Node { body, node } => Some((body, node)),
        Source::Function(local) => declared.get(local).copied(),
    }
}
