//! `mock f => value` in a test (Language specification → Statements → Statements in a test, rules 3 to 7).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_hir::{Expr, ExprId, Resolution};

use crate::decl::{DeclDb, ItemSignatureKind, Runs};
use crate::fits::{FitSite, as_stream_ty, std_adt_named};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::given::live;

impl InferCtx<'_> {
    /// Checks the `value` that every call of the function `target` gives from here on: what the function returns,
    /// or a state of its live value if it's exposed.
    pub(super) fn check_mock(&mut self, target: ExprId, value: ExprId) {
        self.takes_a_function(target);
        let ty = self.type_expr(target, None);
        let Ty::Fn(function) = self.unifier.resolve_deep(&ty) else {
            let _ = self.type_expr(value, Some(&Ty::Unknown));
            return;
        };
        let states = self.states_of(target, &function.ret);
        if !states.is_some_and(|states| self.check_state(value, states)) {
            let _ = self.check_expr(value, &function.ret, FitSite::Normal);
        }
    }

    /// The live value that a component gets for a call of `target`, which returns a `returns`. `None` where it isn't
    /// an exposed function.
    fn states_of(&self, target: ExprId, returns: &Ty) -> Option<Ty> {
        let Some(Resolution::Item(key)) = self.res.expr_resolutions.get(target) else {
            return None;
        };
        let signature = self.db.signature(key);
        let ItemSignatureKind::Function(sig) = &signature.kind else {
            return None;
        };
        let reports = sig.reports.first().cloned().unwrap_or(Ty::Void);
        (sig.runs == Runs::Exposed).then(|| live(returns.clone(), reports))
    }

    /// Checks a `value` that names one of the `states` of a live value, as in `Failed(GaveUp(Timeout), attempt: 3)`.
    /// `false` where it names none.
    fn check_state(&mut self, value: ExprId, states: Ty) -> bool {
        let (named, args) = if let Expr::Call { callee, args, .. } = &self.body.exprs[value] {
            (*callee, &args[..])
        } else {
            (value, &[][..])
        };
        let Expr::Path(path) = &self.body.exprs[named] else {
            return false;
        };
        let waits = matches!(
            self.res.expr_resolutions.get(named),
            Some(Resolution::CaseWaiting)
        );
        let Some(name) = path.segments.last().filter(|_| waits) else {
            return false;
        };
        let Some(params) = params_of_state(name.as_str(), &states) else {
            return false;
        };
        self.check_args(value, name.as_str(), &params, args, &BTreeMap::new());
        self.record_expr_ty(value, states);
        true
    }
}

/// What the state `name` of a live value is built from in a test (API reference → 19.1): the value or the error first,
/// then its details, each with a default.
fn params_of_state(name: &str, states: &Ty) -> Option<Vec<(Name, Ty, bool)>> {
    let Ty::Adt(adt) = states else { return None };
    let [value, error, ..] = &adt.args[..] else {
        return None;
    };
    // The value of a stream is the list of its chunks, and so is what's there of it.
    let chunks = as_stream_ty(states).map(|(chunk, _)| std_adt_named("List", [chunk.clone()]));
    let partial = chunks.as_ref().or(adt.args.get(2)).cloned();
    let named = |name| std_adt_named(name, []);
    let params = match name {
        "Pending" => vec![
            ("why", named("WaitReason"), true),
            ("slow", Ty::Prim(Prim::Boolean), true),
            ("partial", Ty::nullable(partial?), true),
        ],
        "Done" => vec![
            ("value", chunks.unwrap_or_else(|| value.clone()), false),
            ("freshness", named("Freshness"), true),
        ],
        "Failed" => vec![
            (
                "error",
                std_adt_named("RequestError", [error.clone()]),
                false,
            ),
            ("attempt", Ty::Prim(Prim::Number), true),
        ],
        _ => return None,
    };
    let params = params.into_iter();
    Some(
        params
            .map(|(name, ty, has_default)| (Name::new(name), ty, has_default))
            .collect(),
    )
}
