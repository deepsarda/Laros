//! What each context allows, as data (Compiler → 13. The fact engine → The contexts table, and the context check).

/// Where a piece of code sits, which decides what it may do (Language specification → Effects and contexts →
/// Contexts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Context {
    Pure,
    Initializer,
    Handler,
    Effect,
    Foreign,
    Server,
    Test,
    Task,
    Worker,
}
