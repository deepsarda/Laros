//! The facts of an item's bodies with what each call in them brings, also a call of a function in the same block
//! (Compiler → 13. The fact engine → Solving one item).

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use laros_base::ItemKey;
use laros_types::DeclDb;

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, LinkEnd, LinkKind, Node, NodeKind, Region,
};
use crate::facts::{Facts, ItemFacts, Op, runs_elsewhere};

use super::Summary;
use super::carry::{carried, only};

/// The facts of an item's bodies, in the order of its graph.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Solved {
    pub bodies: Vec<SolvedBody>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SolvedBody {
    /// Those of each node, in the order of the body's graph.
    pub nodes: Vec<Facts>,
    /// The body as its caller sees it.
    pub whole: Summary,
}

impl Solved {
    /// The item as its callers see it: its own block. What else stands in there is called from inside, or runs later.
    #[must_use]
    pub fn summary(&self) -> Summary {
        let block = self.bodies.first();
        block.map(|block| block.whole.clone()).unwrap_or_default()
    }
}

/// Adds what the calls in the bodies of `graph` bring to `seeds`, which each node has by itself. `summary_of` gives the
/// summary of the item that a node calls.
#[must_use]
pub fn solve(
    db: &dyn DeclDb,
    graph: &ItemGraph,
    seeds: ItemFacts,
    summary_of: &dyn Fn(&Node, &ItemKey) -> Arc<Summary>,
) -> Solved {
    let places = graph.bodies.iter().enumerate();
    let places = places.map(|(at, body)| (body.id.place, at));
    let bodies = seeds.bodies.into_iter().map(|nodes| SolvedBody {
        nodes,
        whole: Summary::default(),
    });
    let mut solving = Solving {
        db,
        places: places.collect(),
        summary_of,
        bodies: bodies.collect(),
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
    // A function stands behind the block around it, which mostly calls it. So the last one goes first.
    let mut waiting: BTreeSet<usize> = (0..graph.bodies.len()).collect();
    while let Some(at) = waiting.pop_last() {
        if solving.body(at, &graph.bodies[at]) {
            waiting.extend(&callers[at]);
        }
    }
    Solved {
        bodies: solving.bodies,
    }
}

struct Solving<'a> {
    db: &'a dyn DeclDb,
    places: HashMap<BodyPlace, usize>,
    summary_of: &'a dyn Fn(&Node, &ItemKey) -> Arc<Summary>,
    bodies: Vec<SolvedBody>,
}

impl Solving<'_> {
    /// Brings in what the calls of `body` run, as far as that's known, and says whether its own callers get more by it.
    fn body(&mut self, at: usize, body: &BodyGraph) -> bool {
        for (index, node) in body.nodes.iter().enumerate() {
            let region = body.regions[node.region as usize];
            if let Some(brought) = self.brought(node, region) {
                self.bodies[at].nodes[index].join(&brought);
            }
        }
        let whole = whole(body, &self.bodies[at].nodes);
        let is_new = whole != self.bodies[at].whole;
        self.bodies[at].whole = whole;
        is_new
    }

    /// What the call `node` in `region` brings from the code that it runs. `None` where that's no code of the project,
    /// or only the caller knows which.
    fn brought(&self, node: &Node, region: Region) -> Option<Facts> {
        let NodeKind::Call(callee) = &node.kind else {
            return None;
        };
        match callee {
            Callee::Item(item) => {
                let summary = (self.summary_of)(node, item);
                Some(carried(
                    &summary,
                    runs_elsewhere(self.db, item, region),
                    region,
                ))
            }
            &Callee::Inner(function) => {
                let place = *self.places.get(&BodyPlace::Function(function))?;
                Some(carried(&self.bodies[place].whole, false, region))
            }
            Callee::Api(_)
            | Callee::BuiltIn(_)
            | Callee::Imported(_)
            | Callee::Package(_)
            | Callee::OfStore(..)
            | Callee::Param(_)
            | Callee::Method { .. }
            | Callee::Held
            | Callee::Unknown => None,
        }
    }
}

/// `body` as its caller sees it, by the facts of its `nodes`.
fn whole(body: &BodyGraph, nodes: &[Facts]) -> Summary {
    let mut facts = Facts::default();
    for (node, of) in body.nodes.iter().zip(nodes) {
        // Which answer a read gives is in the answer's own key, and a label crosses a call in the types.
        facts.key.direct.join(&of.key.direct);
        facts.runs_on.join(&of.runs_on);
        facts.needs.join(&of.needs);
        facts.knows.join(&of.knows);
        facts.does.join(&of.does);
        if body.regions[node.region as usize] == Region::Callers {
            let asked = only(&of.does.ops, |op| matches!(op, Op::InContext(_)));
            facts.does.ctx_ops.join(&asked);
        }
    }
    Summary {
        own_context: body.own_context,
        facts,
    }
}
