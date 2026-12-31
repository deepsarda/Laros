//! What makes the code of a part go to the browser, wherever the part is shown (The graph → Does its code ship?, rule 2).

use laros_hir::{AttrPrefix, Body, ElementId, Expr, Stmt};

/// A server never runs the code that one of these stands for. State that the part shows is another reason, and stands in
/// its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OwnReason {
    /// `on:click=…`
    Handler,
    /// `ref=…`
    Ref,
    Mount,
    Effect,
    /// An `after`, `every` or `everyFrame` that starts with the component.
    Timer,
}

/// Those of the part that `element` is.
pub(super) fn of_element(body: &Body, element: ElementId) -> Vec<OwnReason> {
    let attrs = body.elements[element].attrs.iter();
    let reasons = attrs.filter_map(|attr| match attr.prefix {
        AttrPrefix::On => Some(OwnReason::Handler),
        AttrPrefix::Plain if attr.name.as_str() == "ref" => Some(OwnReason::Ref),
        AttrPrefix::Plain | AttrPrefix::Class | AttrPrefix::Style => None,
    });
    each_once(reasons)
}

/// Those of the root of a component, a page, a layout or a store.
pub(super) fn of_block(body: &Body) -> Vec<OwnReason> {
    let is_timer = |value| {
        let mut values = body.values_of(value).into_iter();
        values.any(|it| matches!(body.exprs[it], Expr::Timer { .. }))
    };
    let stmts = body.blocks[body.root].stmts.iter();
    let reasons = stmts.filter_map(|&stmt| {
        let stmt = &body.stmts[stmt];
        if matches!(stmt, Stmt::Mount { .. }) {
            Some(OwnReason::Mount)
        } else if matches!(stmt, Stmt::Effect { .. }) {
            Some(OwnReason::Effect)
        } else if let &(Stmt::Expr(value)
        | Stmt::Value {
            init: Some(value), ..
        }) = stmt
            && is_timer(value)
        {
            Some(OwnReason::Timer)
        } else {
            None
        }
    });
    each_once(reasons)
}

fn each_once(reasons: impl Iterator<Item = OwnReason>) -> Vec<OwnReason> {
    let mut reasons: Vec<OwnReason> = reasons.collect();
    reasons.sort_unstable();
    reasons.dedup();
    reasons
}
