//! What the rules refuse: a file for each group of them. `places` asks what the code of one body needs (The graph →
//! Errors: one check), and the others hold what a function promises against what its code does, like who may call what.

mod clicks;
mod doing;
mod fails;
mod idle;
mod knowing;
mod places;
mod providers;
mod writes;
mod zones;

use std::collections::BTreeSet;
use std::fmt;

use laros_base::ItemKey;
use laros_diagnostics::{Diagnostic, Link, Message};
use laros_types::DeclDb;

use crate::body_graph::{BodyGraph, NodeId};
use crate::chain::Known;
use crate::facts::{CodeOf, Facts, GraphError, context_errors, step};

use fails::unhandled_failures;
pub use fails::{nothing_to_pass_on, passes_a_failure_on, waits_for_its_calls};
pub use idle::idle_calls;
pub use knowing::{clauses_behind_identity, known_through_calls};
pub use providers::{
    NeedOfACall, leave_out_tested, limits_without_an_address, needs_of_calls, uncovered,
};

/// The errors about the nodes of `body`, whose facts are `facts`. `waits` says whether each call in there is waited for.
#[must_use]
pub fn errors_of(
    db: &dyn DeclDb,
    body: &BodyGraph,
    facts: &[Facts],
    waits: bool,
) -> Vec<GraphError> {
    let mut errors = places::place_errors(db, body, facts);
    // Where code can't run at all, it doesn't matter what else is wrong with it there.
    let told: BTreeSet<u32> = errors.iter().map(|error| error.refused_at.index).collect();
    let mut others = context_errors(body, facts);
    if waits {
        others.extend(unhandled_failures(body, facts));
    }
    let others = others.into_iter();
    errors.extend(others.filter(|error| !told.contains(&error.refused_at.index)));
    errors
}

/// What the checks of a whole declaration read of the app.
pub struct App<'a> {
    pub db: &'a dyn DeclDb,
    pub code_of: &'a dyn Fn(&ItemKey) -> CodeOf,
    pub known: &'a dyn Fn(&ItemKey) -> Known,
}

impl fmt::Debug for App<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("App").finish_non_exhaustive()
    }
}

impl App<'_> {
    /// The error at the node `at`. `way` leads from there to the code that it's about, and each node on it has a line
    /// under the error, unless it's `at` alone.
    fn refused(&self, message: impl Into<Message>, at: &NodeId, way: Vec<NodeId>) -> Diagnostic {
        let steps = way.iter().rev().filter(|_| way.len() > 1);
        let steps: Vec<Link> = steps.map(|node| step(node, self.code_of)).collect();
        Diagnostic::new(message, step(at, self.code_of).at).with_chain(steps)
    }
}

/// What the declaration `item` breaks of these rules.
#[must_use]
pub fn broken_promises(
    db: &dyn DeclDb,
    item: &ItemKey,
    code_of: &dyn Fn(&ItemKey) -> CodeOf,
    known: &dyn Fn(&ItemKey) -> Known,
) -> Vec<Diagnostic> {
    let app = App { db, code_of, known };
    let mut errors = clicks::asked_without_a_click(&app, item);
    errors.extend(writes::change_in_a_read(&app, item));
    errors.extend(zones::zone_without_a_visitor(&app, item));
    errors
}
