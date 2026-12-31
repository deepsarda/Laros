//! The facts of an item's bodies with what each call in them brings, also a call of a function in the same block
//! (Compiler → 13. The fact engine → Solving one item).

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use laros_base::{ItemKey, Name};
use laros_types::DeclDb;

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, LinkEnd, LinkKind, Node, NodeKind, OnFailure, Region,
};
use crate::facts::{ElemSet, Facts, Input, ItemFacts, Op, Site, Written, runs_elsewhere, travel};

use super::Summary;
use super::carry::{carried, hands_on_needs, only};

/// The facts of an item's bodies, in the order of its graph.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Solved {
    pub bodies: Vec<SolvedBody>,
    /// Where the body of each function of a store stands in here.
    pub functions: Vec<(Name, usize)>,
    /// Where the `after response` blocks stand in here.
    pub after_response: Vec<usize>,
    /// What's written in front of the item.
    pub written: Written,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SolvedBody {
    /// Those of each node, in the order of the body's graph.
    pub nodes: Vec<Facts>,
    /// The body as its caller sees it.
    pub whole: Summary,
}

impl Solved {
    /// The item as its callers see it: its own block, the functions of a store, and what its `after response` blocks do,
    /// though not as a part of the caller's request. What else stands in there is called from inside, or runs later.
    #[must_use]
    pub fn summary(&self) -> Summary {
        let functions = self.functions.iter();
        let functions =
            functions.map(|(name, place)| (name.clone(), self.seen_from_outside(*place)));
        let mut summary = Summary {
            functions: functions.collect(),
            ..self.seen_from_outside(0)
        };
        for &block in &self.after_response {
            // What a context has to allow, that of the block has allowed already.
            let does = &self.bodies[block].whole.facts.does;
            let does = only(&does.ops, |op| !matches!(op, Op::InContext(_)));
            summary.facts.does.ops.join(&does);
        }
        self.written.put_on(&mut summary.facts);
        summary
    }

    /// The body at `place` without the item's own variables, which are no input of anybody else.
    fn seen_from_outside(&self, place: usize) -> Summary {
        let body = self.bodies.get(place);
        let mut summary = body.map(|body| body.whole.clone()).unwrap_or_default();
        let key = &mut summary.facts.key.direct;
        *key = only(key, |input: &Input| !input.is_its_own());
        summary
    }
}

/// Adds to `seeds`, which each node of `graph` has by itself, what a call of another declaration brings to it. Nothing
/// has got from one node to another yet. `summary_of` gives the summary of the item that a node calls.
#[must_use]
pub fn own(
    db: &dyn DeclDb,
    graph: &ItemGraph,
    mut seeds: ItemFacts,
    summary_of: &dyn Fn(&Node, &ItemKey) -> Arc<Summary>,
) -> ItemFacts {
    let site = seeds.site;
    for (body, nodes) in graph.bodies.iter().zip(&mut seeds.bodies) {
        for (node, facts) in body.nodes.iter().zip(nodes) {
            let NodeKind::Call(callee) = &node.kind else {
                continue;
            };
            let region = body.regions[node.region as usize];
            if let Callee::Item(item) = callee {
                let elsewhere = runs_elsewhere(db, item, graph.context_of(body, node));
                let of_the_item = summary_of(node, item).filled();
                facts.join(&carried(&of_the_item, elsewhere, (site, region)));
            } else if let Callee::OfStore(store, name) = callee {
                let of_store = summary_of(node, store);
                let mut functions = of_store.functions.iter();
                if let Some((_, function)) = functions.find(|(it, _)| it == name) {
                    facts.join(&carried(&function.filled(), false, (site, region)));
                }
            }
        }
    }
    seeds
}

/// Adds to `seeds` what [`own`] does, and then what the calls inside the item bring and what each value is made from.
#[must_use]
pub fn solve(
    db: &dyn DeclDb,
    graph: &ItemGraph,
    seeds: ItemFacts,
    summary_of: &dyn Fn(&Node, &ItemKey) -> Arc<Summary>,
) -> Solved {
    let seeds = own(db, graph, seeds, summary_of);
    let places = graph.bodies.iter().enumerate();
    let places = places.map(|(at, body)| (body.id.place, at));
    let mut solving = Solving {
        places: places.collect(),
        wholes: vec![Summary::default(); seeds.bodies.len()],
        nodes: seeds.bodies,
        site: seeds.site,
    };
    let mut callers = vec![Vec::new(); graph.bodies.len()];
    for (at, body) in graph.bodies.iter().enumerate() {
        for link in body.links.iter().filter(|it| it.kind == LinkKind::Calls) {
            if let LinkEnd::Body(called) = &link.to
                && called.place != BodyPlace::Root
                && let Some(&called) = solving.places.get(&called.place)
            {
                callers[called].push(at);
            }
        }
    }
    loop {
        // A function stands behind the block around it, which mostly calls it. So the last one goes first.
        let mut waiting: BTreeSet<usize> = (0..graph.bodies.len()).collect();
        while let Some(at) = waiting.pop_last() {
            if solving.body(at, &graph.bodies[at]) {
                waiting.extend(&callers[at]);
            }
        }
        // A function also reads values from around it. Those get to it only here, and then to whoever calls it.
        if !travel(graph, &mut solving.nodes) {
            break;
        }
    }
    let bodies = solving.nodes.into_iter().zip(solving.wholes);
    let bodies = bodies.map(|(nodes, whole)| SolvedBody { nodes, whole });
    let functions = graph.functions.iter();
    let functions = functions.filter_map(|(name, _)| Some((name.clone(), graph.function(name)?)));
    let places = (0..).zip(&graph.bodies);
    let blocks = places.filter(|(_, body)| matches!(body.id.place, BodyPlace::AfterResponse(_)));
    Solved {
        bodies: bodies.collect(),
        functions: functions.collect(),
        after_response: blocks.map(|(at, _)| at).collect(),
        written: seeds.written,
    }
}

struct Solving {
    places: HashMap<BodyPlace, usize>,
    nodes: Vec<Vec<Facts>>,
    wholes: Vec<Summary>,
    /// Where the item's code runs.
    site: Site,
}

impl Solving {
    /// Brings in what the functions of the item do that `body` calls, or gives to a function of the library which runs
    /// them right away. Says whether its own callers get more by it.
    fn body(&mut self, at: usize, body: &BodyGraph) -> bool {
        for link in body.links.iter().filter(|it| it.kind == LinkKind::Calls) {
            if let LinkEnd::Body(called) = &link.to
                && called.place != BodyPlace::Root
                && let Some(&place) = self.places.get(&called.place)
            {
                let node = &body.nodes[link.from as usize];
                let region = body.regions[node.region as usize];
                let brought = carried(&self.wholes[place], false, (self.site, region));
                self.nodes[at][link.from as usize].join(&brought);
            }
        }
        let whole = whole(body, &self.nodes[at]);
        let is_new = whole != self.wholes[at];
        self.wholes[at] = whole;
        is_new
    }
}

/// `body` as its caller sees it, by the facts of its `nodes`.
fn whole(body: &BodyGraph, nodes: &[Facts]) -> Summary {
    let mut facts = Facts::default();
    for (node, of) in body.nodes.iter().zip(nodes) {
        // Which answer a read gives is in the answer's own key, and a label crosses a call in the types.
        facts.key.direct.join(&of.key.direct);
        facts.runs_on.join(&of.runs_on);
        if hands_on_needs(body.regions[node.region as usize]) {
            facts.needs.join(&of.needs);
        }
        facts.knows.join(&of.knows);
        let mut does = of.does.clone();
        if body.regions[node.region as usize] != Region::Callers {
            // The context there is the one that has to allow them.
            does.ctx_ops = ElemSet::default();
        }
        does.fails = match node.on_failure {
            Some(OnFailure::Passed) => does.fails,
            Some(OnFailure::Handled) => ElemSet::default(),
            // That's an error there. Whoever calls the function hears nothing of it, also not that it can't fail.
            None => does.fails.through_unknown(),
        };
        facts.does.join(&does);
    }
    Summary {
        own_context: body.own_context,
        facts,
        functions: Vec::new(),
    }
}
