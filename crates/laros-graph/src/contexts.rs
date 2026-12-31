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

/// What code may ask the visitor, as a browser only does right after a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AskRule {
    None,
    /// What the function of an action may, since a click can run it: `push.subscribe()`.
    InARun,
    /// What the click itself may too: `prompt.show()`.
    InAClick,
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
    pub asks: AskRule,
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
            ContextOp::Asks => self.asks != AskRule::None,
            ContextOp::ShowPrompt => self.asks == AskRule::InAClick,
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
#[rustfmt::skip]
pub static CONTEXTS: [ContextRule; 9] = {
    use StartRule::{Reads, ReadsAndRuns, ReadsAndWrites, WorkerGets};
    use AskRule::{InAClick, InARun};
    const NONE: StartRule = StartRule::None;
    const NEVER: AskRule = AskRule::None;
    const fn row(state: bool, starts: StartRule, dom: bool, waits: bool, asks: AskRule, places: PlaceSet) -> ContextRule {
        ContextRule { state, starts, dom, waits, asks, places }
    }
    [
        //  state  starts          dom    waits  asks      places
        row(false, NONE,           false, false, NEVER,    PlaceSet::ALL),    // Pure
        row(false, Reads,          false, false, NEVER,    PlaceSet::ALL),    // Initializer
        row(true,  ReadsAndRuns,   true,  false, InAClick, PlaceSet::PAGE),   // Handler
        row(false, NONE,           true,  false, NEVER,    PlaceSet::PAGE),   // Effect
        row(false, NONE,           false, false, NEVER,    PlaceSet::ALL),    // Foreign
        row(false, ReadsAndWrites, false, true,  NEVER,    PlaceSet::SERVER), // Server
        row(false, ReadsAndWrites, false, true,  NEVER,    PlaceSet::NONE),   // Test
        row(false, ReadsAndWrites, true,  true,  InARun,   PlaceSet::PAGE),   // Task
        row(false, WorkerGets,     false, true,  NEVER,    PlaceSet::WORKER), // Worker
    ]
};
