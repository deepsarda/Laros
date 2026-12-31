//! How a call can fail for reasons of the platform (Compiler → 13. The fact engine → `fails`: what can reach a caller's
//! `Failed`).

use laros_hir::Runs;
use laros_types::DeclDb;

use crate::body_graph::Callee;
use crate::contexts::Context;

use super::seeds::{is_exposed, runs_elsewhere};
use super::{Failure, GiveUpKind};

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

/// How a call of `callee` from code in the context `from` can fail by itself. What a function of the project hands on
/// comes with its summary.
///
/// Some calls can fail, and nobody says so yet: one that's given a lambda with a `?` in it, one of a function whose
/// provider can't answer, `.orUnavailable`, and one into a worker that didn't start.
pub(super) fn fails_by_itself(
    db: &dyn DeclDb,
    callee: &Callee,
    from: Option<Context>,
) -> &'static [Failure] {
    match callee {
        Callee::Item(item) if is_exposed(db, item) && runs_elsewhere(db, item, from) => {
            FROM_A_BROWSER
        }
        // Whether the request around it saves something is for its caller to know, so it counts as a write.
        Callee::Api(key) if Runs::of(key).is_some_and(Runs::calls_a_service) => OF_A_WRITE,
        Callee::Item(_)
        | Callee::Api(_)
        | Callee::BuiltIn(_)
        | Callee::Inner(_)
        | Callee::Imported(_)
        | Callee::Package(_)
        | Callee::OfStore(..)
        | Callee::Param(_)
        | Callee::Method { .. }
        | Callee::Held
        | Callee::Unknown => &[],
    }
}
