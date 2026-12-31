//! The queries of the graph (Compiler → 13. The fact engine → Queries, and what an edit rebuilds). Each one collects what
//! a function of `laros-graph` needs, and calls it.

pub mod body;
pub mod calls;
pub mod checks;
pub mod facts;
pub mod placed;
pub mod providers;
pub mod routes;
pub mod signed_out;
pub mod skeleton;
mod slots;
pub mod summary;
