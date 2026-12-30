//! Hand-written typed views over the generated ones, in the manner of rust-analyzer's
//! `node_ext`: what a node's tokens mean, read once here, so later stages match on typed
//! enums instead of re-reading tokens.

mod clause;
mod decl;
mod if_chain;
mod import;
mod literal;
mod markup;
mod name_type;
mod ops;
mod string;

pub use clause::ClauseKeyword;
pub use decl::gets_a_clause;
pub(crate) use if_chain::MissingElses;
pub use literal::{LiteralKind, LiteralToken};
pub use markup::{AttrPrefix, TextPiece, TimerKind};
pub use ops::{AssignOp, BinOp, PrefixOp, ValueModifier};
pub use string::{MultilineStringError, StringPart, StringValue};
