//! What each context allows, as data (Compiler → 13. The fact engine → The contexts table, and the context check;
//! Language specification → Effects and contexts → Contexts).

use laros_hir::{ContextOp, PlaceSet};

/// When a piece of code runs, which decides what it may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Context {
    /// Code that only works something out: the lambda of a `filter`, and code inside markup.
    Pure,
    /// What makes a live value, a `derived` or a `source`.
    Initializer,
    Handler,
    /// An `effect`, a `mount` or a `cleanup`.
    Effect,
    /// A function that a package calls, where no handler handed it over.
    Foreign,
    Server,
    Test,
    /// The function that an action or a form runs in the browser.
    Task,
    Worker,
}

/// Which calls code may start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StartRule {
    None,
    Reads,
    /// Reads, and runs of actions and forms, but no write called directly.
    ReadsAndRuns,
    ReadsAndWrites,
    /// Reads that a worker makes itself, like `http.browser.get`, but no function of a server.
    WorkerGets,
}

/// What one context allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContextRule {
    pub state: bool,
    pub starts: StartRule,
    /// Whether it may use the browser's objects.
    pub dom: bool,
    /// Whether it may wait on a line.
    pub waits: bool,
    /// Where its code runs. Which of several is decided elsewhere: that of render code by the plan, and that of a
    /// `Foreign` one by its library. A test runs in none of them.
    pub places: PlaceSet,
}

impl ContextRule {
    #[must_use]
    pub fn allows(&self, op: ContextOp) -> bool {
        match op {
            ContextOp::State => self.state,
            ContextOp::StartRead => self.starts != StartRule::None,
            ContextOp::StartRun => {
                matches!(
                    self.starts,
                    StartRule::ReadsAndRuns | StartRule::ReadsAndWrites
                )
            }
            ContextOp::CallWrite => self.starts == StartRule::ReadsAndWrites,
            ContextOp::Waits => self.waits,
            ContextOp::Dom => self.dom,
        }
    }
}

impl Context {
    #[must_use]
    pub fn rule(self) -> &'static ContextRule {
        &CONTEXTS[self as usize]
    }
}

/// One row for each context, in the order of [`Context`].
///
/// Only the browser's objects rule a server out of `Foreign`, by the place they need. So its row allows them.
#[rustfmt::skip]
pub static CONTEXTS: [ContextRule; 9] = {
    use StartRule::{Reads, ReadsAndRuns, ReadsAndWrites, WorkerGets};
    const NONE: StartRule = StartRule::None;
    const SERVER_OR_PAGE: PlaceSet = PlaceSet::SERVER.or(PlaceSet::PAGE);
    const fn row(state: bool, starts: StartRule, dom: bool, waits: bool, places: PlaceSet) -> ContextRule {
        ContextRule { state, starts, dom, waits, places }
    }
    [
        //  state  starts          dom    waits  places
        row(false, NONE,           false, false, PlaceSet::ALL),    // Pure
        row(false, Reads,          false, false, PlaceSet::ALL),    // Initializer
        row(true,  ReadsAndRuns,   true,  false, PlaceSet::PAGE),   // Handler
        row(false, NONE,           true,  false, PlaceSet::PAGE),   // Effect
        row(false, NONE,           true,  false, SERVER_OR_PAGE),   // Foreign
        row(false, ReadsAndWrites, false, true,  PlaceSet::SERVER), // Server
        row(false, ReadsAndWrites, false, true,  PlaceSet::NONE),   // Test
        row(false, ReadsAndWrites, true,  true,  PlaceSet::PAGE),   // Task
        row(false, WorkerGets,     false, true,  PlaceSet::WORKER), // Worker
    ]
};
