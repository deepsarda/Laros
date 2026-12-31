//! The bodies of a declaration that show something: its own block, and each function in it that gives markup.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use laros_base::{ItemKey, ItemKind, Name};
use laros_hir::Body;
use laros_types::{Ty, is_std_named};

use crate::body_graph::{BodyPlace, ItemGraph, LinkEnd, Node, NodeKind, ValueNode};

use super::awaits::awaited_in;
use super::model::{Bound, BoundKind, Handed};
use super::names;

/// A node of one of the bodies.
pub(super) type At = (BodyPlace, u32);

pub(super) struct Bodies<'a> {
    pub(super) body: &'a Body,
    graph: &'a ItemGraph,
    /// Where each body stands in `graph`.
    places: HashMap<BodyPlace, usize>,
    /// The place of each body's root among the parts. A body that shows nothing has none.
    roots: HashMap<BodyPlace, u32>,
    /// What the bodies take, body by body.
    bound: Vec<Bound>,
    /// The place of each parameter in `bound`.
    bound_at: HashMap<At, u32>,
    /// The nodes of the values that the declaration's own block awaits.
    awaited: Vec<u32>,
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
        let mut awaited = Vec::new();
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
            if place == BodyPlace::Root {
                awaited = awaited_in(graph);
                parts += number(awaited.len());
            }
            parts += 1 + number(own);
        }
        let places = graph.bodies.iter().enumerate();
        let places = places.map(|(at, it)| (it.id.place, at)).collect();
        Self {
            body,
            graph,
            places,
            roots,
            bound,
            bound_at,
            awaited,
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

    /// The node of each value that the declaration awaits, in written order. Each has a part that waits for it.
    pub(super) fn awaited(&self) -> &[u32] {
        &self.awaited
    }

    /// Where the body at `place` stands in the graph.
    pub(super) fn place_of(&self, place: BodyPlace) -> usize {
        self.places[&place]
    }

    /// The nodes of the body at `place`, if there's one: an event that runs a lambda has none of its own.
    pub(super) fn nodes_of(&self, place: BodyPlace) -> Range<u32> {
        let body = self.places.get(&place).map(|&at| &self.graph.bodies[at]);
        0..body.map_or(0, |body| number(body.nodes.len()))
    }

    pub(super) fn node_at(&self, at: At) -> &'a Node {
        &self.graph.bodies[self.places[&at.0]].nodes[at.1 as usize]
    }

    /// The node whose value the node `at` holds: of a body around it for a captured one, and itself for any other.
    pub(super) fn origin_of(&self, mut at: At) -> At {
        while let Some(&outer) = self.around.get(&at) {
            at = outer;
        }
        at
    }

    /// What the node `at` holds, if that's markup or a function that gives some, and known before the program runs.
    pub(super) fn held_at(&self, at: At) -> Option<Handed> {
        let at = self.origin_of(at);
        let node = self.node_at(at);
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

pub(super) fn number(at: usize) -> u32 {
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
    let name = names::declared(body, node.origin).unwrap_or_else(Name::missing);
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
