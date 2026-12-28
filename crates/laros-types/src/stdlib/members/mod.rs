//! Core 5 standard library member signatures (`string`, `number`, `List`, `Map`, `Result`),
//! split into one concise module per type.

mod list;
mod map;
mod number;
mod result;
mod string;

use super::dsl::MemberSig;

/// All member slices for the core 5 types.
pub(super) const CORE_5_SLICES: &[&[MemberSig]] = &[
    string::STRING_MEMBERS,
    number::NUMBER_MEMBERS,
    list::LIST_MEMBERS,
    map::MAP_MEMBERS,
    result::RESULT_MEMBERS,
];

/// Cross-type foreign member aliases (JavaScript / Java / Rust habits) that express prose
/// guidance rather than a single direct member name (API reference → 1. Values: the built-in
/// types and their members).
pub(super) const GLOBAL_FOREIGN_GUIDANCE: &[(&str, &str, &str)] = &[
    ("string", "toString", "string interpolation `\"@{value}\"`"),
    ("number", "toString", "string interpolation `\"@{value}\"`"),
    ("List", "clone", "values are immutable in Laros"),
    ("Map", "clone", "values are immutable in Laros"),
    ("Result", "clone", "values are immutable in Laros"),
];
