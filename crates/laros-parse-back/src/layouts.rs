//! Whether a page fits into its layouts (Compiler → 20. The parse-back check → A page inside its layouts).
//!
//! In a layout, what's below it stands in place of its `children`: the next layout, or the page. So it's checked as the
//! use of a component is, and the elements of each layout around it count.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::{ItemKey, Name};

use crate::fits::{Bodies, FitMisfit, Unfit, fit_checks, unfit_in};
use crate::misfits::Misfit;
use crate::shape::{MarkupShape, ShapeKind};

/// A layout, and what's below it on its route: the next layouts, and the page. Whatever a layout shows, each step down is
/// a shorter route, so the check ends.
struct InLayouts<'a> {
    route: &'a [ItemKey],
    bodies: &'a dyn Bodies,
    known: &'a Known,
}

/// What of a layout doesn't fit in an element, by the length of the route from the layout on. Without it, layouts that
/// show their `children` at two places would double the work, each one again.
type Known = RefCell<BTreeMap<(usize, Name), Arc<[Unfit]>>>;

impl Bodies for InLayouts<'_> {
    fn shape(&self, item: &ItemKey) -> Option<Arc<MarkupShape>> {
        let shape = self.bodies.shape(item)?;
        Some(match self.route {
            [layout, below, ..] if layout == item => Arc::new(filled(&shape, below)),
            _ => shape,
        })
    }

    fn misfits(&self, item: &ItemKey) -> Arc<[Misfit]> {
        self.bodies.misfits(item)
    }

    fn unfit_in(&self, item: &ItemKey, element: &Name) -> Arc<[Unfit]> {
        let route = match self.route {
            [_, below @ ..] if below.len() > 1 && below[0] == *item => below,
            // The page at the end, a component, or a layout that's shown with a tag.
            _ => return self.bodies.unfit_in(item, element),
        };
        let asked = (route.len(), element.clone());
        if let Some(known) = self.known.borrow().get(&asked) {
            return known.clone();
        }
        let unfit: Arc<[Unfit]> = unfit_in(item, element, &InLayouts { route, ..*self }).into();
        self.known.borrow_mut().insert(asked, unfit.clone());
        unfit
    }
}

/// The markup of a layout with `below` in place of its `children`, the one thing that it's handed.
fn filled(shape: &MarkupShape, below: &ItemKey) -> MarkupShape {
    let mut shape = shape.clone();
    let nodes = shape.nodes.iter();
    let inserts = nodes.filter(|(_, node)| matches!(node.kind, ShapeKind::Insert(_)));
    for id in inserts.map(|(id, _)| id).collect::<Vec<_>>() {
        let (item, fills) = (below.clone(), Vec::new());
        shape.nodes[id].kind = ShapeKind::Use { item, fills };
    }
    shape
}

/// What of the page, or of a layout below, doesn't fit where the first layout of `route` shows its `children`. Each
/// stands beside the markup of that layout, which has the body with the mistake there.
#[must_use]
pub fn layout_fit(route: &[ItemKey], bodies: &dyn Bodies) -> Vec<(MarkupShape, FitMisfit)> {
    let [layout, below @ ..] = route else {
        return Vec::new();
    };
    let Some(shape) = bodies.shape(layout) else {
        return Vec::new();
    };
    let known = &Known::default();
    let mut misfits = fit_checks(
        layout,
        &InLayouts {
            route,
            bodies,
            known,
        },
    );
    // The others are between the layout and a component of its own.
    misfits.retain(|it| matches!(shape.nodes[it.nodes[0]].kind, ShapeKind::Insert(_)));
    let named = misfits.into_iter().filter_map(|misfit| {
        let wrong = &misfit.unfit.as_ref()?.node;
        let (item, unfit) = below.iter().find_map(|item| {
            let own = bodies.unfit_in(item, &misfit.blamed.name);
            Some((item, own.iter().find(|it| it.node == *wrong)?.clone()))
        })?;
        let (mut blamed, unfit) = (misfit.blamed, Some(unfit));
        blamed.written_in.get_or_insert_with(|| layout.clone());
        let misfit = FitMisfit {
            unfit,
            blamed,
            ..misfit
        };
        Some((filled(&shape, item), misfit))
    });
    named.collect()
}
