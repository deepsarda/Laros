//! Position-free HIR `Body`, arenas, `BodySourceMap`, and CST-to-HIR lowering
//! (`docs/design.md:28783-28947`).
//!
//! Invariant: ZERO byte offsets, spans, or `SyntaxNodePtr`s appear in [`Body`].
//! All source pointers live exclusively in [`BodySourceMap`].

#![allow(clippy::wildcard_enum_match_arm)]

mod dump;
mod lower_expr;
mod lower_markup;
mod lower_pat;
mod lower_signature;
mod lower_stmt;
mod lower_string;
mod model;
mod ops;

use laros_base::{Arena, Name};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr, ast::AstNode};

use crate::item_tree::{ItemKind, first_identifier_text};

pub use lower_signature::lower_signature_body;
pub use model::{
    AssignOp, Attr, AttrPart, AttrPrefix, AttrValue, BinaryOp, Block, BlockId, BlockRole, Body,
    BodyDiagnostic, BodySourceMap, CallArg, Element, ElementId, ElseBranch, Expr, ExprId,
    HeadEntry, InnerBody, InnerBodyId, InnerBodyOrigin, Local, LocalId, LocalOrigin, MarkupChild,
    MatchArm, MatchArmBody, Pat, PatId, Path, SignatureEntries, Stmt, StmtId, StrPart, StyleId,
    StyleRef, TimerKind, TypeRef, TypeRefId, UnaryOp, ValueKind,
};

use ops::extract_assign_op_opt;

/// Lowers a declaration CST node into its position-free [`Body`] and [`BodySourceMap`].
#[must_use]
pub fn lower_body(
    kind: ItemKind,
    decl_node: &SyntaxNode,
    is_void_return: bool,
) -> (Body, BodySourceMap) {
    let mut ctx = LowerCtx::new();

    // Lower declaration type parameters (e.g. `component Picker<T>(...)`, `function List<T> firstN<T>(...)`).
    if let Some(tp_list) = decl_node
        .children()
        .find(|c| c.kind() == SyntaxKind::TYPE_PARAM_LIST)
    {
        for tp in tp_list
            .children()
            .filter(|c| c.kind() == SyntaxKind::TYPE_PARAM)
        {
            let name = first_identifier_text(&tp);
            if !name.is_empty() {
                ctx.type_params.push(Name::from(name));
            }
        }
    }

    // Lower declaration parameters (functions, components, pages, layouts).
    if let Some(param_list) = decl_node
        .children()
        .find(|c| c.kind() == SyntaxKind::PARAM_LIST)
    {
        for p in param_list
            .children()
            .filter(|c| c.kind() == SyntaxKind::PARAM)
        {
            let pair = ctx.lower_param(&p);
            ctx.params.push(pair);
        }
    }

    let root = match kind {
        ItemKind::Component | ItemKind::Page | ItemKind::Layout => {
            if let Some(blk) = decl_node.children().find(|c| c.kind() == SyntaxKind::BLOCK) {
                ctx.lower_block(&blk, BlockRole::Markup)
            } else {
                ctx.alloc_empty_block(BlockRole::Markup)
            }
        }
        ItemKind::Function => {
            let role = if is_void_return {
                BlockRole::Unused
            } else {
                BlockRole::Value
            };
            if let Some(blk) = decl_node.children().find(|c| c.kind() == SyntaxKind::BLOCK) {
                ctx.lower_block(&blk, role)
            } else {
                ctx.alloc_empty_block(role)
            }
        }
        ItemKind::Store | ItemKind::Test => {
            if let Some(blk) = decl_node.children().find(|c| c.kind() == SyntaxKind::BLOCK) {
                ctx.lower_block(&blk, BlockRole::Unused)
            } else {
                ctx.alloc_empty_block(BlockRole::Unused)
            }
        }
        ItemKind::Constant => {
            let mut stmts = Vec::new();
            if let Some(init_node) = decl_node.children().find(|c| is_expr_node(c.kind())) {
                let expr = ctx.lower_expr(&init_node, BlockRole::Value);
                let stmt = ctx.alloc_stmt(Stmt::Expr(expr), Some(&init_node));
                stmts.push(stmt);
            }
            ctx.blocks.alloc(Block {
                stmts,
                role: BlockRole::Value,
            })
        }
        ItemKind::Config => {
            let mut stmts = Vec::new();
            ctx.lower_config_values(decl_node, &mut stmts);
            ctx.blocks.alloc(Block {
                stmts,
                role: BlockRole::Unused,
            })
        }
        ItemKind::Setup => {
            let mut stmts = Vec::new();
            let exprs: Vec<SyntaxNode> = decl_node
                .children()
                .filter(|c| is_expr_node(c.kind()))
                .collect();
            let assign_op = extract_assign_op_opt(decl_node);
            if let Some(op) = assign_op
                && exprs.len() >= 2
            {
                let target = ctx.lower_expr(&exprs[0], BlockRole::Value);
                let value = ctx.lower_expr(&exprs[1], BlockRole::Value);
                let s = ctx.alloc_stmt(Stmt::Assign { target, op, value }, Some(decl_node));
                stmts.push(s);
            } else if let Some(first) = exprs.first() {
                let e = ctx.lower_expr(first, BlockRole::Unused);
                let s = ctx.alloc_stmt(Stmt::Expr(e), Some(decl_node));
                stmts.push(s);
            }
            ctx.blocks.alloc(Block {
                stmts,
                role: BlockRole::Unused,
            })
        }
        _ => ctx.alloc_empty_block(BlockRole::Unused),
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
    pub(super) params: Vec<(LocalId, TypeRefId)>,
    pub(super) type_params: Vec<Name>,
    pub(super) signature_entries: SignatureEntries,
    pub(super) diagnostics: Vec<BodyDiagnostic>,
    pub(super) source_map: BodySourceMap,
    pub(super) style_counter: u32,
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
            type_params: Vec::new(),
            signature_entries: SignatureEntries::default(),
            diagnostics: Vec::new(),
            source_map: BodySourceMap::default(),
            style_counter: 0,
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
                type_params: self.type_params,
                root,
                signature_entries: self.signature_entries,
                diagnostics: self.diagnostics,
            },
            self.source_map,
        )
    }

    pub(super) fn alloc_expr(&mut self, expr: Expr, node: Option<&SyntaxNode>) -> ExprId {
        let id = self.exprs.alloc(expr);
        if let Some(n) = node {
            self.source_map.expr_map.insert(id, SyntaxNodePtr::new(n));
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

    fn lower_config_values(&mut self, node: &SyntaxNode, out: &mut Vec<StmtId>) {
        laros_base::maybe_grow(|| {
            for child in node.children() {
                match child.kind() {
                    SyntaxKind::CONFIG_ENTRY => {
                        // Select the value expression AFTER `:` so string-keyed entries (`"a": expr`)
                        // lower `expr` rather than the key string!
                        let mut saw_colon = false;
                        for el in child.children_with_tokens() {
                            match el {
                                SyntaxElement::Token(tok) if tok.kind() == SyntaxKind::COLON => {
                                    saw_colon = true;
                                }
                                SyntaxElement::Node(n) if saw_colon && is_expr_node(n.kind()) => {
                                    let e = self.lower_expr(&n, BlockRole::Value);
                                    let s = self.alloc_stmt(Stmt::Expr(e), Some(&n));
                                    out.push(s);
                                    break;
                                }
                                _ => {}
                            }
                        }
                        self.lower_config_values(&child, out);
                    }
                    SyntaxKind::ENV_BLOCK => {
                        for env_decl in child
                            .children()
                            .filter(|c| c.kind() == SyntaxKind::ENV_DECL)
                        {
                            if let Some(def_node) =
                                env_decl.children().find(|c| is_expr_node(c.kind()))
                            {
                                let e = self.lower_expr(&def_node, BlockRole::Value);
                                let s = self.alloc_stmt(Stmt::Expr(e), Some(&def_node));
                                out.push(s);
                            }
                        }
                    }
                    _ => {}
                }
            }
        });
    }
}

pub(super) fn is_expr_node(kind: SyntaxKind) -> bool {
    laros_syntax::ast::Expr::can_cast(kind)
}

pub(super) fn is_pat_node(kind: SyntaxKind) -> bool {
    laros_syntax::ast::Pat::can_cast(kind)
}

pub(super) fn is_stmt_node(kind: SyntaxKind) -> bool {
    laros_syntax::ast::Stmt::can_cast(kind)
}
