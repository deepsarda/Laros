//! The bodies inside a body: functions and lambdas, whose code runs when something calls them, and what they read of the
//! code around them.

use laros_base::Name;
use laros_hir::{Expr, ExprId, InnerBodyId, InnerBodyOrigin, LocalId, Resolution, Stmt, ValueKind};
use laros_types::Ty;

use super::super::model::{
    BodyGraph, BodyId, BodyPlace, ItemGraph, Link, LinkEnd, LinkKind, NodeKind, Origin, Region,
    ValueNode,
};
use super::reads::Read;
use super::{ArenaMap, Around, Cause, TypedBody, Walk};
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
}

/// A link before it's known where a function that it comes from is declared, since code may name one in front of it.
#[derive(Debug)]
pub(super) struct Draft {
    pub(super) kind: LinkKind,
    pub(super) from: Source,
    pub(super) to: LinkEnd,
    pub(super) fields: Vec<Name>,
    pub(super) is_awaited: bool,
    pub(super) is_condition: bool,
    pub(super) cause: Cause,
}

/// The node that a value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Node {
        body: usize,
        node: u32,
    },
    /// That of a function that's declared in the block.
    Function(LocalId),
}

/// A name that code reads, which may be one of a body around the code.
#[derive(Debug)]
pub(super) struct Capture {
    from: Source,
    reader: usize,
    fields: Vec<Name>,
    cause: Cause,
}

impl Capture {
    /// The code in `cause` reads only this field of it.
    pub(super) fn goes_on(&mut self, field: Name, cause: Cause) {
        self.fields.push(field);
        self.cause = cause;
    }
}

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
        let around = place != BodyPlace::Root;
        self.here = self.bodies.len();
        self.bodies.push(Making {
            graph: BodyGraph {
                id: self.id(place),
                nodes: Vec::new(),
                links: Vec::new(),
                regions: Vec::new(),
                own_context,
                result: None,
            },
            links: Vec::new(),
            around: around.then_some(outer),
            value,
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
        let node = self.function(id, cause, None);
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
        let gives = match (inner.origin, &ty) {
            (InnerBodyOrigin::NestedFunction { is_void }, _) => !is_void,
            (InnerBodyOrigin::Lambda, Some(Ty::Fn(function))) => function.ret != Ty::Void,
            (InnerBodyOrigin::Lambda, _) => true,
        };
        let node = self.node(NodeKind::Value(ValueNode::Function(id)), cause, ty);
        let region = if self.handlers.contains(&id) {
            Region::Fixed(Context::Handler)
        } else {
            Region::Callers
        };
        let place = BodyPlace::Function(id);
        self.body_at(place, Some(region), None, Some(node), |this| {
            for &(param, _) in &inner.params {
                let mut defaults = inner.param_defaults.iter();
                let default = defaults.find(|(of, _)| *of == param);
                this.declare(ValueNode::Param, param, default.map(|&(_, value)| value));
            }
            this.body(inner.block, gives);
        });
        node
    }

    /// Reads the name `local`, which stands for `read`.
    pub(super) fn read_name(&mut self, read: &Read, cause: Cause) -> Read {
        let is_from_here = matches!(read.from, Source::Node { body, .. } if body == self.here);
        let capture = (!is_from_here).then(|| {
            self.captures.push(Capture {
                from: read.from,
                reader: self.here,
                fields: read.fields.clone(),
                cause,
            });
            self.captures.len() - 1
        });
        Read {
            cause,
            capture,
            ..read.clone()
        }
    }

    pub(super) fn finish(mut self) -> ItemGraph {
        for capture in std::mem::take(&mut self.captures) {
            self.capture(&capture);
        }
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
                links.sort_by_key(|link| (link.cause.place, link.kind));
                let links = links.into_iter().filter_map(|link| {
                    let (body, from) = placed(&declared, link.from)?;
                    (body == at).then_some(Link {
                        kind: link.kind,
                        from,
                        to: link.to,
                        fields: link.fields.into_boxed_slice(),
                        is_awaited: link.is_awaited,
                        is_condition: link.is_condition,
                        cause: link.cause.origin,
                    })
                });
                graph.links = links.collect();
                graph
            },
        );
        ItemGraph {
            bodies: bodies.collect(),
        }
    }

    /// Links a value with each body between it and the code that reads it, and with the function that holds them all.
    fn capture(&mut self, capture: &Capture) {
        let Some((home, node)) = placed(&self.declared, capture.from) else {
            return;
        };
        let mut readers = Vec::new();
        let mut at = capture.reader;
        while at != home {
            let body = &self.bodies[at];
            let Some(around) = body.around else {
                return;
            };
            // A function that calls itself reads nothing around it by that.
            let value = body.value.filter(|_| around == home);
            if value != Some(node) {
                readers.push(LinkEnd::Body(body.graph.id.clone()));
                readers.extend(value.map(LinkEnd::Node));
            }
            at = around;
        }
        let links = readers.into_iter().rev().map(|to| Draft {
            kind: LinkKind::Uses,
            from: Source::Node { body: home, node },
            to,
            fields: capture.fields.clone(),
            is_awaited: false,
            is_condition: false,
            cause: capture.cause,
        });
        self.bodies[home].links.extend(links);
    }
}

/// The body and the node of a value. A function has none where an error took its declaration out.
fn placed(declared: &ArenaMap<LocalId, (usize, u32)>, from: Source) -> Option<(usize, u32)> {
    match from {
        Source::Node { body, node } => Some((body, node)),
        Source::Function(local) => declared.get(local).copied(),
    }
}
