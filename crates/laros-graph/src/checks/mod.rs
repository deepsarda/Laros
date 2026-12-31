//! What the rules refuse: a file for each group of them. `places` asks what the code of one body needs (The graph →
//! Errors: one check), and the others hold what a function promises against what its code does, like who may call what.

mod doing;
mod fails;
mod knowing;
mod places;
mod providers;
mod writes;

use std::fmt;

use laros_base::ItemKey;
use laros_diagnostics::Diagnostic;
use laros_types::DeclDb;

use crate::chain::Known;
use crate::facts::CodeOf;

pub use fails::{passes_a_failure_on, unhandled_failures, waits_for_its_calls};
pub use knowing::{clauses_behind_identity, known_through_calls};
pub use places::place_errors;
pub use providers::{NeedOfACall, limits_without_an_address, needs_of_calls, uncovered};

/// What the checks read of the app.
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

/// What the declaration `item` breaks of these rules.
#[must_use]
pub fn broken_promises(
    db: &dyn DeclDb,
    item: &ItemKey,
    code_of: &dyn Fn(&ItemKey) -> CodeOf,
    known: &dyn Fn(&ItemKey) -> Known,
) -> Vec<Diagnostic> {
    let app = App { db, code_of, known };
    writes::change_in_a_read(&app, item).into_iter().collect()
}
