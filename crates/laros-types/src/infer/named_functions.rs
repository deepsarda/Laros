//! What a body does with a function's name but call it. The function that an action or a form runs is for that one
//! only, and an exposed function is no value (Language specification → Expressions → Calls, rule 7; Types → Function
//! types).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_diagnostics::messages::{T015, T036};
use laros_hir::{Expr, ExprId, LocalId, Resolution, StdId, Stmt};

use crate::decl::{DeclDb, ItemSignatureKind, Runs};

use super::InferCtx;

/// The functions that a body names for something else to run.
#[derive(Debug, Default)]
pub(super) struct NamedFunctions {
    /// The tasks among the body's own functions, each with the first call of `action` or `formFor` that takes it.
    tasks: BTreeMap<LocalId, (StdId, ExprId)>,
    /// Where such a call, or a `mock`, names a function.
    places: BTreeSet<ExprId>,
}

impl InferCtx<'_> {
    /// `place` names a function that's run or mocked, and never a value.
    pub(super) fn takes_a_function(&mut self, place: ExprId) {
        self.named_functions.places.insert(place);
    }

    /// The `call` of `helper` runs `function`, one of the body's own. It's the task of one action or form only.
    pub(super) fn takes_a_task(&mut self, helper: StdId, call: ExprId, function: LocalId) {
        let tasks = &mut self.named_functions.tasks;
        let first = *tasks.entry(function).or_insert((helper, call));
        if first != (helper, call) {
            let name = self.body.locals[function].name.clone();
            self.emit_expr(call, T015::LocalTaskExclusivity { name });
        }
    }

    /// Checks each name of a function in the body, once it's known which of them are tasks.
    pub(super) fn check_named_functions(&mut self) {
        let named = std::mem::take(&mut self.named_functions);
        let body = self.body;
        let callees: BTreeSet<ExprId> = body
            .exprs
            .iter()
            .filter_map(|(_, expr)| {
                if let Expr::Call { callee, .. } = expr {
                    Some(*callee)
                } else {
                    None
                }
            })
            .collect();
        for (at, expr) in body.exprs.iter() {
            if !matches!(expr, Expr::Path(_)) || named.places.contains(&at) {
                continue;
            }
            let named_here = self.res.expr_resolutions.get(at);
            if let Some(Resolution::Local(local)) = named_here {
                if let Some(&(helper, call)) = named.tasks.get(local) {
                    self.emit_task_elsewhere(at, *local, helper, call);
                }
            } else if let Some(Resolution::Item(key)) = named_here
                && !callees.contains(&at)
                && let ItemSignatureKind::Function(sig) = &self.db.signature(key).kind
                && sig.runs == Runs::Exposed
                && let Some(function) = key.name.ident()
            {
                let function = function.clone();
                self.emit_expr(at, T036::ExposedAsValue { function });
            }
        }
    }

    fn emit_task_elsewhere(&mut self, at: ExprId, task: LocalId, helper: StdId, call: ExprId) {
        let function = self.body.locals[task].name.clone();
        let action = self.variable_of(call).filter(|_| helper == StdId::ACTION);
        if let Some(action) = action {
            self.emit_expr(at, T036::TaskOfAnAction { function, action });
        } else {
            self.emit_expr(at, T036::TaskElsewhere { function });
        }
    }

    /// The variable that starts as `value`.
    fn variable_of(&self, value: ExprId) -> Option<Name> {
        self.body.stmts.iter().find_map(|(_, stmt)| {
            if let Stmt::Value { local, init, .. } = stmt
                && *init == Some(value)
            {
                Some(self.body.locals[*local].name.clone())
            } else {
                None
            }
        })
    }
}
