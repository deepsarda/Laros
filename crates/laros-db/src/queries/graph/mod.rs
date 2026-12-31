//! The queries of the graph (Compiler → 13. The fact engine → Queries, and what an edit rebuilds). Each one collects what
//! a function of `laros-graph` needs, and calls it.

pub mod body;
pub mod routes;

// No query calls it yet. The first one takes this line out.
use laros_graph as _;
