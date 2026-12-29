//! Every misfit of one body's own markup (Language specification → Markup → Tags, rule 9).

use laros_base::ArenaMap;

use crate::ancestry::{Ancestry, tops_by_ancestry};
use crate::compare::{Difference, MisfitKind, first_difference};
use crate::print::{Printed, print};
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

/// The misfits inside each template of `shape`, template by template, in written order.
///
/// After a misfit the parser is in another state than the markup means, so what it does next says
/// nothing. So what doesn't fit is set aside, with everything in it, and the rest is parsed again.
#[must_use]
pub fn misfits(shape: &MarkupShape) -> Vec<Misfit> {
    let mut found = Vec::new();
    for roots in &shape.templates {
        for (ancestry, tops) in tops_by_ancestry(shape, roots) {
            misfits_of(shape, ancestry, &tops, &mut found);
        }
    }
    found
}

fn misfits_of(shape: &MarkupShape, ancestry: Ancestry, tops: &[ShapeId], found: &mut Vec<Misfit>) {
    let mut set_aside = ArenaMap::new();
    while found.len() < MAX_MISFITS {
        let printed = print(shape, tops, ancestry, &set_aside);
        let Some(misfit) =
            first_difference(&printed).and_then(|difference| misfit(&printed, difference))
        else {
            return;
        };
        for &node in &misfit.nodes {
            set_aside.insert(node, ());
        }
        found.push(misfit);
    }
}

/// The difference by the nodes of the shape. An element of the ancestry is written nowhere, so
/// what's blamed on one is blamed on the outermost written element around it: a `<div>` in a row
/// component's `<tr>` is moved out of the `<table>`, and it's the `<tr>` that can't hold it.
fn misfit(printed: &Printed<'_>, difference: Difference) -> Option<Misfit> {
    let node_of = |item: usize| printed.items[item].nodes.first().copied();
    let nodes: Vec<ShapeId> = difference
        .items
        .iter()
        .flat_map(|&item| &printed.items[item].nodes)
        .copied()
        .collect();
    let first = *difference.items.first()?;
    let blamed = difference
        .blamed
        .and_then(node_of)
        .or_else(|| printed.around(first).filter_map(node_of).last())
        .or_else(|| node_of(first))?;
    Some(Misfit {
        kind: difference.kind,
        nodes,
        blamed,
    })
}
