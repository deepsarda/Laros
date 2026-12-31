//! Where each part of a body stands, and what each node is made from, as the links say it.

use std::collections::BTreeMap;

use laros_base::Name;

use crate::body_graph::{BodyGraph, Branch, Link, LinkEnd, LinkKind};

/// A place in the markup of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Place<'a> {
    /// A part, with all that's in it.
    Part(u32),
    /// All that stands together in a part.
    In(Around<'a>),
}

/// The part around another one, with the prop of it that the other one belongs to, if it's a component, and the branch.
/// `None` for one that stands straight in the body.
pub(super) type Around<'a> = Option<(u32, Option<&'a Name>, Option<Branch>)>;

#[derive(Default)]
pub(super) struct Stands<'a> {
    inside: BTreeMap<u32, (u32, Option<&'a Name>)>,
    /// The branch of the first in which the second is.
    branch: BTreeMap<(u32, u32), Branch>,
    uses: BTreeMap<u32, Vec<&'a Link>>,
}

impl<'a> Stands<'a> {
    pub(super) fn of(graph: &'a BodyGraph) -> Self {
        let mut stands = Self::default();
        for link in &graph.links {
            let LinkEnd::Node(to) = link.to else {
                continue;
            };
            if let LinkKind::Control(branch) = link.kind {
                stands.branch.insert((link.from, to), branch);
            } else if link.kind == LinkKind::Inside {
                stands.inside.insert(to, (link.from, link.fields.first()));
            } else if link.kind == LinkKind::Uses {
                stands.uses.entry(to).or_default().push(link);
            }
        }
        stands
    }

    /// The links with what the node `at` is made from.
    pub(super) fn made_from(&self, at: u32) -> &[&'a Link] {
        self.uses.get(&at).map_or(&[], Vec::as_slice)
    }

    pub(super) fn around(&self, part: u32) -> Around<'a> {
        let &(outer, prop) = self.inside.get(&part)?;
        let branch = self.branch.get(&(outer, part)).copied();
        Some((outer, prop, branch))
    }

    /// Each place that `part` is in, from the body to the part itself.
    pub(super) fn way_to(&self, part: u32) -> Vec<Place<'a>> {
        let mut way = vec![Place::Part(part)];
        let mut around = self.around(part);
        while let Some((outer, ..)) = around {
            way.extend([Place::In(around), Place::Part(outer)]);
            around = self.around(outer);
        }
        way.push(Place::In(None));
        way.reverse();
        way
    }
}
