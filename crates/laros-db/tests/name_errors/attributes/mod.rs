//! What stands behind an `@`, and in front of what (Language specification → Attributes).
//!
//! - `each_attribute.rs`: every attribute with its arguments and its places, as the document's tables have them.
//! - `places.rs`: each one in every place that it goes on, and in all the others.
//! - `half_typed.rs`: one in front of a declaration that isn't finished, or of nothing at all.
//! - `arguments.rs`: arguments that are missing, too many, unknown or without their name.
//! - `names.rs`: the types, tags and lints that an argument names.
//! - `later_ones.rs`: the three that aren't in this version yet.

mod arguments;
mod each_attribute;
mod half_typed;
mod later_ones;
mod names;
mod places;
