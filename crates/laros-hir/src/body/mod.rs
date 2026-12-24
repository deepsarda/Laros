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

use laros_base::Name;
use laros_syntax::{
    SyntaxKind, SyntaxNode, SyntaxNodePtr,
    ast::{self, AstNode},
};

use crate::item_tree::param_places;

pub(crate) use lower_shared::names_refused_in;
pub use lower_signature::{lower_signature_body, lower_signature_body_in};
pub use model::{
    AssignOp, Attr, AttrArgs, AttrPart, AttrPrefix, AttrValue, BinaryOp, Block, BlockId, BlockRole,
    Body, BodyDiagnostic, BodySourceMap, CallArg, ClauseTypes, ConstraintTypes, Element, ElementId,
    ElseBranch, EnvAttrArgs, Expr, ExprId, HeadEntry, InnerBody, InnerBodyId, InnerBodyOrigin,
    Local, LocalId, LocalOrigin, MarkupChild, MatchArm, MatchArmBody, MemberAttrArgs, MemberTypes,
    Pat, PatId, Path, SignatureEntries, SignatureTypes, Stmt, StmtId, StrPart, StyleId, StyleRef,
    TimerKind, TypeRef, TypeRefId, UnaryOp, UnionAttrArgs, ValueKind,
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
    ctx.body.type_params = lower_shared::type_param_names(decl_node);
    ctx.body.refused_names = [refused_around, &names_refused_in(decl_node)].concat();
    let list = decl_node.children().find_map(ast::ParamList::cast);
    ctx.body.params = param_places(list.as_ref())
        .iter()
        .map(|place| ctx.lower_param_local(place))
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
            let init = decl.expr();
            if let Some(expr) = ctx.lower_value_after_eq(decl.syntax(), init.clone()) {
                let node = init.as_ref().map(AstNode::syntax);
                stmts.push(ctx.alloc_stmt(Stmt::Expr(expr), node));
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

/// What lowers one declaration.
pub(super) struct LowerCtx {
    /// The body so far. Its root is set last, by [`Self::finish`].
    pub(super) body: Body,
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
            body: Body::unfinished(),
            source_map: BodySourceMap::default(),
            keeps_space: false,
        }
    }

    pub(super) fn finish(mut self, root: BlockId) -> (Body, BodySourceMap) {
        self.body.root = root;
        (self.body, self.source_map)
    }

    pub(super) fn alloc_expr(&mut self, expr: Expr, node: Option<&SyntaxNode>) -> ExprId {
        let id = self.body.exprs.alloc(expr);
        if let Some(n) = node {
            self.source_map.record_expr(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_pat(&mut self, pat: Pat, node: Option<&SyntaxNode>) -> PatId {
        let id = self.body.pats.alloc(pat);
        if let Some(n) = node {
            self.source_map.pat_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_stmt(&mut self, stmt: Stmt, node: Option<&SyntaxNode>) -> StmtId {
        let id = self.body.stmts.alloc(stmt);
        if let Some(n) = node {
            self.source_map.stmt_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_type(&mut self, ty: TypeRef, node: Option<&SyntaxNode>) -> TypeRefId {
        let id = self.body.types.alloc(ty);
        if let Some(n) = node {
            self.source_map.type_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_local(&mut self, local: Local, node: Option<&SyntaxNode>) -> LocalId {
        let id = self.body.locals.alloc(local);
        if let Some(n) = node {
            self.source_map.local_map.insert(id, SyntaxNodePtr::new(n));
        }
        id
    }

    pub(super) fn alloc_empty_block(&mut self, role: BlockRole) -> BlockId {
        self.body.blocks.alloc(Block {
            stmts: Vec::new(),
            role,
        })
    }

    pub(super) fn alloc_block(&mut self, stmts: Vec<StmtId>, role: BlockRole) -> BlockId {
        self.body.blocks.alloc(Block { stmts, role })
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
