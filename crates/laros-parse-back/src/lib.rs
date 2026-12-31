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
//! 5. [`fit_checks`] does the same where the markup of two bodies meets: a component in the
//!    elements around its tag, and what's written between its tags where it shows that.
//! 6. [`WrittenMarkup`] makes the errors: what doesn't fit, in the words of the reader's code.
//!
//! What a value shows (text, markup or HTML that's shown as it is) is the type checker's to say,
//! so it's handed in, as an [`Inserted`] for each expression. What the check needs of other bodies
//! it asks for through [`Bodies`].

mod ancestry;
mod build;
mod compare;
mod errors;
mod fits;
pub mod html;
mod layouts;
mod misfits;
mod names;
mod places;
mod print;
mod shape;

pub use ancestry::Around;
pub use build::{Inserted, markup_shape};
pub use compare::MisfitKind;
pub use errors::WrittenMarkup;
pub use fits::{Bodies, FitMisfit, Unfit, fit_checks, unfit_in};
pub use layouts::layout_fit;
pub use misfits::{MAX_MISFITS, Misfit, misfits};
pub use names::NameClass;
pub use shape::{
    BranchKind, Fill, FillTo, MarkupShape, Origin, Param, ShapeId, ShapeKind, ShapeNode,
    ShapeOrigins, TemplateId,
};
