//! Who calls whom: what each declaration needs to know about others before its own facts can be worked out (Compiler →
//! 13. The fact engine → Call groups).

mod constants;
mod groups;
mod solve;
mod steps;

use std::collections::BTreeSet;
use std::sync::Arc;

use laros_base::ItemKey;

pub use constants::needs_itself;
pub use groups::{CallGroup, CallGroups};
pub use solve::solve_ring;
pub use steps::{How, Step, steps};

/// The declarations whose code runs, or may run, when code with these `steps` does, sorted by their keys.
#[must_use]
pub fn callees(steps: Vec<Step>) -> Arc<[ItemKey]> {
    let named: BTreeSet<ItemKey> = steps.into_iter().map(|step| step.to).collect();
    named.into_iter().collect()
}
