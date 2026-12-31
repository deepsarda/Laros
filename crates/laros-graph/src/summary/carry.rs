//! What a call takes over from the summary of the body that it runs.

use laros_hir::ContextOp;

use crate::body_graph::Region;
use crate::contexts::Context;
use crate::facts::{Elem, ElemSet, Facts, Op, Term};

use super::Summary;

/// The facts that a call in `region` gets from `callee`. A function that `runs_elsewhere` only gives its answer: it runs
/// in a request of its own, or in a worker.
pub(super) fn carried(callee: &Summary, runs_elsewhere: bool, region: Region) -> Facts {
    // Nobody knows yet which value stands for which parameter.
    let of = callee.facts.filled(&|_| Term::any());
    let mut facts = Facts::default();
    facts.key.direct = of.key.direct.clone();
    facts.knows = of.knows.clone();
    // What a context has to allow, that of the callee has allowed already.
    let is_left = |op: &Op| callee.own_context.is_none() || !matches!(op, Op::InContext(_));
    facts.does.ops = only(&of.does.ops, is_left);
    if is_shown(region) {
        facts.needs = of.needs.clone();
    }
    if runs_elsewhere {
        let writes = only(&of.does.ops, |op| {
            matches!(op, Op::Write(_) | Op::Session(_) | Op::Cookie(_))
        });
        let call = Elem::Own(Op::InContext(ContextOp::CallWrite));
        let calls = writes.iter().map(|(_, bit)| (call.clone(), bit));
        facts.does.ask(&calls.collect());
        return facts;
    }
    facts.runs_on = of.runs_on.clone();
    facts.does.in_request = only(&of.does.in_request, is_left);
    if callee.own_context.is_some() {
        // But whoever calls it waits as long as it does.
        let waits = Op::InContext(ContextOp::Waits);
        facts.does.ask(&only(&of.does.ops, |op| *op == waits));
    } else {
        facts.does.ctx_ops = of.does.ctx_ops.clone();
    }
    facts
}

/// Whether code in `region` makes what a page shows, or may be called by such code. Only that hands on what it needs:
/// server code has to have it itself, and a handler or an `effect` is refused once it runs.
fn is_shown(region: Region) -> bool {
    matches!(
        region,
        Region::Callers | Region::Fixed(Context::Pure | Context::Initializer)
    )
}

/// The elements of `set` that `counts` says yes to, and those that only the caller can say.
pub(super) fn only<E: Ord + Clone>(set: &ElemSet<E>, counts: impl Fn(&E) -> bool) -> ElemSet<E> {
    let elems = set.iter().filter(|(elem, _)| match elem {
        Elem::Own(elem) => counts(elem),
        Elem::Slot(_) => true,
    });
    elems.map(|(elem, bit)| (elem.clone(), bit)).collect()
}
