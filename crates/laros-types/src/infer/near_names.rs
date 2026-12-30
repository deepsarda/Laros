//! A name that isn't declared, and the declared one that's nearly the same, if nothing else gives that one yet: a field
//! in braces or in `.with( )`, and a prop on a tag (Compiler → 12. Diagnostics → A nearest name).

use laros_base::Name;
use laros_diagnostics::messages::T015;
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, Edit, Message, nearest_name};
use laros_hir::ExprId;

use crate::ty::Ty;

use super::InferCtx;

/// The `declared` names that aren't `written`: what a misspelled one may mean.
pub(super) fn left_of<'d, 'w>(
    declared: impl Iterator<Item = &'d Name>,
    written: impl Iterator<Item = &'w Name>,
) -> Vec<Name> {
    let written: Vec<&Name> = written.collect();
    declared
        .filter(|name| !written.contains(name))
        .cloned()
        .collect()
}

/// The one of `left` that `name` is nearly the same as.
pub(super) fn near_of(name: &Name, left: &[Name]) -> Option<Name> {
    nearest_name(name.as_str(), left.iter().map(Name::as_str)).map(Name::new)
}

/// The `at`th name that `expr` writes: that of an argument, or of a field in braces.
pub(super) fn name_in(expr: ExprId, at: usize) -> BodyNode {
    BodyNode::ExprName {
        expr: expr.into_raw(),
        name: at as u32,
    }
}

impl InferCtx<'_> {
    /// Gives `field`, which stands at `node`, the error that `record` has no such field. Gives the one of `left` that
    /// it's nearly the name of.
    pub(super) fn emit_no_field(
        &mut self,
        node: BodyNode,
        record: &Ty,
        field: &Name,
        left: &[Name],
    ) -> Option<Name> {
        let (record, field) = (Arg::Ty(self.print_ty(record)), field.clone());
        let near = near_of(&field, left);
        let message = if let Some(near) = near.clone() {
            T015::NearField {
                record,
                field,
                near,
            }
            .into()
        } else {
            T015::UnknownField { record, field }.into()
        };
        self.emit_name(node, message, near.as_ref());
        near
    }

    /// Gives `name`, which stands at `node`, the error that `callee` has no such parameter, with the one of `left` that
    /// it's nearly the name of.
    pub(super) fn emit_no_parameter(
        &mut self,
        node: BodyNode,
        callee: &str,
        name: &Name,
        left: &[Name],
    ) {
        let body = self.body_ref.clone();
        let (at, left) = (Anchor::Body { body, node }, left.iter().map(Name::as_str));
        let error = Diagnostic::no_parameter(at, callee, name.as_str(), left);
        self.diagnostics.push(error);
    }

    /// Puts `message` at the name `node`, with a quick fix that writes `near` there.
    pub(super) fn emit_name(&mut self, node: BodyNode, message: Message, near: Option<&Name>) {
        let body = self.body_ref.clone();
        let at = Anchor::Body { body, node };
        let mut error = Diagnostic::new(message, at.clone());
        error.edit = near.map(|near| Edit::unsafe_replace(at, near.as_str()));
        self.diagnostics.push(error);
    }
}
