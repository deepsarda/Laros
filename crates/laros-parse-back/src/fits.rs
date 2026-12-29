//! Whether a body's markup fits where it's used (Language specification → Markup → Tags, rule 10).
//!
//! A component is checked on its own, so what's around it isn't known there: a `<PriceTag>` with
//! a link in it is fine until somebody puts it in a link. Two questions answer that:
//!
//! 1. [`unfit_in`]: what of a body's markup, and of all that it shows, can't stand inside one
//!    element? Asked for each element around a use, the answer is known for all its uses.
//! 2. [`fit_checks`]: does something of that stand in the elements that a body writes around the
//!    use? The parser gets those elements, all of them, with the thing itself in place of the use.
//!
//! One element at a time, because asking for every row of elements would never end for a component
//! that puts itself into many: ten marks can stand in each other in millions of orders. It's
//! enough, since a misfit is the fault of one element, and what's between the two either hides it
//! (a `<button>` hides the `<p>` around it from a `<div>`) or doesn't. The parser has a few rules
//! that take two, like one for an `<hr>` in an `<option>` that's in a `<select>`. If those stand in
//! different bodies, nothing is found.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::Arc;

use laros_base::{ArenaMap, ItemKey, Name, maybe_grow};

use crate::ancestry::{Ancestry, Around, tops_by_ancestry};
use crate::compare::MisfitKind;
use crate::misfits::{Blamed, MAX_MISFITS, Markup, Misfit, misfits};
use crate::names::NameClass;
use crate::places::{Place, PlacedUse, all_places, places_in_body};
use crate::shape::{BranchKind, MarkupShape, ShapeId, ShapeKind, ShapeNode};

/// What the check reads of other bodies.
pub trait Bodies {
    /// The markup of a body. `None` if it's gone.
    fn shape(&self, item: &ItemKey) -> Option<Arc<MarkupShape>>;

    /// Its own [`misfits`](crate::misfits()).
    fn misfits(&self, item: &ItemKey) -> Arc<[Misfit]>;

    /// [`unfit_in`] for that body. One that shows itself asks for its own answer while it's worked
    /// out: that's nothing at first, and then the last answer, until none changes anymore.
    fn unfit_in(&self, item: &ItemKey, element: &Name) -> Arc<[Unfit]>;
}

/// A piece of a body's markup that can't stand inside an element.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unfit {
    /// The element, without what's in it, or text.
    pub node: ShapeKind,
    /// Whether the body's markup starts with it: no element of the body is around it.
    pub at_top: bool,
    /// The body it's written in, if that's another one, which this one shows.
    pub written_in: Option<ItemKey>,
    /// How many uses lead to it.
    pub uses: usize,
}

/// What of the markup of `item` doesn't fit in `element`: each kind of element once.
#[must_use]
pub fn unfit_in(item: &ItemKey, element: &Name, bodies: &dyn Bodies) -> Vec<Unfit> {
    let mut unfit = Vec::new();
    // A body with a mistake of its own has its error.
    if let Some(shape) = bodies.shape(item)
        && bodies.misfits(item).is_empty()
    {
        maybe_grow(|| {
            for place in places_in_body(&shape, bodies) {
                unfit_at(&shape, &place, element, bodies, &mut unfit);
            }
        });
    }
    // In this order, what a longer way leads to moves nothing that has a shorter one. So it makes
    // no difference which of two bodies that show each other is asked first.
    unfit.sort_by_key(|unfit| unfit.uses);
    unfit
}

/// What doesn't fit of one template, at one place where it's shown.
///
/// Of a body that's used there, each thing is judged alone, whatever else its answer holds. So a
/// longer answer never takes something out of this one, and the rounds come to an end.
fn unfit_at(
    shape: &MarkupShape,
    place: &Place,
    element: &Name,
    bodies: &dyn Bodies,
    unfit: &mut Vec<Unfit>,
) {
    let tops = &shape.templates[place.template];
    let in_element = Ancestry::of(element.clone());
    let mut left_out = ArenaMap::new();
    let mut parses = 0..MAX_MISFITS;
    if !place.around.written.is_empty() {
        // What doesn't fit where the body itself puts it has its error there.
        let markup = Markup {
            shape,
            tops,
            ancestry: &place.around,
        };
        while parses.next().is_some()
            && let Some(found) = markup.first_misfit(&left_out)
        {
            left_out.extend(found.nodes.iter().map(|&node| (node, ())));
        }
    }
    let markup = Markup {
        shape,
        tops,
        ancestry: &in_element.with(&place.around, None),
    };
    while parses.next().is_some()
        && let Some(found) = markup.first_misfit(&left_out)
    {
        left_out.extend(found.nodes.iter().map(|&node| (node, ())));
        if found.blamed != Blamed::Around(0) {
            continue;
        }
        for node in found.nodes {
            let Some(kind) = plain(&shape.nodes[node].kind) else {
                continue;
            };
            // Another one like it would be no news.
            for (other, node) in shape.nodes.iter() {
                if plain(&node.kind).as_ref() == Some(&kind) {
                    left_out.insert(other, ());
                }
            }
            let new = Unfit {
                node: kind,
                at_top: found.at_top && place.around.written.is_empty(),
                written_in: None,
                uses: 0,
            };
            add(unfit, new);
        }
    }
    let mut seen = BTreeSet::new();
    for used in &place.uses {
        if !seen.insert((&used.item, used.names())) {
            continue;
        }
        for inner in &*bodies.unfit_in(&used.item, element) {
            let (row, node) = row(&used.around, &inner.node);
            let markup = Markup {
                shape: &row,
                tops: &row.templates[MarkupShape::BODY],
                ancestry: &in_element,
            };
            let found = markup.first_misfit(&ArenaMap::new());
            let is_unfit = found
                .is_some_and(|found| found.blamed == Blamed::Around(0) && found.nodes == [node]);
            // If the body's own elements can't hold it either, the error is at this use.
            if is_unfit && misfits(&row).is_empty() {
                let new = Unfit {
                    node: inner.node.clone(),
                    at_top: inner.at_top && used.around.written.is_empty(),
                    written_in: inner.written_in.as_ref().or(Some(&used.item)).cloned(),
                    uses: inner.uses + 1,
                };
                add(unfit, new);
            }
        }
    }
}

/// Markup that's only `node` in the elements `around` it, one in the other.
fn row(around: &Ancestry, node: &ShapeKind) -> (MarkupShape, ShapeId) {
    let mut shape = MarkupShape::default();
    let node = shape.nodes.alloc(ShapeNode {
        kind: node.clone(),
        children: Vec::new(),
    });
    let mut top = node;
    for around in around.written.iter().rev() {
        top = shape.nodes.alloc(ShapeNode {
            kind: ShapeKind::Element {
                class: NameClass::of(around.name.as_str()),
                name: around.name.clone(),
                parse_attrs: Vec::new(),
            },
            children: vec![top],
        });
    }
    shape.templates.push(vec![top]);
    (shape, node)
}

/// Keeps one of each element: the one that the fewest uses lead to, or else the first. So bodies
/// that show each other agree on one.
fn add(unfit: &mut Vec<Unfit>, new: Unfit) {
    match unfit.iter_mut().find(|known| known.node == new.node) {
        Some(known) if new.uses < known.uses => *known = new,
        Some(_) => {}
        None => unfit.push(new),
    }
}

/// An element or text as it's compared: the parser reads all text alike that isn't blank.
fn plain(kind: &ShapeKind) -> Option<ShapeKind> {
    match kind {
        ShapeKind::Element { .. } => Some(kind.clone()),
        ShapeKind::Text { blank: false } | ShapeKind::TextHole => {
            Some(ShapeKind::Text { blank: false })
        }
        ShapeKind::Text { blank: true }
        | ShapeKind::Use { .. }
        | ShapeKind::Shown(_)
        | ShapeKind::Insert(_)
        | ShapeKind::Unchecked
        | ShapeKind::Branch(_) => None,
    }
}

/// Two pieces of markup, from two bodies or from two templates of one, that don't fit together.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FitMisfit {
    pub kind: MisfitKind,
    /// Where the error goes, in written order: uses of other bodies, or markup that this one hands
    /// to another one.
    pub nodes: Vec<ShapeId>,
    /// At a use: what of the used body doesn't fit.
    pub unfit: Option<Unfit>,
    /// The element that made the parser do it.
    pub blamed: Around,
}

/// The misfits between the markup of `item` and that of the bodies it uses, in written order. Each
/// use has one at most: the next one comes up once that's mended.
#[must_use]
pub fn fit_checks(item: &ItemKey, bodies: &dyn Bodies) -> Vec<FitMisfit> {
    let mut found_misfits = Vec::new();
    let Some(shape) = bodies.shape(item) else {
        return found_misfits;
    };
    // What has its error already.
    let mut done = ArenaMap::new();
    for misfit in &*bodies.misfits(item) {
        done.extend(misfit.nodes.iter().map(|&node| (node, ())));
    }
    for place in all_places(&shape, bodies) {
        let filled = Filled::new(&shape, &place, |used, unfit| {
            for element in used.names() {
                for new in &*bodies.unfit_in(&used.item, element) {
                    add(unfit, new.clone());
                }
            }
        });
        for (ancestry, tops) in &filled.parts(&place) {
            let markup = filled.markup(tops, ancestry);
            let mut left_out = done.clone();
            while found_misfits.len() < MAX_MISFITS
                && let Some(found) = markup.first_misfit(&left_out)
            {
                left_out.extend(found.nodes.iter().map(|&node| (node, ())));
                let blamed = match found.blamed {
                    Blamed::Around(at) => ancestry.written[at].clone(),
                    Blamed::Node(node) => written_here(&shape, node),
                    Blamed::Nothing => continue,
                };
                let mut nodes: Vec<ShapeId> = Vec::new();
                let mut unfit = None;
                for node in found.nodes {
                    let node = if let Some((used, stand_in)) = filled.stands_for.get(node) {
                        // The stand-in is there without what's around it in its body, which may
                        // hide it from this element.
                        let in_blamed = bodies.unfit_in(&used.item, &blamed.name);
                        let known = in_blamed.iter().find(|known| known.node == stand_in.node);
                        if known.is_none() {
                            continue;
                        }
                        unfit = unfit.or(known.cloned());
                        used.node
                    } else if matches!(found.blamed, Blamed::Around(_)) {
                        node
                    } else {
                        // Both are markup of this template, which was checked on its own.
                        continue;
                    };
                    if !nodes.contains(&node) {
                        nodes.push(node);
                    }
                }
                if nodes.is_empty() {
                    continue;
                }
                left_out.extend(nodes.iter().map(|&node| (node, ())));
                done.extend(nodes.iter().map(|&node| (node, ())));
                found_misfits.push(FitMisfit {
                    kind: found.kind,
                    nodes,
                    unfit,
                    blamed,
                });
            }
        }
    }
    found_misfits
}

fn written_here(shape: &MarkupShape, element: ShapeId) -> Around {
    let name = if let ShapeKind::Element { name, .. } = &shape.nodes[element].kind {
        name.clone()
    } else {
        Name::missing()
    };
    Around {
        name,
        written_in: None,
    }
}

/// A copy of a shape in which each use holds what may not fit of the body it uses, one thing after
/// another. One that fits stays where it is, so it changes nothing for the next.
struct Filled<'a> {
    shape: Cow<'a, MarkupShape>,
    /// The use that each new node is for, and what it is there.
    stands_for: ArenaMap<ShapeId, (&'a PlacedUse, Unfit)>,
}

impl<'a> Filled<'a> {
    fn new(
        shape: &'a MarkupShape,
        place: &'a Place,
        may_not_fit: impl Fn(&PlacedUse, &mut Vec<Unfit>),
    ) -> Self {
        let mut shape = Cow::Borrowed(shape);
        let mut stands_for = ArenaMap::new();
        for used in &place.uses {
            let mut unfit = Vec::new();
            may_not_fit(used, &mut unfit);
            if unfit.is_empty() {
                continue;
            }
            let shape = shape.to_mut();
            let children = unfit.into_iter().map(|unfit| {
                let node = shape.nodes.alloc(ShapeNode {
                    kind: unfit.node.clone(),
                    children: Vec::new(),
                });
                stands_for.insert(node, (used, unfit));
                node
            });
            shape.nodes[used.node] = ShapeNode {
                children: children.collect(),
                kind: ShapeKind::Branch(BranchKind::If),
            };
        }
        Self { shape, stands_for }
    }

    /// The top nodes of the template with what's around them. The body's own markup was checked on
    /// its own, so it's none if nothing is around it and nothing stands in it for a use.
    fn parts(&self, place: &Place) -> Vec<(Ancestry, Vec<ShapeId>)> {
        let tops = &self.shape.templates[place.template];
        if !place.around.written.is_empty() {
            vec![(place.around.clone(), tops.clone())]
        } else if self.stands_for.is_empty() {
            Vec::new()
        } else {
            tops_by_ancestry(&self.shape, tops)
        }
    }

    fn markup<'m>(&'m self, tops: &'m [ShapeId], ancestry: &'m Ancestry) -> Markup<'m> {
        Markup {
            shape: &self.shape,
            tops,
            ancestry,
        }
    }
}
