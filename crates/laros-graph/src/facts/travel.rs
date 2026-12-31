//! How the facts of a node reach the nodes that depend on it (Compiler → 13. The fact engine → Solving one item, step 3).

use std::collections::{BTreeSet, HashMap};

use laros_types::Ty;

use crate::body_graph::{BodyPlace, ItemGraph, Link, LinkEnd, LinkKind, Node};

use super::{ElemSet, Facts, Key};

/// What nodes hold, and hand on along the links.
pub trait Travels: Sized {
    /// What the node at the other end of `link` gets of it. `None` where that's nothing.
    fn along(&self, link: &Link) -> Option<Self>;

    /// The same as it leaves a node whose type isn't known.
    #[must_use]
    fn through_unknown(self) -> Self;

    /// Adds what `given` holds, and says whether that changed anything.
    fn get(&mut self, given: &Self) -> bool;
}

/// What the node at the other end of `link` gets of the `value` that the node `from` holds.
pub(crate) fn handed_on<T: Travels>(value: &T, from: &Node, link: &Link) -> Option<T> {
    let given = value.along(link)?;
    Some(if from.ty == Some(Ty::Unknown) {
        given.through_unknown()
    } else {
        given
    })
}

/// Hands on what each node of `graph` holds, from one node to the next and into the bodies inside, until no node gets
/// anything new. `values` has a value for each node, body by body. Says whether that changed anything.
///
/// A call of a function in the same block brings what the function reads around itself, and that gets there by this. So
/// whoever brings in the calls has to go on until neither of the two changes anything.
///
/// It ends, since no value ever loses an element, and none of them is made on the way.
pub fn travel<T: Travels>(graph: &ItemGraph, values: &mut [Vec<T>]) -> bool {
    let places = graph.bodies.iter().enumerate();
    let places: HashMap<BodyPlace, usize> = places.map(|(at, it)| (it.id.place, at)).collect();
    let mut links: Vec<Vec<Vec<&Link>>> = Vec::new();
    for body in &graph.bodies {
        let mut leaving = vec![Vec::new(); body.nodes.len()];
        for link in &body.links {
            leaving[link.from as usize].push(link);
        }
        links.push(leaving);
    }
    let mut changed = false;
    // Mostly a value is written in front of what uses it. So in this order few nodes have a second turn.
    let nodes = links.iter().enumerate();
    let nodes = nodes.flat_map(|(body, nodes)| (0..nodes.len()).map(move |node| (body, node)));
    let mut waiting: BTreeSet<(usize, usize)> = nodes.collect();
    while let Some((body, node)) = waiting.pop_first() {
        let from = &graph.bodies[body].nodes[node];
        for link in &links[body][node] {
            let to = match &link.to {
                LinkEnd::Node(to) => (body, *to as usize),
                LinkEnd::Inner(to) => (places[&to.body.place], to.index as usize),
                LinkEnd::Outer(_) | LinkEnd::Body(_) => continue,
            };
            let Some(given) = handed_on(&values[body][node], from, link) else {
                continue;
            };
            if values[to.0][to.1].get(&given) {
                changed = true;
                waiting.insert(to);
            }
        }
    }
    changed
}

impl<E: Ord + Clone> Travels for Key<E> {
    /// A value is as fine as what it's made from. What a read is asked with says which answer it is, and nothing else.
    fn along(&self, link: &Link) -> Option<Self> {
        match link.kind {
            _ if self.direct.is_empty() && self.via_arg.is_empty() => None,
            LinkKind::Uses => Some(self.clone()),
            LinkKind::Argument => {
                let mut via_arg = self.via_arg.clone();
                via_arg.join(&self.direct);
                let direct = ElemSet::default();
                Some(Self { direct, via_arg })
            }
            LinkKind::Inside
            | LinkKind::Control(_)
            | LinkKind::Calls
            | LinkKind::Raises
            | LinkKind::Writes => None,
        }
    }

    fn through_unknown(self) -> Self {
        Self {
            direct: self.direct.through_unknown(),
            via_arg: self.via_arg.through_unknown(),
        }
    }

    fn get(&mut self, given: &Self) -> bool {
        self.join(given)
    }
}

/// Only the key moves along the links. A call brings the rest of what it runs.
impl Travels for Facts {
    fn along(&self, link: &Link) -> Option<Self> {
        let key = self.key.along(link)?;
        Some(Self {
            key,
            ..Self::default()
        })
    }

    fn through_unknown(self) -> Self {
        Self {
            key: self.key.through_unknown(),
            ..self
        }
    }

    fn get(&mut self, given: &Self) -> bool {
        self.join(given)
    }
}
