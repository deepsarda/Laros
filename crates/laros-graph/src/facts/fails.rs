//! How a call can fail for reasons of the platform (Compiler → 13. The fact engine → `fails`: what can reach a caller's
//! `Failed`).

use laros_hir::Runs;
use laros_types::{DeclDb, Ty, as_result_ty};

use crate::body_graph::{Callee, Node};
use crate::contexts::Context;

use super::seeds::{is_exposed, runs_elsewhere};
use super::{Elem, ElemSet, Failure, GiveUpKind};

pub(super) const OF_A_READ: &[Failure] = &[
    Failure::GaveUp(GiveUpKind::Timeout),
    Failure::GaveUp(GiveUpKind::Unavailable),
    Failure::Bug,
];

/// If the connection breaks, nobody knows whether the change was made.
pub(super) const OF_A_WRITE: &[Failure] = &[
    Failure::GaveUp(GiveUpKind::Timeout),
    Failure::GaveUp(GiveUpKind::Unavailable),
    Failure::GaveUp(GiveUpKind::Unknown),
    Failure::Bug,
];

/// Those that each call of a server from a browser has. A visitor who's turned away, a write and a stream have others
/// too, which nothing asks about yet.
const FROM_A_BROWSER: &[Failure] = &[
    Failure::Invalid,
    Failure::GaveUp(GiveUpKind::Timeout),
    Failure::GaveUp(GiveUpKind::Unavailable),
    Failure::Bug,
];

/// A failure that a call may have, and that nobody knows more about. No error comes from it, and none that says that the
/// call can't fail.
pub(super) fn unknown() -> ElemSet<Failure> {
    ElemSet::of(Failure::Bug).through_unknown()
}

/// How the call `node` of `callee` can fail by itself, from code in the context `from`. What a function of the project
/// hands on comes with its summary.
pub(super) fn fails_by_itself(
    db: &dyn DeclDb,
    callee: &Callee,
    node: &Node,
    from: Option<Context>,
) -> ElemSet<Failure> {
    let known: Option<&[Failure]> = match callee {
        Callee::Item(item) if runs_elsewhere(db, item, from) => {
            is_exposed(db, item).then_some(FROM_A_BROWSER)
        }
        Callee::Item(_) | Callee::Inner(_) | Callee::OfStore(..) => Some(&[]),
        // Whether the request around it saves something is for its caller to know, so it counts as a write.
        Callee::Api(key) if Runs::of(key).is_some_and(Runs::calls_a_service) => Some(OF_A_WRITE),
        Callee::Api(_)
        | Callee::BuiltIn(_)
        | Callee::Imported(_)
        | Callee::Package(_)
        | Callee::Param(_)
        | Callee::Method { .. }
        | Callee::Held => {
            (!node.may_fail && !node.ty.as_ref().is_some_and(hides_a_failure)).then_some(&[][..])
        }
        Callee::Unknown => None,
    };
    known.map_or_else(unknown, |known| {
        known.iter().map(|&it| (Elem::Own(it), false)).collect()
    })
}

/// Whether a value of the type `ty` says that something else can go wrong: a `Result<T, never>`, whose error isn't the
/// code's to look at, and the `never` of `todo()`, where the code isn't written yet.
fn hides_a_failure(ty: &Ty) -> bool {
    *ty == Ty::Never || as_result_ty(ty).is_some_and(|(_, error)| *error == Ty::Never)
}
