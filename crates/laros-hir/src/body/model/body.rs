//! The body itself: its arenas, the functions and lambdas inside it, and what lowering found wrong in it.

use laros_base::{Arena, Name};
use laros_diagnostics::{Anchor, BodyNode, BodyRef, Diagnostic, Message};

use super::{
    AttrArgs, Block, BlockId, BlockRole, BodySourceMap, ClauseTypes, Element, Expr, ExprId, Local,
    LocalId, LocalOrigin, Pat, SignatureEntries, SignatureTypes, Stmt, StmtId, StyleRef, TypeRef,
    TypeRefId,
};

/// Whether an inner body is a nested named `function` or a lambda expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InnerBodyOrigin {
    NestedFunction { is_void: bool },
    Lambda,
}

/// A nested function or lambda inside a [`Body`] (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InnerBody {
    pub name: Option<Name>,
    pub local: Option<LocalId>,
    pub origin: InnerBodyOrigin,
    pub type_params: Vec<Name>,
    /// Its parameters, in written order, a [lost one](LocalOrigin::LostParam) at its place.
    pub params: Vec<(LocalId, TypeRefId)>,
    pub return_type: Option<TypeRefId>,
    /// A nested function's clauses, like its `where`. A lambda has none.
    pub clauses: Vec<ClauseTypes>,
    /// A nested function's own attributes. A lambda has none.
    pub attr_args: Vec<AttrArgs>,
    /// The default of each of a nested function's parameters that has one, with the
    /// parameter's local.
    pub param_defaults: Vec<(LocalId, ExprId)>,
    pub block: BlockId,
}

/// A diagnostic body lowering found, at a node of the body: an arm that gives no value in a `match` used as one
/// (`S094`).
/// It's position-free and doesn't know its body: the db anchors it there with
/// [`Self::in_body`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BodyDiagnostic {
    pub message: Message,
    pub node: BodyNode,
}

impl BodyDiagnostic {
    /// This diagnostic, anchored at its node of `body`.
    #[must_use]
    pub fn in_body(&self, body: &BodyRef) -> Diagnostic {
        let anchor = Anchor::Body {
            body: body.clone(),
            node: self.node,
        };
        Diagnostic::new(self.message.clone(), anchor)
    }
}

/// Complete, position-free HIR for one declaration's body (or signature body).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Body {
    pub exprs: Arena<Expr>,
    pub pats: Arena<Pat>,
    pub stmts: Arena<Stmt>,
    pub types: Arena<TypeRef>,
    pub blocks: Arena<Block>,
    pub elements: Arena<Element>,
    pub locals: Arena<Local>,
    pub inner: Arena<InnerBody>,
    pub styles: Arena<StyleRef>,
    /// The declaration's parameters, each a local, in written order: in its block body and in
    /// its signature body alike, a [lost one](LocalOrigin::LostParam) at its place. Their types
    /// are written in the signature, so they're lowered once, into the signature body: the nth
    /// parameter's type is that body's [`SignatureTypes::params`]`[n]`.
    pub params: Vec<LocalId>,
    /// A record's or a collection's fields, each a local of its signature body, in written
    /// order; their types are its [`SignatureTypes::fields`].
    pub fields: Vec<LocalId>,
    pub type_params: Vec<Name>,
    /// Names written in the declaration's head, or in the head or among the functions of the
    /// `interface` or `impl` it's in, to be declared where the grammar has no place for them,
    /// like the `T` of `interface Box<T>`. The syntax error there is the only one: a use of such
    /// a name that's found nowhere else is `Unknown`, with no error of its own. A missing one
    /// is a type parameter lost to an error in the list itself.
    pub refused_names: Vec<Name>,
    pub root: BlockId,
    /// The assignments that are each all that a lambda without braces does, `() => open = true`: no
    /// variable can be made there.
    pub all_that_a_lambda_does: Vec<StmtId>,
    /// The code a signature body holds; empty in a block body.
    pub signature_entries: SignatureEntries,
    /// The types a signature body holds; empty in a block body.
    pub signature_types: SignatureTypes,
    pub diagnostics: Vec<BodyDiagnostic>,
}

impl Body {
    /// An empty [`Body`] and [`BodySourceMap`] pair, for a queried item that no longer exists.
    #[must_use]
    pub fn empty_pair() -> (Self, BodySourceMap) {
        let mut body = Self::unfinished();
        body.root = body.blocks.alloc(Block {
            stmts: Vec::new(),
            role: BlockRole::Unused,
        });
        (body, BodySourceMap::default())
    }

    /// The names that this body declares in its own scopes: parameters, variables, functions and type
    /// parameters, however deep. A field is none, since it's found through its type.
    pub fn names_in_scopes(&self) -> impl Iterator<Item = &Name> {
        let locals = self.locals.iter().map(|(_, local)| local);
        let of_functions = self.inner.iter().flat_map(|(_, inner)| &inner.type_params);
        locals
            .filter(|local| !matches!(local.origin, LocalOrigin::Field))
            .map(|local| &local.name)
            .chain(&self.type_params)
            .chain(of_functions)
    }

    /// A body with nothing in it yet, for lowering to fill. Its root block is allocated after what
    /// stands in it, so until lowering sets [`Self::root`], that names no block.
    pub(in crate::body) fn unfinished() -> Self {
        Self {
            exprs: Arena::new(),
            pats: Arena::new(),
            stmts: Arena::new(),
            types: Arena::new(),
            blocks: Arena::new(),
            elements: Arena::new(),
            locals: Arena::new(),
            inner: Arena::new(),
            styles: Arena::new(),
            params: Vec::new(),
            fields: Vec::new(),
            type_params: Vec::new(),
            refused_names: Vec::new(),
            root: BlockId::from_raw(u32::MAX),
            all_that_a_lambda_does: Vec::new(),
            signature_entries: SignatureEntries::default(),
            signature_types: SignatureTypes::default(),
            diagnostics: Vec::new(),
        }
    }
}
