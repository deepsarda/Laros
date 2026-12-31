//! What a part gives the body that it shows: the props of a component, or the arguments of a function that gives markup
//! (Compiler → 14. Keys and the route graph → What a skeleton holds).

use std::collections::BTreeMap;

use crate::body_graph::{BodyGraph, BodyPlace, Callee, Link, Taker};
use crate::facts::{Key, Term, handed_on};

use super::bodies::Bodies;
use super::cut::cut_from;
use super::keys::Hole;

/// What a component gets as one of its props, or a function as one of its parameters. The default is one that's left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UseArg {
    /// Which value it is, like `Viewer.userId`, as far as the code says it.
    pub term: Term,
    /// What a [`Hole::Bound`] in there stands for.
    pub key: Key<Hole>,
    /// What a [`Hole::Cut`] in there stands for. Nothing that the browser makes is in it.
    pub cut: Key<Hole>,
}

/// What the links `made_from`, which lead to one node of the body `graph`, bring to each taker in there, and to the node
/// itself. `keys` are those of the body's nodes.
pub(super) fn brought_by(
    made_from: &[&Link],
    graph: &BodyGraph,
    keys: &[Key<Hole>],
) -> BTreeMap<Option<Taker>, Key<Hole>> {
    let mut all: BTreeMap<_, Key<Hole>> = BTreeMap::new();
    for link in made_from {
        let from = link.from as usize;
        if let Some(brought) = handed_on(&keys[from], &graph.nodes[from], link) {
            all.entry(link.taker).or_default().join(&brought);
        }
    }
    all
}

/// What the node `call` of the body `graph` gives each parameter, in the order of the declaration. `made_from` are the
/// links that lead to it, and `keys` those of all nodes.
pub(super) fn args_of(
    call: u32,
    made_from: &[&Link],
    graph: &BodyGraph,
    bodies: &Bodies<'_>,
    keys: &[Vec<Key<Hole>>],
) -> Vec<UseArg> {
    let place = graph.id.place;
    let mut brought = brought_by(made_from, graph, &keys[bodies.place_of(place)]);
    let given = (0..).zip(&graph.nodes[call as usize].given);
    let args = given.map(|(param, given)| {
        let taker = Some(Taker::Param(param));
        // A function that's for a handler doesn't show what it reads, so no link leads from there.
        let mut run = Vec::new();
        let mut reads = Vec::new();
        for function in &given.functions {
            if let Callee::Inner(function) = function {
                run.push(BodyPlace::Function(*function));
            } else if let Callee::Param(taken) = function {
                reads.push((taken.body.place, taken.index));
            }
        }
        let taken = made_from.iter().filter(|it| it.taker == taker);
        reads.extend(taken.map(|link| (place, link.from)));
        UseArg {
            term: given.term.clone(),
            key: brought.remove(&taker).unwrap_or_default(),
            cut: cut_from(run, reads, bodies, keys),
        }
    });
    args.collect()
}
