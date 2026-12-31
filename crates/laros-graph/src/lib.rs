//! The graph: what each function reads, writes and needs, where each piece of code may run, what the parts of a page
//! are, and the plan of every page (Compiler → 13. The fact engine, 14. Keys and the route graph, 15. The page plan).
//! `docs/graph-plan.md` says in which order it's built.
//!
//! It holds plain functions over trees and facts, as `laros-types` does. The queries that call them are in `laros-db`,
//! in `queries/graph/`.
//!
//! Architectural invariants:
//! - Never depends on `laros-syntax` (CST firewall) or `salsa` (Rule 2).
//! - Nothing it gives back holds a position in the text. A node says where it comes from by an id of the tree.
//! - What comes in several is a sorted slice, and no order depends on an id's number.
//! - A check asks for a fact or a property, and never for the name of a component or a function.

pub mod body_graph;
pub mod calls;
pub mod chain;
pub mod checks;
pub mod contexts;
pub mod facts;
pub mod inputs;
pub mod links;
pub mod placed;
pub mod places;
pub mod print;
pub mod routes;
pub mod signed_out;
pub mod skeleton;
pub mod slots;
pub mod stale;
pub mod summary;
