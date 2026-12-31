//! Gives an error its place: the expression, the pattern, the statement or the tag that it's about.

use laros_diagnostics::messages::T017;
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, ItemPart, Message};
use laros_hir::{ElementId, Expr, ExprId, PatId, StmtId};

use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    /// The place of a `node` of this body.
    pub(in crate::infer) fn anchor_at(&self, node: BodyNode) -> Anchor {
        Anchor::Body {
            body: self.body_ref.clone(),
            node,
        }
    }

    pub(in crate::infer) fn emit_at_node(&mut self, node: BodyNode, msg: impl Into<Message>) {
        let error = Diagnostic::new(msg, self.anchor_at(node));
        self.diagnostics.push(error);
    }

    /// Records an error at an expression. Every error at one goes through here, so none is ever at an
    /// [`Expr::Missing`]: that may have no place in the text, and the parser has already said what's missing. And
    /// none says "Test it first" about a value that was tested.
    pub(in crate::infer) fn emit_expr(&mut self, expr_id: ExprId, msg: impl Into<Message>) {
        if !matches!(self.body.exprs[expr_id], Expr::Missing) {
            let msg = msg.into();
            let instead = self.mistake_of_null_that_is_back(expr_id, &msg);
            let node = BodyNode::Expr(expr_id.into_raw());
            self.emit_at_node(node, instead.cloned().unwrap_or(msg));
        }
    }

    pub(in crate::infer) fn emit_pat(&mut self, pat_id: PatId, msg: impl Into<Message>) {
        self.emit_at_node(BodyNode::Pat(pat_id.into_raw()), msg);
    }

    pub(in crate::infer) fn emit_stmt(&mut self, stmt_id: StmtId, msg: impl Into<Message>) {
        self.emit_at_node(BodyNode::Stmt(stmt_id.into_raw()), msg);
    }

    /// Records an error at the name of a tag.
    pub(in crate::infer) fn emit_element(&mut self, elem_id: ElementId, msg: impl Into<Message>) {
        self.emit_at_node(BodyNode::ElementName(elem_id.into_raw()), msg);
    }

    /// Records an error at the name of a tag's attribute.
    pub(in crate::infer) fn emit_element_attr(
        &mut self,
        elem_id: ElementId,
        attr: u32,
        msg: impl Into<Message>,
    ) {
        let element = elem_id.into_raw();
        self.emit_at_node(BodyNode::AttrName { element, attr }, msg);
    }

    /// Records, at the name of the declaration, that code gets to the end of its body without the `expected` value.
    pub(in crate::infer) fn emit_item_missing_return(&mut self, expected: &Ty) {
        let expected = Arg::Ty(self.print_ty(expected));
        self.emit_item(ItemPart::Name, T017::MissingReturn { expected });
    }

    /// Records an error at a `part` of the declaration outside of its bodies.
    pub(in crate::infer) fn emit_item(&mut self, part: ItemPart, msg: impl Into<Message>) {
        let item = self.item.clone();
        let error = Diagnostic::new(msg, Anchor::Item { item, part });
        self.diagnostics.push(error);
    }

    /// The code of an expression, for a message that names it.
    pub(in crate::infer) fn quote(&self, expr_id: ExprId) -> Arg {
        Arg::Quote(self.anchor_at(BodyNode::Expr(expr_id.into_raw())))
    }
}
