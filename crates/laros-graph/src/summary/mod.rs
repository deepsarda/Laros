//! A body as its caller sees it, and what a call of it brings to the code around the call (Compiler → 13. The fact
//! engine → Summaries, and The carry rule: a summary across a call).

mod carry;
mod solve;

pub(crate) use carry::hands_on_needs;
pub use solve::{Solved, SolvedBody, own, solve};

use laros_base::Name;

use crate::contexts::Context;
use crate::facts::{Facts, Term};

/// What a caller has to know of a body. Nothing in it says where in the body something stands, so an edit in there that
/// changes none of this ends here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// What the body's place fixes. Without it, `facts.does.ctx_ops` has to be allowed where the call stands.
    pub own_context: Option<Context>,
    /// What all of its nodes read, do and need together.
    pub facts: Facts,
    /// The functions of a store, which other declarations call by their name.
    pub functions: Vec<(Name, Summary)>,
}

impl Summary {
    /// The summary for one call. Nobody knows yet which value stands for which parameter.
    fn filled(&self) -> Self {
        Self {
            own_context: self.own_context,
            facts: self.facts.filled(&|_| Term::any()),
            functions: Vec::new(),
        }
    }
}
