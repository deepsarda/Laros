//! The words of a call that needs a `?`, and of one that needs none.

use std::collections::HashMap;

use laros_diagnostics::messages::{R001, R002};
use laros_diagnostics::{Arg, BodyNode, Change, Diagnostic, Edit, Place as Side};
use laros_hir::{Expr, ExprId};
use laros_types::as_result_ty;

use super::Place;
use crate::body_graph::Origin;

impl Place<'_> {
    pub(super) fn question(&self) -> Diagnostic {
        self.nothing_to_pass_on().unwrap_or_else(|| self.missing())
    }

    /// The error of the `?` behind a call that can't fail. `None` if the call has none.
    fn nothing_to_pass_on(&self) -> Option<Diagnostic> {
        let Origin::Expr(node) = self.node().origin else {
            return None;
        };
        let whole = self.whole_chain(node);
        let mut exprs = self.code.body.exprs.iter();
        let (question, _) =
            exprs.find(|(_, expr)| matches!(expr, Expr::Try(it) if *it == whole))?;
        let expr = question.into_raw();
        let callee = BodyNode::Expr(self.callee()?.into_raw());
        let call = Arg::Quote(self.anchor(callee));
        let marked = self.anchor(BodyNode::Expr(expr));
        let sign = self.anchor(BodyNode::ExprName { expr, name: 0 });
        let error = Diagnostic::new(R002::NothingToPassOn { call }, marked);
        Some(error.with_edit(Edit::safe_replace(sign, "")))
    }

    /// The error of a call without a `?`. That goes behind all that follows the call: `db.products.byId(id)?.price?`.
    fn missing(&self) -> Diagnostic {
        let at = |code: ExprId| self.anchor(BodyNode::Expr(code.into_raw()));
        let marked = self.anchor(self.node().origin.anchor());
        let call = Arg::Quote(self.callee().map_or_else(|| marked.clone(), at));
        let Origin::Expr(node) = self.node().origin else {
            return Diagnostic::new(R001::Missing { call }, marked);
        };
        let whole = self.whole_chain(node);
        // Types were right with the `Result`, and a `?` would take it out of there: `if (db.tags.create(name) is Ok)`.
        if self.gives_a_result(whole) {
            return Diagnostic::new(R001::GivesAResult { call }, marked);
        }
        let error = if whole == node {
            Diagnostic::new(R001::Missing { call }, marked)
        } else {
            Diagnostic::new(R001::MissingAtTheEnd { call }, marked)
        };
        let change = Change::Text {
            at: at(whole),
            place: Side::After,
            text: "?".to_owned(),
        };
        // A `match` may be what's meant.
        error.with_edit(Edit {
            changes: Box::new([change]),
            safe: false,
        })
    }

    /// Whether `value` is a call that gives a `Result`.
    fn gives_a_result(&self, value: ExprId) -> bool {
        let nodes = self.code.graph.bodies.iter().flat_map(|body| &body.nodes);
        let mut here = nodes.filter(|node| node.origin == Origin::Expr(value));
        here.any(|node| {
            node.ty
                .as_ref()
                .is_some_and(|ty| as_result_ty(ty).is_some())
        })
    }

    /// The longest value that goes on from `start` with members, calls and items.
    fn whole_chain(&self, start: ExprId) -> ExprId {
        let body = &self.code.body;
        let values = body.exprs.iter().map(|(id, _)| id);
        let goes_on = values.filter_map(|id| Some((body.chain_of(id).nth(1)?, id)));
        let goes_on: HashMap<ExprId, ExprId> = goes_on.collect();
        let mut whole = start;
        while let Some(&longer) = goes_on.get(&whole) {
            whole = longer;
        }
        whole
    }
}
