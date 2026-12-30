//! Which functions a built-in is handed and only keeps ([`StdId::keeps`]). The one reading of
//! it, for name resolution, where a kept function isn't run by the call, and for the
//! kind of the body it has (Language specification → Expressions → Calls, rules 6 and 7).

use std::collections::BTreeMap;

use laros_base::Name;

use crate::body::{Body, CallArg, Expr, ExprId, InnerBodyId, LocalId};
use crate::std_lib::{KeptAs, KeptParam, StdId, is_keeping_method};

use super::{BodyResolution, Resolution};

/// The parameters whose functions a call of `callee` only keeps. `callee` is resolved.
pub(super) fn kept_params(
    body: &Body,
    resolution: &BodyResolution,
    callee: ExprId,
) -> &'static [KeptParam] {
    if let Expr::Field { name, .. } = &body.exprs[callee] {
        if !is_keeping_method(name.as_str()) {
            return &[];
        }
        let built_in = built_in_before(body, resolution, callee, name);
        built_in.map_or(&[], |id| id.keeps().of_method(name.as_str()))
    } else {
        std_name(resolution, callee).map_or(&[], |id| id.keeps().params)
    }
}

/// Each of the arguments `args`, with how it's kept by a call that keeps `params`. The place of one without a name is
/// that among those without one.
pub(super) fn kept_args<'a>(
    params: &'a [KeptParam],
    args: &'a [CallArg],
) -> impl Iterator<Item = (&'a CallArg, Option<KeptAs>)> {
    let mut place = 0;
    args.iter().map(move |arg| {
        let name = arg.name.as_ref().map(Name::as_str);
        let param = params.iter().find(|param| param.takes(place, name));
        place += usize::from(name.is_none());
        (arg, param.map(|param| param.kept_as))
    })
}

/// The inner bodies a built-in keeps, each with how: every lambda written as such an argument,
/// and every function of the body named as a task. A task is "a lambda written there, or the
/// name of a function declared in the same body or at a file's top level", and one at the top
/// level is no inner body. A function named as anything else has the kind of the body it's
/// declared in, so it isn't here.
pub(crate) fn kept_bodies(
    body: &Body,
    resolution: &BodyResolution,
) -> BTreeMap<InnerBodyId, KeptAs> {
    let functions: BTreeMap<LocalId, InnerBodyId> = body
        .inner
        .iter()
        .filter_map(|(id, inner)| Some((inner.local?, id)))
        .collect();
    let mut kept = BTreeMap::new();
    for (_, expr) in body.exprs.iter() {
        let Expr::Call { callee, args, .. } = expr else {
            continue;
        };
        let params = kept_params(body, resolution, *callee);
        for (arg, how) in kept_args(params, args) {
            let Some(how) = how else {
                continue;
            };
            let function = if let Expr::Lambda(lambda) = &body.exprs[arg.value] {
                Some(*lambda)
            } else if how == KeptAs::Task
                && let Some(Resolution::Local(local)) = resolution.expr_resolutions.get(arg.value)
            {
                functions.get(local).copied()
            } else {
                None
            };
            kept.extend(function.map(|function| (function, how)));
        }
    }
    kept
}

/// The built-in whose call gave the value that `callee`, the method `method`, is called on:
/// `formFor` of `formFor(send).optimistic(…)`, and of a second `.optimistic(…)` after it.
fn built_in_before(
    body: &Body,
    resolution: &BodyResolution,
    mut callee: ExprId,
    method: &Name,
) -> Option<StdId> {
    while let Expr::Field { base, name, .. } = &body.exprs[callee] {
        let Expr::Call { callee: before, .. } = &body.exprs[*base] else {
            return None;
        };
        if name != method {
            return None;
        }
        callee = *before;
    }
    std_name(resolution, callee)
}

/// The standard library's name that `expr` is, when it's one.
fn std_name(resolution: &BodyResolution, expr: ExprId) -> Option<StdId> {
    if let Some(Resolution::Std(id)) = resolution.expr_resolutions.get(expr) {
        Some(*id)
    } else {
        None
    }
}
