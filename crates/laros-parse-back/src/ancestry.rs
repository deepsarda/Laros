//! Natural ancestries: the elements that a template's top nodes need around them to be taken as
//! written, and no more. Without them, the parser would drop a row component's `<tr>`, and with
//! it everything that the check should read in it.

use laros_base::maybe_grow;

use crate::names::NameClass;
use crate::shape::{MarkupShape, ShapeId, ShapeKind};

/// Element names, outermost first.
pub(crate) type Ancestry = &'static [&'static str];

/// The top nodes of a template, by the ancestry they need, in the order these come up. A template
/// with a `<tr>` in one branch and a `<div>` in the other needs two, and is parsed once in each.
pub(crate) fn tops_by_ancestry(
    shape: &MarkupShape,
    roots: &[ShapeId],
) -> Vec<(Ancestry, Vec<ShapeId>)> {
    let mut tops = Vec::new();
    push_tops(shape, roots, &mut tops);
    let mut groups: Vec<(Ancestry, Vec<ShapeId>)> = Vec::new();
    for top in tops {
        let ancestry = natural_ancestry(shape, top);
        match groups.iter_mut().find(|(known, _)| *known == ancestry) {
            Some((_, group)) => group.push(top),
            None => groups.push((ancestry, vec![top])),
        }
    }
    groups
}

/// A branch at the top is no node of the page: what it holds is.
fn push_tops(shape: &MarkupShape, nodes: &[ShapeId], tops: &mut Vec<ShapeId>) {
    maybe_grow(|| {
        for &id in nodes {
            match shape.nodes[id].kind {
                ShapeKind::Branch(_) => push_tops(shape, &shape.nodes[id].children, tops),
                ShapeKind::Element { .. }
                | ShapeKind::Text { .. }
                | ShapeKind::TextHole
                | ShapeKind::Placeholder(_) => tops.push(id),
            }
        }
    });
}

fn natural_ancestry(shape: &MarkupShape, top: ShapeId) -> Ancestry {
    let ShapeKind::Element { name, .. } = &shape.nodes[top].kind else {
        return &[];
    };
    match name.as_str() {
        "tr" => &["table", "tbody"],
        "td" | "th" => &["table", "tbody", "tr"],
        "tbody" | "thead" | "tfoot" | "caption" | "colgroup" => &["table"],
        "col" => &["table", "colgroup"],
        _ if belongs_in_svg(shape, top) => &["svg"],
        _ => &[],
    }
}

/// Whether the element is meant to stand in an `<svg>`: one that only SVG has, or one like `<a>`
/// that holds one of those.
fn belongs_in_svg(shape: &MarkupShape, top: ShapeId) -> bool {
    let mut open = vec![top];
    while let Some(id) = open.pop() {
        let node = &shape.nodes[id];
        match &node.kind {
            // An `<svg>` starts SVG content by itself, so it needs none around it.
            ShapeKind::Element { name, class, .. } => match class {
                NameClass::Svg if name.as_str() != "svg" => return true,
                NameClass::Either => open.extend(&node.children),
                NameClass::Svg | NameClass::Html => {}
            },
            ShapeKind::Branch(_) => open.extend(&node.children),
            ShapeKind::Text { .. } | ShapeKind::TextHole | ShapeKind::Placeholder(_) => {}
        }
    }
    false
}
