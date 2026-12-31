//! Whether a page fits into its layouts (Compiler → 20. The parse-back check → A page inside its layouts).
//!
//! In a layout, what's below it stands in place of its `children`: the next layout, or the page. So it's checked as the
//! use of a component is, and the elements of each layout around it count.

use std::sync::Arc;

use laros_base::{ItemKey, Name};

use crate::fits::{Bodies, FitMisfit, Unfit, fit_checks, unfit_in};
use crate::misfits::Misfit;
use crate::shape::{MarkupShape, ShapeKind};

/// A route's layouts, the outermost first, and its page.
struct InLayouts<'a> {
    route: &'a [ItemKey],
    bodies: &'a dyn Bodies,
}

impl InLayouts<'_> {
    /// What stands in place of the `children` of `item`, if that's one of the layouts.
    fn below(&self, item: &ItemKey) -> Option<&ItemKey> {
        let place = self.route.iter().position(|it| it == item)?;
        self.route.get(place + 1)
    }
}

impl Bodies for InLayouts<'_> {
    fn shape(&self, item: &ItemKey) -> Option<Arc<MarkupShape>> {
        let shape = self.bodies.shape(item)?;
        Some(match self.below(item) {
            Some(below) => Arc::new(filled(&shape, below)),
            None => shape,
        })
    }

    fn misfits(&self, item: &ItemKey) -> Arc<[Misfit]> {
        self.bodies.misfits(item)
    }

    fn unfit_in(&self, item: &ItemKey, element: &Name) -> Arc<[Unfit]> {
        match self.below(item) {
            Some(_) => unfit_in(item, element, self).into(),
            None => self.bodies.unfit_in(item, element),
        }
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
    let mut misfits = fit_checks(layout, &InLayouts { route, bodies });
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
