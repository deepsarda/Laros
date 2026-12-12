//! Block, statement, `if`, and nested-function CST-to-HIR lowering.

use laros_base::Name;
use laros_syntax::{SyntaxKind, SyntaxNode, SyntaxNodePtr};

use crate::item_tree::{first_identifier_text, is_type_node};

use super::model::{
    Block, BlockId, BlockRole, ElseBranch, Expr, HeadEntry, InnerBody, InnerBodyId,
    InnerBodyOrigin, Local, LocalOrigin, Path, Stmt, StmtId, StyleRef, TypeRef,
};
use super::ops::{extract_assign_op, extract_value_kind};
use super::{LowerCtx, is_expr_node, is_stmt_node};

impl LowerCtx {
    pub(super) fn lower_block(&mut self, block_node: &SyntaxNode, role: BlockRole) -> BlockId {
        laros_base::maybe_grow(|| {
            let mut stmts = Vec::new();
            for child in block_node.children() {
                self.lower_stmt_into(&child, role, &mut stmts);
            }
            let id = self.blocks.alloc(Block { stmts, role });
            self.source_map
                .block_map
                .insert(id, SyntaxNodePtr::new(block_node));
            id
        })
    }

    pub(super) fn lower_stmt_into(
        &mut self,
        node: &SyntaxNode,
        role: BlockRole,
        out: &mut Vec<StmtId>,
    ) {
        laros_base::maybe_grow(|| self.lower_stmt_into_inner(node, role, out));
    }

    fn lower_stmt_into_inner(&mut self, node: &SyntaxNode, role: BlockRole, out: &mut Vec<StmtId>) {
        match node.kind() {
            SyntaxKind::ERROR => {
                // Transparent error node: emit Missing AND lower any valid statements inside it.
                let s = self.alloc_stmt(Stmt::Missing, Some(node));
                out.push(s);
                for inner in node.children() {
                    if is_stmt_node(inner.kind()) || inner.kind() == SyntaxKind::ERROR {
                        self.lower_stmt_into(&inner, role, out);
                    } else if is_expr_node(inner.kind()) {
                        let e = self.lower_expr(&inner, role);
                        let es = self.alloc_stmt(Stmt::Expr(e), Some(&inner));
                        out.push(es);
                    }
                }
            }
            SyntaxKind::VALUE_DECL => {
                let kind = extract_value_kind(node);
                let ty = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                let name_node = node.children().find(|c| c.kind() == SyntaxKind::NAME_DEF);
                let name = name_node
                    .as_ref()
                    .map(|n| Name::from(first_identifier_text(n)))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let local = self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::Value(kind),
                    },
                    name_node.as_ref(),
                );
                let init = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value));
                let s = self.alloc_stmt(
                    Stmt::Value {
                        kind,
                        ty,
                        local,
                        init,
                    },
                    Some(node),
                );
                out.push(s);
            }
            SyntaxKind::REF_DECL => {
                let ty = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                let name_node = node.children().find(|c| c.kind() == SyntaxKind::NAME_DEF);
                let name = name_node
                    .as_ref()
                    .map(|n| Name::from(first_identifier_text(n)))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let local = self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::Ref,
                    },
                    name_node.as_ref(),
                );
                let s = self.alloc_stmt(Stmt::Ref { ty, local }, Some(node));
                out.push(s);
            }
            SyntaxKind::MOUNT_DECL => {
                let ty = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                let name_node = node.children().find(|c| c.kind() == SyntaxKind::NAME_DEF);
                let name = name_node
                    .as_ref()
                    .map(|n| Name::from(first_identifier_text(n)))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let local = self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::Mount,
                    },
                    name_node.as_ref(),
                );
                let init = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let cleanup = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::CLEANUP_CLAUSE)
                    .and_then(|cc| cc.children().find(|c| c.kind() == SyntaxKind::BLOCK))
                    .map(|b| self.lower_block(&b, BlockRole::Unused));
                let s = self.alloc_stmt(
                    Stmt::Mount {
                        ty,
                        local,
                        init,
                        cleanup,
                    },
                    Some(node),
                );
                out.push(s);
            }
            SyntaxKind::EFFECT_DECL => {
                let block = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::BLOCK)
                    .map(|b| self.lower_block(&b, BlockRole::Unused))
                    .unwrap_or_else(|| self.alloc_empty_block(BlockRole::Unused));
                let cleanup = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::CLEANUP_CLAUSE)
                    .and_then(|cc| cc.children().find(|c| c.kind() == SyntaxKind::BLOCK))
                    .map(|b| self.lower_block(&b, BlockRole::Unused));
                let s = self.alloc_stmt(Stmt::Effect { block, cleanup }, Some(node));
                out.push(s);
            }
            SyntaxKind::FUNCTION_DECL => {
                let ib = self.lower_nested_function(node);
                let s = self.alloc_stmt(Stmt::Function(ib), Some(node));
                out.push(s);
            }
            SyntaxKind::ASSIGN_STMT => {
                let exprs: Vec<SyntaxNode> =
                    node.children().filter(|c| is_expr_node(c.kind())).collect();
                let target = exprs
                    .first()
                    .map(|e| self.lower_expr(e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let value = exprs
                    .get(1)
                    .map(|e| self.lower_expr(e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let op = extract_assign_op(node);
                let s = self.alloc_stmt(Stmt::Assign { target, op, value }, Some(node));
                out.push(s);
            }
            SyntaxKind::EXPR_STMT => {
                if let Some(expr_node) = node.children().find(|c| is_expr_node(c.kind())) {
                    if role == BlockRole::Markup && expr_node.kind() == SyntaxKind::ELEMENT {
                        let elem = self.lower_element(&expr_node);
                        let s = self.alloc_stmt(Stmt::Markup(elem), Some(&expr_node));
                        out.push(s);
                    } else {
                        let expr = self.lower_expr(&expr_node, role);
                        let s = self.alloc_stmt(Stmt::Expr(expr), Some(node));
                        out.push(s);
                    }
                } else {
                    let s = self.alloc_stmt(Stmt::Missing, Some(node));
                    out.push(s);
                }
            }
            SyntaxKind::IF_STMT | SyntaxKind::MARKUP_IF => {
                let branch_role = if node.kind() == SyntaxKind::MARKUP_IF {
                    BlockRole::Markup
                } else {
                    role
                };
                let s = self.lower_if_stmt(node, branch_role);
                out.push(s);
            }
            SyntaxKind::FOR_STMT | SyntaxKind::MARKUP_FOR => {
                let body_role =
                    if node.kind() == SyntaxKind::MARKUP_FOR || role == BlockRole::Markup {
                        BlockRole::Markup
                    } else {
                        BlockRole::Unused
                    };
                let ty = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                let name_node = node.children().find(|c| c.kind() == SyntaxKind::NAME_DEF);
                let name = name_node
                    .as_ref()
                    .map(|n| Name::from(first_identifier_text(n)))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let local = self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::ForItem,
                    },
                    name_node.as_ref(),
                );
                let exprs: Vec<SyntaxNode> =
                    node.children().filter(|c| is_expr_node(c.kind())).collect();
                let items = exprs
                    .first()
                    .map(|e| self.lower_expr(e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let key = exprs.get(1).map(|e| self.lower_expr(e, BlockRole::Value));
                let body = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::BLOCK)
                    .map(|b| self.lower_block(&b, body_role))
                    .unwrap_or_else(|| self.alloc_empty_block(body_role));
                let s = self.alloc_stmt(
                    Stmt::For {
                        local,
                        ty,
                        items,
                        key,
                        body,
                    },
                    Some(node),
                );
                out.push(s);
            }
            SyntaxKind::WHILE_STMT => {
                let cond = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let body = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::BLOCK)
                    .map(|b| self.lower_block(&b, BlockRole::Unused))
                    .unwrap_or_else(|| self.alloc_empty_block(BlockRole::Unused));
                let s = self.alloc_stmt(Stmt::While { cond, body }, Some(node));
                out.push(s);
            }
            SyntaxKind::RETURN_STMT => {
                let value = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value));
                let s = self.alloc_stmt(Stmt::Return(value), Some(node));
                out.push(s);
            }
            SyntaxKind::BREAK_STMT => {
                let s = self.alloc_stmt(Stmt::Break, Some(node));
                out.push(s);
            }
            SyntaxKind::CONTINUE_STMT => {
                let s = self.alloc_stmt(Stmt::Continue, Some(node));
                out.push(s);
            }
            SyntaxKind::AFTER_RESPONSE_STMT => {
                let block = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::BLOCK)
                    .map(|b| self.lower_block(&b, BlockRole::Unused))
                    .unwrap_or_else(|| self.alloc_empty_block(BlockRole::Unused));
                let s = self.alloc_stmt(Stmt::AfterResponse(block), Some(node));
                out.push(s);
            }
            SyntaxKind::HEAD_BLOCK => {
                let mut entries = Vec::new();
                for entry in node
                    .children()
                    .filter(|c| c.kind() == SyntaxKind::HEAD_ENTRY)
                {
                    let key = entry
                        .children()
                        .find(|c| c.kind() == SyntaxKind::NAME_REF)
                        .map(|n| Name::from(first_identifier_text(&n)))
                        .unwrap_or_else(|| Name::new("<missing>"));
                    let value = entry
                        .children()
                        .find(|c| is_expr_node(c.kind()))
                        .map(|e| self.lower_expr(&e, BlockRole::Value))
                        .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                    entries.push(HeadEntry { key, value });
                }
                let s = self.alloc_stmt(Stmt::Head(entries), Some(node));
                out.push(s);
            }
            SyntaxKind::STYLE_BLOCK => {
                let idx = self.style_counter;
                self.style_counter += 1;
                let style_id = self.styles.alloc(StyleRef { index: idx });
                self.source_map
                    .style_map
                    .insert(style_id, SyntaxNodePtr::new(node));
                let s = self.alloc_stmt(Stmt::Style(style_id), Some(node));
                out.push(s);
            }
            SyntaxKind::ASSERT_STMT => {
                let e = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let s = self.alloc_stmt(Stmt::Assert(e), Some(node));
                out.push(s);
            }
            SyntaxKind::MOCK_STMT => {
                let mut segments = Vec::new();
                if let Some(base) = node.children().find(|c| c.kind() == SyntaxKind::PATH_EXPR) {
                    segments.push(Name::from(first_identifier_text(&base)));
                }
                for seg in node.children().filter(|c| c.kind() == SyntaxKind::NAME_REF) {
                    segments.push(Name::from(first_identifier_text(&seg)));
                }
                // Value is the expression after `=>` (skipping the initial PATH_EXPR target).
                let value = node
                    .children()
                    .filter(|c| is_expr_node(c.kind()))
                    .nth(1)
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let s = self.alloc_stmt(
                    Stmt::Mock {
                        target: Path { segments },
                        value,
                    },
                    Some(node),
                );
                out.push(s);
            }
            SyntaxKind::PROVIDE_STMT => {
                let e = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let s = self.alloc_stmt(Stmt::Provide(e), Some(node));
                out.push(s);
            }
            SyntaxKind::MARKUP_MATCH => {
                let e = self.lower_match_expr(node, BlockRole::Markup);
                let s = self.alloc_stmt(Stmt::Expr(e), Some(node));
                out.push(s);
            }
            SyntaxKind::MARKUP_CATCH => {
                let name_defs: Vec<SyntaxNode> = node
                    .children()
                    .filter(|c| c.kind() == SyntaxKind::NAME_DEF)
                    .collect();
                let error_local = name_defs.first().map(|n| {
                    self.alloc_local(
                        Local {
                            name: Name::from(first_identifier_text(n)),
                            origin: LocalOrigin::CatchBind,
                        },
                        Some(n),
                    )
                });
                let retry_local = name_defs.get(1).map(|n| {
                    self.alloc_local(
                        Local {
                            name: Name::from(first_identifier_text(n)),
                            origin: LocalOrigin::CatchBind,
                        },
                        Some(n),
                    )
                });
                let block = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::BLOCK)
                    .map(|b| self.lower_block(&b, BlockRole::Markup))
                    .unwrap_or_else(|| self.alloc_empty_block(BlockRole::Markup));
                let s = self.alloc_stmt(
                    Stmt::Catch {
                        error_local,
                        retry_local,
                        block,
                    },
                    Some(node),
                );
                out.push(s);
            }
            _ => {
                if is_expr_node(node.kind()) {
                    let e = self.lower_expr(node, role);
                    let s = self.alloc_stmt(Stmt::Expr(e), Some(node));
                    out.push(s);
                } else {
                    let s = self.alloc_stmt(Stmt::Missing, Some(node));
                    out.push(s);
                }
            }
        }
    }

    fn lower_if_stmt(&mut self, node: &SyntaxNode, role: BlockRole) -> StmtId {
        // `IF_STMT` has `cond` + `then_block` + optional `else_block` or nested `IF_STMT`.
        // `MARKUP_IF` can have multiple `@if (c1) { b1 } @else if (c2) { b2 } @else { b3 }` flat!
        let exprs: Vec<SyntaxNode> = node.children().filter(|c| is_expr_node(c.kind())).collect();
        let blocks: Vec<SyntaxNode> = node
            .children()
            .filter(|c| c.kind() == SyntaxKind::BLOCK)
            .collect();
        let nested_else_if = node.children().find(|c| c.kind() == SyntaxKind::IF_STMT);

        if node.kind() == SyntaxKind::MARKUP_IF && exprs.len() > 1 {
            // Desugar flat `@if (c0) { b0 } @else if (c1) { b1 } ... [@else { bn }]` right-to-left.
            let mut else_branch: Option<ElseBranch> = if blocks.len() > exprs.len() {
                Some(ElseBranch::Block(
                    self.lower_block(&blocks[exprs.len()], role),
                ))
            } else {
                None
            };
            let mut last_stmt = None;
            for i in (0..exprs.len()).rev() {
                let cond = self.lower_expr(&exprs[i], BlockRole::Value);
                let then_block = blocks
                    .get(i)
                    .map(|b| self.lower_block(b, role))
                    .unwrap_or_else(|| self.alloc_empty_block(role));
                let s = self.alloc_stmt(
                    Stmt::If {
                        cond,
                        then_block,
                        else_branch: else_branch.take(),
                    },
                    if i == 0 { Some(node) } else { None },
                );
                else_branch = Some(ElseBranch::ElseIf(s));
                last_stmt = Some(s);
            }
            return last_stmt.unwrap_or_else(|| self.alloc_stmt(Stmt::Missing, Some(node)));
        }

        let cond = exprs
            .first()
            .map(|e| self.lower_expr(e, BlockRole::Value))
            .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
        let then_block = blocks
            .first()
            .map(|b| self.lower_block(b, role))
            .unwrap_or_else(|| self.alloc_empty_block(role));
        let else_branch = if let Some(elif) = nested_else_if {
            Some(ElseBranch::ElseIf(self.lower_if_stmt(&elif, role)))
        } else {
            blocks
                .get(1)
                .map(|b| ElseBranch::Block(self.lower_block(b, role)))
        };

        self.alloc_stmt(
            Stmt::If {
                cond,
                then_block,
                else_branch,
            },
            Some(node),
        )
    }

    fn lower_nested_function(&mut self, fn_node: &SyntaxNode) -> InnerBodyId {
        let name_node = fn_node
            .children()
            .find(|c| c.kind() == SyntaxKind::NAME_DEF);
        let name = name_node
            .as_ref()
            .map(|n| Name::from(first_identifier_text(n)))
            .unwrap_or_else(|| Name::new("<missing>"));
        let fn_local = self.alloc_local(
            Local {
                name: name.clone(),
                origin: LocalOrigin::Function,
            },
            name_node.as_ref(),
        );

        let ret_node = fn_node.children().find(|c| is_type_node(c.kind()));
        let is_void = ret_node
            .as_ref()
            .is_some_and(|t| crate::item_tree::canonical_tokens(t) == "void");
        let return_type = ret_node.as_ref().map(|t| self.lower_type(t));

        let mut params = Vec::new();
        if let Some(pl) = fn_node
            .children()
            .find(|c| c.kind() == SyntaxKind::PARAM_LIST)
        {
            for p in pl.children().filter(|c| c.kind() == SyntaxKind::PARAM) {
                params.push(self.lower_param(&p));
            }
        }

        let block_role = if is_void {
            BlockRole::Unused
        } else {
            BlockRole::Value
        };
        let block = fn_node
            .children()
            .find(|c| c.kind() == SyntaxKind::BLOCK)
            .map(|b| self.lower_block(&b, block_role))
            .unwrap_or_else(|| self.alloc_empty_block(block_role));

        let id = self.inner.alloc(InnerBody {
            name: Some(name),
            local: Some(fn_local),
            origin: InnerBodyOrigin::NestedFunction { is_void },
            params,
            return_type,
            block,
        });
        self.source_map
            .inner_map
            .insert(id, SyntaxNodePtr::new(fn_node));
        id
    }
}
