//! `@allow(lint, "reason")` suppression for lint diagnostics during final placement.

use laros_base::Idx;
use laros_diagnostics::{Anchor, BodyNode, Diagnostic, Severity};

use crate::Db;
use crate::inputs::ItemId;

use super::super::hir::{ItemBody, signature_body};

/// Drops warning diagnostics that carry a lint name and an `allow_on` target, where that declaration
/// or one around the marked code has a matching `@allow(lint, "non-empty reason")` attribute.
pub fn suppress_allowed(db: &dyn Db, diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.retain(|diag| !is_allowed(db, diag));
}

fn is_allowed(db: &dyn Db, diag: &Diagnostic) -> bool {
    let row = diag.code().row();
    if row.severity != Severity::Warning {
        return false;
    }
    let (Some(lint), Some(target)) = (row.lint, diag.allow_on.as_ref()) else {
        return false;
    };
    if let Anchor::Body {
        body,
        node: BodyNode::Expr(raw),
    } = &diag.anchor
    {
        let body = ItemBody::new(db, body.clone()).body();
        if body.code_has_allow(Idx::from_raw(*raw), lint) {
            return true;
        }
    }
    match target {
        Anchor::Item { item, .. } => {
            let sig = signature_body(db, ItemId::new(db, item.clone()));
            sig.has_allow_attr(&sig.signature_entries.attr_args, lint)
        }
        Anchor::Body {
            body: body_ref,
            node: BodyNode::Stmt(raw),
        } => {
            let body = ItemBody::new(db, body_ref.clone()).body();
            body.stmt_has_allow(Idx::from_raw(*raw), lint)
        }
        Anchor::Syntax { .. }
        | Anchor::Text { .. }
        | Anchor::Import { .. }
        | Anchor::Body { .. }
        | Anchor::File(_)
        | Anchor::Project => false,
    }
}
