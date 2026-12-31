//! The words of a call that can fail, and that nothing is said about.

use std::collections::HashMap;

use laros_diagnostics::messages::R001;
use laros_diagnostics::{Arg, BodyNode, Change, Diagnostic, Edit, Place as Side};
use laros_hir::ExprId;
use laros_types::as_result_ty;

use super::Place;
use crate::body_graph::Origin;

impl Place<'_> {
    /// The error of a call without a `?`. That goes behind all that follows the call: `db.products.byId(id)?.price?`.
    pub(super) fn unhandled(&self) -> Diagnostic {
        let at = |code: ExprId| self.anchor(BodyNode::Expr(code.into_raw()));
        let marked = self.anchor(self.node().origin.anchor());
        let call = Arg::Quote(self.callee().map_or_else(|| marked.clone(), at));
        let Origin::Expr(node) = self.node().origin else {
            return Diagnostic::new(R001::Missing { call }, marked);
        };
        let whole = self.whole_chain(node);
        let error = if whole == node {
            Diagnostic::new(R001::Missing { call }, marked)
        } else {
            Diagnostic::new(R001::MissingAtTheEnd { call }, marked)
        };
        // Types were right with the `Result`, and a `?` would take it out of there: `if (db.tags.create(name) is Ok)`.
        if self.gives_a_result(whole) {
            return error;
        }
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
