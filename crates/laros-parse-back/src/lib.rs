//! The parse-back check (Compiler → The parse-back check): does a browser's HTML parser build
//! the tree that a body's markup writes?
//!
//! The answer is html5ever's own parse, never a list of which element may stand where:
//!
//! 1. [`markup_shape`] reads a body's markup and keeps only what can change a parse.
//! 2. Each template is printed as HTML, with a number on everything that's printed.
//! 3. [`html`] parses that text, and tells where each number lands.
//! 4. [`misfits`] compares: what lands somewhere else than it's written is a [`Misfit`], blamed
//!    on the element that made the parser do it.
//!
//! What a value inserts (text, markup or HTML that's shown as it is) is the type checker's to
//! say, so it's handed in, as an [`Inserted`] for each expression.

mod ancestry;
mod build;
mod compare;
pub mod html;
mod misfits;
mod names;
mod print;
mod shape;

pub use build::{Inserted, markup_shape};
pub use compare::MisfitKind;
pub use misfits::{MAX_MISFITS, Misfit, misfits};
pub use names::NameClass;
pub use shape::{
    BranchKind, MarkupShape, Origin, Placeholder, ShapeId, ShapeKind, ShapeNode, ShapeOrigins,
};
