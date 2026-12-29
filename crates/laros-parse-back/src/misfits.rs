//! Every misfit of a piece of markup, and those that a body's own templates have (Language
//! specification → Markup → Tags, rule 9).

use laros_base::ArenaMap;

use crate::ancestry::{Ancestry, tops_by_ancestry};
use crate::compare::{MisfitKind, first_difference};
use crate::print::print;
use crate::shape::{MarkupShape, ShapeId};

/// How many misfits of a body are looked for. Each one costs another parse, so a long file in
/// which everything is wrong would take minutes. The rest come up once these are mended.
pub const MAX_MISFITS: usize = 100;

/// One place where a browser's parser builds another tree than the one that's written.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Misfit {
    pub kind: MisfitKind,
    /// What doesn't fit, in written order: the first is where the error goes. There's more than one
    /// for a run of text, and for [`MisfitKind::Added`], where it's everything that stands in the
    /// made-up element.
    pub nodes: Vec<ShapeId>,
    /// The element that made the parser do it. It's the node itself if nothing around it did.
    pub blamed: ShapeId,
}

/// The misfits inside each template of `shape`, template by template, and in written order within
/// each.
#[must_use]
pub fn misfits(shape: &MarkupShape) -> Vec<Misfit> {
    let mut misfits = Vec::new();
    for roots in &shape.templates {
        for (ancestry, tops) in tops_by_ancestry(shape, roots) {
            let markup = Markup {
                shape,
                tops: &tops,
                ancestry: &ancestry,
            };
            let mut left_out = ArenaMap::new();
            while misfits.len() < MAX_MISFITS
                && let Some(found) = markup.first_misfit(&left_out)
            {
                for &node in &found.nodes {
                    left_out.insert(node, ());
                }
                misfits.push(Misfit {
                    kind: found.kind,
                    blamed: match found.blamed {
                        Blamed::Node(node) => node,
                        Blamed::Around(_) | Blamed::Nothing => found.nodes[0],
                    },
                    nodes: found.nodes,
                });
            }
        }
    }
    misfits
}

/// Nodes to parse, and what stands around them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Markup<'a> {
    pub(crate) shape: &'a MarkupShape,
    pub(crate) tops: &'a [ShapeId],
    pub(crate) ancestry: &'a Ancestry,
}

/// A misfit in a [`Markup`].
#[derive(Debug)]
pub(crate) struct Found {
    pub(crate) kind: MisfitKind,
    pub(crate) nodes: Vec<ShapeId>,
    pub(crate) blamed: Blamed,
    /// Whether it's directly in the innermost element of the ancestry.
    pub(crate) at_top: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Blamed {
    /// An element of the ancestry, by its place among the written ones.
    Around(usize),
    Node(ShapeId),
    Nothing,
}

impl Markup<'_> {
    /// The first misfit without the nodes that are `left_out`.
    ///
    /// After a misfit the parser is in another state than the markup means, so what it does next
    /// says nothing. To find the next one, what doesn't fit is left out, with everything in it,
    /// and the rest is parsed again.
    pub(crate) fn first_misfit(&self, left_out: &ArenaMap<ShapeId, ()>) -> Option<Found> {
        let printed = print(self, left_out);
        let difference = first_difference(&printed)?;
        let first = *difference.items.first()?;
        let (natural, ancestry) = (self.ancestry.natural.len(), self.ancestry.len());
        if first < ancestry {
            // The elements around it don't fit themselves, which is a mistake of its own.
            return None;
        }
        // An element of a natural ancestry is written nowhere, so what's blamed on one is blamed
        // on the outermost written element around it: a `<div>` in a row component's `<tr>` is
        // moved out of the `<table>`, and it's the `<tr>` that can't hold it.
        let blamed = match difference.blamed {
            Some(item) if item < natural => {
                let written = printed.around(first).filter(|&item| item >= natural);
                written.last()
            }
            blamed => blamed,
        };
        let nodes = difference.items.iter();
        Some(Found {
            kind: difference.kind,
            nodes: nodes
                .flat_map(|&item| &printed.items[item].nodes)
                .copied()
                .collect(),
            blamed: match blamed {
                Some(item) if item < ancestry => Blamed::Around(item - natural),
                Some(item) => Blamed::Node(printed.items[item].nodes[0]),
                None => Blamed::Nothing,
            },
            at_top: printed.items[first].parent == ancestry.checked_sub(1),
        })
    }
}
