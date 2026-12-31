//! The bodies of a declaration that show something: its own block, and each function in it that gives markup.

use std::collections::{HashMap, HashSet};

use laros_base::{ItemKey, ItemKind, Name};
use laros_hir::Body;
use laros_types::{Ty, is_std_named};

use crate::body_graph::{BodyPlace, ItemGraph, LinkEnd, Node, NodeKind, Origin, ValueNode};

use super::model::{Bound, BoundKind, Handed};

/// A node of one of the bodies.
type At = (BodyPlace, u32);

pub(super) struct Bodies<'a> {
    pub(super) body: &'a Body,
    nodes: HashMap<BodyPlace, &'a [Node]>,
    /// The place of each body's root among the parts. A body that shows nothing has none.
    roots: HashMap<BodyPlace, u32>,
    /// What the bodies take, body by body.
    bound: Vec<Bound>,
    /// The place of each parameter in `bound`.
    bound_at: HashMap<At, u32>,
    /// The node of the body around it that a captured value comes from.
    around: HashMap<At, At>,
}

impl<'a> Bodies<'a> {
    pub(super) fn of(item: &ItemKey, body: &'a Body, graph: &'a ItemGraph) -> Self {
        let mut around = HashMap::new();
        let mut give_markup = HashSet::from([BodyPlace::Root]);
        for graph in &graph.bodies {
            let place = graph.id.place;
            for link in &graph.links {
                if let LinkEnd::Inner(to) = &link.to {
                    around.insert((to.body.place, to.index), (place, link.from));
                }
            }
            for node in &graph.nodes {
                if let NodeKind::Value(ValueNode::Function(id)) = node.kind
                    && gives_markup(node)
                {
                    give_markup.insert(BodyPlace::Function(id));
                }
            }
        }
        let mut roots = HashMap::new();
        let mut bound = Vec::new();
        let mut bound_at = HashMap::new();
        let mut parts = 0;
        for graph in &graph.bodies {
            let place = graph.id.place;
            let own = graph.nodes.iter().filter(|it| is_part(it)).count();
            if own == 0 && !give_markup.contains(&place) {
                continue;
            }
            roots.insert(place, parts);
            for (index, node) in (0..).zip(&graph.nodes) {
                if let Some((kind, name)) = bound_by(item, body, place, node) {
                    bound_at.insert((place, index), number(bound.len()));
                    let root = parts;
                    bound.push(Bound { root, kind, name });
                }
            }
            parts += 1 + number(own);
        }
        let nodes = graph.bodies.iter().map(|it| (it.id.place, &*it.nodes));
        Self {
            body,
            nodes: nodes.collect(),
            roots,
            bound,
            bound_at,
            around,
        }
    }

    /// The part that the body at `place` starts with, if it shows something.
    pub(super) fn root_of(&self, place: BodyPlace) -> Option<u32> {
        self.roots.get(&place).copied()
    }

    /// What the function at `place` is called. A lambda has no name.
    pub(super) fn name_of(&self, place: BodyPlace) -> Option<Name> {
        if let BodyPlace::Function(function) = place {
            self.body.inner[function].name.clone()
        } else {
            None
        }
    }

    /// Every value that the bodies take from where they're shown.
    pub(super) fn bound(&self) -> &[Bound] {
        &self.bound
    }

    /// The place of the parameter `at` among those.
    pub(super) fn bound_at(&self, at: At) -> Option<u32> {
        self.bound_at.get(&at).copied()
    }

    /// What the node `at` holds, if that's markup or a function that gives some, and known before the program runs.
    pub(super) fn held_at(&self, mut at: At) -> Option<Handed> {
        while let Some(&outer) = self.around.get(&at) {
            at = outer;
        }
        let node = &self.nodes[&at.0][at.1 as usize];
        // A value out of a list or a record comes from a parameter too, so the type decides.
        if !gives_markup(node) {
            return None;
        }
        if let NodeKind::Value(ValueNode::Function(id)) = node.kind {
            return self.root_of(BodyPlace::Function(id)).map(Handed::Body);
        }
        self.bound_at(at).map(Handed::Bound)
    }
}

fn number(at: usize) -> u32 {
    u32::try_from(at).expect("fewer than 2^32 parts, and fewer parameters")
}

/// What the parameter `node` of the body at `place` gets from where that's shown. The path parameters of a page or a layout
/// come from the URL instead.
fn bound_by(
    item: &ItemKey,
    body: &Body,
    place: BodyPlace,
    node: &Node,
) -> Option<(BoundKind, Name)> {
    if node.kind != NodeKind::Value(ValueNode::Param) {
        return None;
    }
    let name = if let Origin::Local(local) = node.origin {
        body.locals[local].name.clone()
    } else {
        Name::missing()
    };
    let kind = if place != BodyPlace::Root {
        BoundKind::MarkupParam
    } else if name.as_str() == "children" {
        BoundKind::Children
    } else if matches!(item.kind, ItemKind::Page | ItemKind::Layout) {
        return None;
    } else {
        BoundKind::Prop
    };
    Some((kind, name))
}

pub(super) fn is_part(node: &Node) -> bool {
    matches!(node.kind, NodeKind::Part(_))
}

/// Whether `node` holds markup, or a function that gives some.
fn gives_markup(node: &Node) -> bool {
    node.ty.as_ref().is_some_and(|ty| {
        let given = if let Ty::Fn(function) = ty.behind_null() {
            &function.ret
        } else {
            ty
        };
        is_std_named(given.behind_null(), "Markup")
    })
}
