//! Calls of what Laros has a statement for: one of its own words, called as if it were a function,
//! like `everyFrame((dt) => { … })`, or a function of another language, like React's `useEffect` (API
//! reference → 3.10 JavaScript globals and what replaces them).
//!
//! The one error about the call says to write the statement. **What a lambda has before its body
//! goes with the call**: `everyFrame (Duration step) { … }` has the body alone, so that a parameter in
//! it has no type is nothing to report beside (Compiler → 12. Diagnostics → What stops a flood of
//! follow-on errors, rule 7).

use std::collections::BTreeSet;

use laros_base::Idx;
use laros_diagnostics::words::{RowId, Topic};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic};

use crate::body::{Body, Expr, ExprId};

use super::BodyResolution;

/// The calls in `body` that a statement stands for in Laros, as their errors in `resolution` say. A
/// function that the program has by such a name is called as any other, and is none of them.
#[must_use]
pub fn calls_of_statements(body: &Body, resolution: &BodyResolution) -> Vec<ExprId> {
    let errors = resolution.diagnostics.iter();
    let callees: BTreeSet<ExprId> = errors.filter_map(replaced_by_statement).collect();
    if callees.is_empty() {
        return Vec::new();
    }
    let mut calls = Vec::new();
    for (call, expr) in body.exprs.iter() {
        if let Expr::Call { callee, .. } = expr
            && callees.contains(callee)
        {
            calls.push(call);
        }
    }
    calls
}

/// The expression that `error` is at, when it says to write a statement, or a `derived` value, in
/// place of a function.
fn replaced_by_statement(error: &Diagnostic) -> Option<ExprId> {
    let Anchor::Body {
        node: BodyNode::Expr(at),
        ..
    } = error.anchor
    else {
        return None;
    };
    let is_statement = |arg: &Arg| matches!(arg, Arg::Word(row, _) if takes_no_lambda(*row));
    error
        .args
        .iter()
        .any(is_statement)
        .then(|| Idx::from_raw(at))
}

/// Whether `row` says to write what takes a block, or a value by itself, where a function took a lambda.
/// `useCallback` gives its lambda back, so there its parameters stay.
fn takes_no_lambda(row: RowId) -> bool {
    let row = row.row();
    matches!(row.topic, Topic::Effects | Topic::Timers)
        || row
            .words
            .iter()
            .any(|word| matches!(*word, "derived" | "useMemo"))
}
