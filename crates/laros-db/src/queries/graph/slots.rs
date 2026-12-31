//! What the components that get a layout's page do with it.

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::Diagnostic;
use laros_graph::slots::{Markup, page_errors};

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::body;

use super::body::body_graph;
use super::skeleton::skeleton_shape;

/// The errors of the page of `layout` in the components that it goes to.
pub(super) fn page_diagnostics(db: &dyn Db, layout: &ItemKey) -> Vec<Diagnostic> {
    if layout.kind != ItemKind::Layout {
        return Vec::new();
    }
    let code_of = |item: &ItemKey| {
        let item = ItemId::new(db, item.clone());
        let shape = skeleton_shape(db, item)?;
        let (body, graph) = (body(db, item), body_graph(db, item));
        Some(Markup { shape, body, graph })
    };
    page_errors(layout, &code_of)
}
