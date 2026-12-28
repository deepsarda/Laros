//! `@allow(lint, "reason")` suppression for lint diagnostics during final placement.

use laros_base::Idx;
use laros_diagnostics::{Anchor, BodyNode, BodyPart, Diagnostic, Severity};

use crate::Db;
use crate::inputs::ItemId;

use super::super::hir::{body, signature_body};

/// Drops warning diagnostics that carry a lint name and an `allow_on` target whose declaration
/// has a matching `@allow(lint, "non-empty reason")` attribute.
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
    match target {
        Anchor::Item { item, .. } => {
            let sig = signature_body(db, ItemId::new(db, item.clone()));
            sig.has_allow_attr(&sig.signature_entries.attr_args, lint)
        }
        Anchor::Body {
            body: body_ref,
            node: BodyNode::Stmt(raw),
        } => {
            let item_id = ItemId::new(db, body_ref.item.clone());
            let b = match body_ref.part {
                BodyPart::Block => body(db, item_id),
                BodyPart::Signature => signature_body(db, item_id),
            };
            b.stmt_has_allow(Idx::from_raw(*raw), lint)
        }
        Anchor::Syntax { .. }
        | Anchor::Text { .. }
        | Anchor::Import { .. }
        | Anchor::Body { .. }
        | Anchor::File(_)
        | Anchor::Project => false,
    }
}
