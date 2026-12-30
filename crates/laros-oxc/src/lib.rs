//! The one crate that names Oxc, the parser of JavaScript and TypeScript (AGENTS.md, rule 5 of the invariants). What
//! goes in is a text and what comes out is data of our own, so a new version of Oxc changes nothing outside.
//!
//! [`read_typescript`] reads what a TypeScript file exports, with the types it writes, and [`mistake_in_pattern`]
//! what's wrong with the pattern of a `regex("…")`.

pub mod js;
mod pattern;
mod roomy;
mod typescript;

use laros_workspace_features as _;

pub use pattern::{PatternMistake, mistake_in_pattern};
pub use typescript::{Broken, TsFile, read_typescript};
