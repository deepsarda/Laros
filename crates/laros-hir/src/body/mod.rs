//! Position-free HIR `Body`, arenas, `BodySourceMap`, and CST-to-HIR lowering
//! (Compiler → 10. The front end → Bodies).
//!
//! Invariant: ZERO byte offsets, spans, or `SyntaxNodePtr`s appear in [`Body`].
//! All source pointers live exclusively in [`BodySourceMap`].

mod dump;
mod lower_config;
mod lower_control;
mod lower_expr;
mod lower_fn;
mod lower_markup;
mod lower_pat;
mod lower_shared;
mod lower_signature;
mod lower_stmt;
mod lower_string;
mod model;
mod ops;
mod owner;
pub(crate) mod visit;

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{Arena, Name};
use laros_syntax::{
    SyntaxKind, SyntaxNode, SyntaxNodePtr,
    ast::{self, AstNode},
};

pub(crate) use lower_shared::names_refused_in;
pub use lower_signature::{lower_signature_body, lower_signature_body_in};
pub use model::{
    AssignOp, Attr, AttrArgs, AttrPart, AttrPrefix, AttrValue, BinaryOp, Block, BlockId, BlockRole,
    Body, BodyDiagnostic, BodySourceMap, CallArg, ClauseTypes, ConstraintTypes, Element, ElementId,
    ElseBranch, EnvAttrArgs, Expr, ExprId, HeadEntry, InnerBody, InnerBodyId, InnerBodyOrigin,
    Local, LocalId, LocalOrigin, MarkupChild, MatchArm, MatchArmBody, MemberAttrArgs, MemberTypes,
    ParamsOf, Pat, PatId, Path, SignatureEntries, SignatureTypes, Stmt, StmtId, StrPart, StyleId,
    StyleRef, TimerKind, TypeRef, TypeRefId, UnaryOp, UnionAttrArgs, ValueKind,
};
pub use owner::BodyOwner;

/// Lowers a declaration into its position-free [`Body`] and [`BodySourceMap`]: its type
/// parameters, its parameters, and the code its kind holds. A parameter is a local here; its
/// type is written in the signature, so it's lowered only into the signature body
/// ([`lower_signature_body`]).
#[must_use]
pub fn lower_body(owner: &BodyOwner) -> (Body, BodySourceMap) {
    lower_body_in(owner, &[])
}

/// [`lower_body`], for a function of an `impl` or an `interface` that itself refuses names:
/// `refused_around` is [`ItemSourceMap::refused_around`](crate::ItemSourceMap::refused_around).
#[must_use]
pub fn lower_body_in(owner: &BodyOwner, refused_around: &[Name]) -> (Body, BodySourceMap) {
    let decl_node = owner.syntax();
    let mut ctx = LowerCtx::new();
    ctx.type_params = lower_shared::type_param_names(decl_node);
    ctx.refused_names = [refused_around, &names_refused_in(decl_node)].concat();
    let list = decl_node.children().find_map(ast::ParamList::cast);
    ctx.record_lost_params(ParamsOf::Declaration, list.as_ref());
    ctx.params = list
        .into_iter()
        .flat_map(|list| list.params())
        .map(|param| ctx.lower_param_local(&param))
        .collect();

    let root = match owner {
        BodyOwner::Function(decl) => {
            let role = if decl.returns_void() {
                BlockRole::Unused
            } else {
                BlockRole::Value
            };
            ctx.lower_child_block(decl.body(), role)
        }
        BodyOwner::Component(decl) => ctx.lower_child_block(decl.body(), BlockRole::Markup),
        BodyOwner::Page(decl) => ctx.lower_child_block(decl.body(), BlockRole::Markup),
        BodyOwner::Layout(decl) => ctx.lower_child_block(decl.body(), BlockRole::Markup),
        BodyOwner::Store(decl) => ctx.lower_child_block(decl.body(), BlockRole::Unused),
        BodyOwner::Test(decl) => ctx.lower_child_block(decl.body(), BlockRole::Unused),
        BodyOwner::Constant(decl) => {
            let mut stmts = Vec::new();
            if let Some(init) = decl.expr() {
                let expr = ctx.lower_expr(init.syntax(), BlockRole::Value);
                stmts.push(ctx.alloc_stmt(Stmt::Expr(expr), Some(init.syntax())));
            }
            ctx.alloc_block(stmts, BlockRole::Value)
        }
        BodyOwner::Config(decl) => {
            let stmts = ctx.lower_config_items(decl.syntax());
            ctx.alloc_block(stmts, BlockRole::Unused)
        }
        BodyOwner::Setup(setup) => {
            let stmts = ctx.lower_setup(setup);
            ctx.alloc_block(stmts, BlockRole::Unused)
        }
        BodyOwner::Declaration(_) => ctx.alloc_empty_block(BlockRole::Unused),
    };

    ctx.finish(root)
}

pub(super) struct LowerCtx {
    pub(super) exprs: Arena<Expr>,
    pub(super) pats: Arena<Pat>,
    pub(super) stmts: Arena<Stmt>,
    pub(super) types: Arena<TypeRef>,
    pub(super) blocks: Arena<Block>,
    pub(super) elements: Arena<Element>,
    pub(super) locals: Arena<Local>,
    pub(super) inner: Arena<InnerBody>,
    pub(super) styles: Arena<StyleRef>,
    pub(super) params: Vec<LocalId>,
    pub(super) fields: Vec<LocalId>,
    pub(super) type_params: Vec<Name>,
    pub(super) refused_names: Vec<Name>,
    pub(super) refused_params: BTreeMap<InnerBodyId, Vec<Name>>,
    pub(super) lost_params: BTreeMap<ParamsOf, Vec<usize>>,
    pub(super) valueless_types: BTreeSet<TypeRefId>,
    pub(super) corrected_values: BTreeSet<ExprId>,
    pub(super) signature_entries: SignatureEntries,
    pub(super) signature_types: SignatureTypes,
    pub(super) diagnostics: Vec<BodyDiagnostic>,
    pub(super) source_map: BodySourceMap,
    /// Whether what's being lowered stands in the content of a `<pre>` or a `<textarea>`, whose
    /// text is kept exactly as written (Language specification → Markup → Text → Whitespace in
    /// text, rule 4). So is that of every element written there: in another element, in the
    /// braces of an `@if`, an `@for`, an `@match` or an `@catch`, or in the code of an `@{ }`.
    pub(super) keeps_space: bool,
}

impl LowerCtx {
    pub(super) fn new() -> Self {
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
            refused_params: BTreeMap::new(),
            lost_params: BTreeMap::new(),
            valueless_types: BTreeSet::new(),
            corrected_values: BTreeSet::new(),
            signature_entries: SignatureEntries::default(),
            signature_types: SignatureTypes::default(),
            diagnostics: Vec::new(),
            source_map: BodySourceMap::default(),
            keeps_space: false,
        }
    }

    pub(super) fn finish(self, root: BlockId) -> (Body, BodySourceMap) {
        (
            Body {
                exprs: self.exprs,
                pats: self.pats,
                stmts: self.stmts,
                types: self.types,
                blocks: self.blocks,
                elements: self.elements,
                locals: self.locals,
                inner: self.inner,
                styles: self.styles,
                params: self.params,
                fields: self.fields,
                type_params: self.type_params,
                refused_names: self.refused_names,
                refused_params: self.refused_params,
                lost_params: self.lost_params,
                valueless_types: self.valueless_types,
                corrected_values: self.corrected_values,
                root,
                signature_entries: self.signature_entries,
                signature_types: self.signature_types,
                diagnostics: self.diagnostics,
            },
            self.source_map,
        )
    }

    pub(super) fn alloc_expr(&mut self, expr: Expr, node: Option<&SyntaxNode>) -> ExprId {
        let id = self.exprs.alloc(expr);
        if let Some(n) = node {
            self.source_map.record_expr(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_pat(&mut self, pat: Pat, node: Option<&SyntaxNode>) -> PatId {
        let id = self.pats.alloc(pat);
        if let Some(n) = node {
            self.source_map.pat_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_stmt(&mut self, stmt: Stmt, node: Option<&SyntaxNode>) -> StmtId {
        let id = self.stmts.alloc(stmt);
        if let Some(n) = node {
            self.source_map.stmt_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_type(&mut self, ty: TypeRef, node: Option<&SyntaxNode>) -> TypeRefId {
        let id = self.types.alloc(ty);
        if let Some(n) = node {
            self.source_map.type_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_local(&mut self, local: Local, node: Option<&SyntaxNode>) -> LocalId {
        let id = self.locals.alloc(local);
        if let Some(n) = node {
            self.source_map.local_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_empty_block(&mut self, role: BlockRole) -> BlockId {
        self.blocks.alloc(Block {
            stmts: Vec::new(),
            role,
        })
    }

    pub(super) fn alloc_block(&mut self, stmts: Vec<StmtId>, role: BlockRole) -> BlockId {
        self.blocks.alloc(Block { stmts, role })
    }

    /// A setup statement: `target = value` (or `+=` and the rest), or one value.
    fn lower_setup(&mut self, setup: &ast::SetupStmt) -> Vec<StmtId> {
        let mut exprs = setup.exprs();
        let (first, second) = (exprs.next(), exprs.next());
        let stmt = match (setup.assign_op().map(ops::assign_op), first, second) {
            (Some(op), Some(target), Some(value)) => {
                let target = self.lower_expr(target.syntax(), BlockRole::Value);
                let value = self.lower_expr(value.syntax(), BlockRole::Value);
                Stmt::Assign { target, op, value }
            }
            (_, Some(first), _) => Stmt::Expr(self.lower_expr(first.syntax(), BlockRole::Unused)),
            (_, None, _) => return Vec::new(),
        };
        vec![self.alloc_stmt(stmt, Some(setup.syntax()))]
    }
}

pub(super) fn is_expr_node(kind: SyntaxKind) -> bool {
    ast::Expr::can_cast(kind)
}

pub(super) fn is_pat_node(kind: SyntaxKind) -> bool {
    ast::Pat::can_cast(kind)
}

pub(super) fn is_stmt_node(kind: SyntaxKind) -> bool {
    ast::Stmt::can_cast(kind)
}
