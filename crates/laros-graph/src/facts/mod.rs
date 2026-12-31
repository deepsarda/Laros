//! What the graph knows of a node, and of a body as its caller sees it (Compiler → 13. The fact engine → Fact values,
//! as data).
//!
//! Each fact is a set that only grows: joining two never takes anything out, so the order in which the engine reaches
//! the nodes changes nothing.

mod context_check;
mod does;
mod effects;
mod fails;
mod inputs;
mod key;
mod knows;
mod seeds;
mod set;
mod site;
mod told;
mod travel;
mod written;

use laros_base::{ItemKey, Name};
use laros_hir::Place;
use laros_types::TypeDefId;

pub use context_check::{GraphCase, GraphError, context_errors};
pub use does::{DenialKind, Failure, GiveUpKind, Op, Raised, SessionOp};
pub use key::{BrowserInput, ConstValue, DataRef, Input, StateRef, TagRef, Term, TermRoot};
pub use knows::reads_a_cookie;
pub(crate) use knows::{Clauses, come_with, def_of};
pub use seeds::{ItemFacts, facts_of};
pub(crate) use seeds::{is_exposed, runs_elsewhere, tied_to};
pub use set::{Elem, ElemSet, Slot};
pub use site::Site;
pub use told::{CodeOf, told};
pub(crate) use told::{called_in, called_on, step};
pub(crate) use travel::handed_on;
pub use travel::{Travels, travel};
pub use written::Written;
pub(crate) use written::{Marks, is_of_db};

/// Everything that's known of one node, or of one body.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Facts {
    pub key: Key,
    pub runs_on: ElemSet<Exclusion>,
    pub does: Does,
    pub needs: ElemSet<Need>,
    pub knows: ElemSet<Knowing>,
    /// The nodes of the reads that it waits for. Only inside one body.
    pub awaited: ElemSet<u32>,
    /// What about its value nobody should see. Only inside one body.
    pub labels: ElemSet<Label>,
}

/// What a value depends on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key<E = Input> {
    /// What it's made of.
    pub direct: ElemSet<E>,
    /// What only the arguments of a read were made of: they say which answer it is, and the answer has its own key.
    pub via_arg: ElemSet<E>,
}

impl<E> Default for Key<E> {
    fn default() -> Self {
        Self {
            direct: ElemSet::default(),
            via_arg: ElemSet::default(),
        }
    }
}

/// What code does.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Does {
    pub ops: ElemSet<Op>,
    /// Those of `ops` that run inside the body's own request: not what a call over the network does, nor what an
    /// `after response` block does for whoever calls its function.
    pub in_request: ElemSet<Op>,
    /// Those that a context has to allow: of a node the one that it stands in, and of a body that of each caller.
    pub ctx_ops: ElemSet<Op>,
    pub raises: ElemSet<Raised>,
    pub fails: ElemSet<Failure>,
}

/// A place where code can't run, and why. Code runs where nothing that it calls excludes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Exclusion {
    pub place: Place,
    pub because: RunsOnSeed,
}

/// What ties code to some of the places.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RunsOnSeed {
    ServerFile,
    DbCall,
    /// A variable that only a server has, by its name.
    SecretEnv(Name),
    NodeImport,
    Http,
    ClientFile,
    WorkerFile,
    Dom,
    HttpBrowser,
    /// A value or a function of a store, which only a page has.
    Store,
    /// A function of the library, by its name.
    Api(Name),
    /// What a package exports.
    Package(ItemKey),
    Analytics,
}

/// What the code around has to give.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Need {
    /// A provider that can turn a visitor away.
    Provider(TypeDefId),
    Store(TypeDefId),
}

/// How code learns who the visitor is.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Knowing {
    /// From this value, which says who is signed in.
    Identity(TypeDefId),
    /// From a cookie that this provider reads.
    CookieVia(TypeDefId),
    /// From the session.
    Session,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Label {
    Pii,
    /// A `@masked` variable, by its name.
    Masked(Name),
    /// A value of a type parameter, which may stand for a type with a label.
    TypeParam,
}

impl Facts {
    /// The same for a caller that passes `arg(i)` as the parameter `i`.
    #[must_use]
    pub fn filled(&self, arg: &dyn Fn(u32) -> Term) -> Self {
        let mut facts = self.clone();
        for key in [&mut facts.key.direct, &mut facts.key.via_arg] {
            *key = key.map(|input| input.filled(arg));
        }
        for ops in [&mut facts.does.ops, &mut facts.does.in_request] {
            *ops = ops.map(|op| op.filled(arg));
        }
        facts
    }

    /// Adds what `other` holds to each fact, and says whether that changed anything.
    pub fn join(&mut self, other: &Self) -> bool {
        let Self {
            key,
            runs_on,
            does,
            needs,
            knows,
            awaited,
            labels,
        } = other;
        // A plain `|`, since each of them has to be joined.
        self.key.join(key)
            | self.runs_on.join(runs_on)
            | self.does.join(does)
            | self.needs.join(needs)
            | self.knows.join(knows)
            | self.awaited.join(awaited)
            | self.labels.join(labels)
    }
}

impl<E: Ord + Clone> Key<E> {
    /// See [`Facts::join`].
    pub fn join(&mut self, other: &Self) -> bool {
        let Self { direct, via_arg } = other;
        self.direct.join(direct) | self.via_arg.join(via_arg)
    }
}

impl Does {
    /// See [`Facts::join`].
    pub fn join(&mut self, other: &Self) -> bool {
        let Self {
            ops,
            in_request,
            ctx_ops,
            raises,
            fails,
        } = other;
        self.ops.join(ops)
            | self.in_request.join(in_request)
            | self.ctx_ops.join(ctx_ops)
            | self.raises.join(raises)
            | self.fails.join(fails)
    }

    /// Adds `ops`, which the code does itself and which its context has to allow.
    pub fn ask(&mut self, ops: &ElemSet<Op>) {
        self.ops.join(ops);
        self.in_request.join(ops);
        self.ctx_ops.join(ops);
    }
}
