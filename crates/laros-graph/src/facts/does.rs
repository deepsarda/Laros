//! What code does, and how it can fail (Compiler → 13. The fact engine → Does).

use laros_hir::ContextOp;
use laros_types::TypeDefId;

use super::key::DataRef;

/// One thing that code does beside giving a value.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Op {
    Read(DataRef),
    Write(DataRef),
    Session(SessionOp),
    /// Sets the cookie of this type.
    Cookie(TypeDefId),
    /// What only a context asks about. A caller doesn't take it from a function whose own context has allowed it.
    InContext(ContextOp),
    /// Reaches something outside of the app that nobody named: a log, or a package that isn't a destination. Every
    /// context allows it.
    Outside,
    AsOwner,
    IdempotencyKey,
    RateLimit,
    Reports(TypeDefId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SessionOp {
    Start,
    Update,
    Clear,
}

/// What a `<Boundary>` can catch.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Raised {
    /// An error of this union.
    App(TypeDefId),
    /// A failure of the platform.
    Platform,
}

/// A failure of the platform that a call can hand its caller, by the cases of the library's `Failure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Failure {
    Invalid,
    Denied(DenialKind),
    GaveUp(GiveUpKind),
    Bug,
}

/// The cases of the library's `Denial`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DenialKind {
    Unauthenticated,
    Forbidden,
    Redirect,
    Limited,
}

/// The cases of the library's `GiveUp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GiveUpKind {
    Timeout,
    Unavailable,
    Unknown,
    CutOff,
}
