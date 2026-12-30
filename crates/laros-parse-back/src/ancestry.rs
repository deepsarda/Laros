//! The elements around a template when it's parsed.
//!
//! Where nothing is around it, its top nodes stand in their natural ancestry: the elements that
//! they need around them to be taken as written, and no more. Without them, the parser would drop
//! a row component's `<tr>`, and with it everything that the check should read in it.

use laros_base::{ItemKey, Name, maybe_grow};

use crate::names::NameClass;
use crate::shape::{MarkupShape, ShapeId, ShapeKind};

/// Element names, outermost first.
pub(crate) type Natural = &'static [&'static str];

/// An element that's written around a piece of markup.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Around {
    pub name: Name,
    /// The body that it's written in, if that's another one than the one that's checked.
    pub written_in: Option<ItemKey>,
}

/// The elements around a template, outermost first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub(crate) struct Ancestry {
    /// What the outermost of the written ones needs around it. Nobody wrote it.
    pub(crate) natural: Natural,
    pub(crate) written: Vec<Around>,
}

impl Ancestry {
    pub(crate) fn of(name: Name) -> Self {
        let around = Around {
            name,
            written_in: None,
        };
        Self {
            natural: natural_of(around.name.as_str()),
            written: vec![around],
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.natural.len() + self.written.len()
    }

    pub(crate) fn names(&self) -> impl DoubleEndedIterator<Item = &str> {
        let written = self.written.iter().map(|around| around.name.as_str());
        self.natural.iter().copied().chain(written)
    }

    /// The elements of `inner` inside these ones. `item` is the body that wrote them, if it's
    /// another one.
    pub(crate) fn with(&self, inner: &Self, item: Option<&ItemKey>) -> Self {
        let mut all = self.clone();
        if all.written.is_empty() {
            all.natural = inner.natural;
        }
        all.written
            .extend(inner.written.iter().map(|around| Around {
                name: around.name.clone(),
                written_in: around.written_in.as_ref().or(item).cloned(),
            }));
        all
    }

    /// The same without each element that has one of its own name inside it. The parser looks for
    /// an open element from the inside out, so it always finds the inner one first.
    pub(crate) fn reduced(self) -> Self {
        let mut written: Vec<Around> = Vec::new();
        for around in self.written.iter().rev() {
            if written.iter().all(|inner| inner.name != around.name) {
                written.push(around.clone());
            }
        }
        written.reverse();
        let is_same = written.first() == self.written.first();
        let natural = match written.first() {
            Some(outermost) if !is_same => natural_of(outermost.name.as_str()),
            _ => self.natural,
        };
        Self { natural, written }
    }
}

/// The top nodes of a template, by the natural ancestry they need, in the order these come up. A
/// template with a `<tr>` in one branch and a `<div>` in the other needs two, and is parsed once
/// in each.
pub(crate) fn tops_by_ancestry(
    shape: &MarkupShape,
    roots: &[ShapeId],
) -> Vec<(Ancestry, Vec<ShapeId>)> {
    let mut groups: Vec<(Ancestry, Vec<ShapeId>)> = Vec::new();
    for top in tops(shape, roots) {
        let natural = natural_ancestry(shape, top);
        match groups
            .iter_mut()
            .find(|(known, _)| known.natural == natural)
        {
            Some((_, group)) => group.push(top),
            None => {
                let written = Vec::new();
                groups.push((Ancestry { natural, written }, vec![top]));
            }
        }
    }
    groups
}

/// A branch at the top is no node of the page: what it holds is.
fn tops(shape: &MarkupShape, roots: &[ShapeId]) -> Vec<ShapeId> {
    fn push(shape: &MarkupShape, nodes: &[ShapeId], tops: &mut Vec<ShapeId>) {
        maybe_grow(|| {
            for &id in nodes {
                if let ShapeKind::Branch(_) = shape.nodes[id].kind {
                    push(shape, &shape.nodes[id].children, tops);
                } else {
                    tops.push(id);
                }
            }
        });
    }
    let mut tops = Vec::new();
    push(shape, roots, &mut tops);
    tops
}

pub(crate) fn natural_ancestry(shape: &MarkupShape, top: ShapeId) -> Natural {
    match &shape.nodes[top].kind {
        ShapeKind::Element { name, .. } if holds_svg(shape, top) => match natural_of(name.as_str())
        {
            [] => &["svg"],
            natural => natural,
        },
        ShapeKind::Element { name, .. } => natural_of(name.as_str()),
        ShapeKind::Text { .. }
        | ShapeKind::TextHole
        | ShapeKind::Use { .. }
        | ShapeKind::Shown(_)
        | ShapeKind::Insert(_)
        | ShapeKind::Unchecked
        | ShapeKind::Branch(_) => &[],
    }
}

pub(crate) fn natural_of(name: &str) -> Natural {
    match name {
        "tr" => &["table", "tbody"],
        "td" | "th" => &["table", "tbody", "tr"],
        "tbody" | "thead" | "tfoot" | "caption" | "colgroup" => &["table"],
        "col" => &["table", "colgroup"],
        // An `<svg>` starts SVG content by itself, so it needs none around it.
        "svg" => &[],
        _ if NameClass::of(name) == NameClass::Svg => &["svg"],
        _ => &[],
    }
}

/// Whether the element is one like `<a>`, which HTML and SVG both have, and holds one that only
/// SVG has. Then it's meant to stand in an `<svg>`.
fn holds_svg(shape: &MarkupShape, top: ShapeId) -> bool {
    let mut open = vec![top];
    while let Some(id) = open.pop() {
        let node = &shape.nodes[id];
        match &node.kind {
            ShapeKind::Element { name, class, .. } => match class {
                NameClass::Svg if name.as_str() != "svg" => return true,
                NameClass::Either => open.extend(&node.children),
                NameClass::Svg | NameClass::Html => {}
            },
            ShapeKind::Branch(_) => open.extend(&node.children),
            ShapeKind::Text { .. }
            | ShapeKind::TextHole
            | ShapeKind::Use { .. }
            | ShapeKind::Shown(_)
            | ShapeKind::Insert(_)
            | ShapeKind::Unchecked => {}
        }
    }
    false
}
