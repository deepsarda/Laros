//! What the graph knows of a node, and of a body as its caller sees it (Compiler → 13. The fact engine → Fact values,
//! as data).
//!
//! Each fact is a set that only grows: joining two never takes anything out, so the order in which the engine reaches
//! the nodes changes nothing.

mod key;
mod set;

pub use key::{BrowserInput, ConstValue, DataRef, Input, StateRef, TagRef, Term, TermRoot};
pub use set::{Elem, ElemSet, Slot};
