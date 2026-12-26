//! Block and statement CST-to-HIR lowering. `if`, `for`, `while` and `@catch` are in
//! `lower_control`; nested functions in `lower_fn`.

use laros_base::Name;
use laros_syntax::{
    SyntaxKind, SyntaxNode, SyntaxNodePtr,
    ast::{self, AstNode},
};

use crate::item_tree::{has_token, refused_names};

use super::lower_shared::{lacks_its_value, name_of, names_refused_in};
use super::model::{
    AssignOp, Block, BlockId, BlockRole, Expr, HeadEntry, Local, LocalId, LocalOrigin, Stmt,
    StmtId, StyleRef, TypeRefId,
};
use super::ops::{assign_op, value_kind};
use super::{LowerCtx, is_expr_node, is_stmt_node};

impl LowerCtx {
    pub(super) fn lower_block(&mut self, block_node: &SyntaxNode, role: BlockRole) -> BlockId {
        laros_base::maybe_grow(|| {
            let children: Vec<SyntaxNode> = block_node.children().collect();
            let stmts = self.lower_stmts(&children, role);
            let id = self.body.blocks.alloc(Block { stmts, role });
            self.source_map
                .block_map
                .insert(id, SyntaxNodePtr::new(block_node));
            id
        })
    }

    /// The statements of a block with `role`, each lowered with the role of its place: a block's
    /// value is its last statement (Language specification → Statements → Blocks and their
    /// values, rule 2), so every statement before the last is one whose value nothing uses.
    /// Every statement of a block that produces markup is shown (rule 3).
    /// An error node isn't a statement: the parser reported it, and the value is the last
    /// statement around it.
    pub(super) fn lower_stmts(&mut self, children: &[SyntaxNode], role: BlockRole) -> Vec<StmtId> {
        let value_at = children.iter().rposition(|c| c.kind() != SyntaxKind::ERROR);
        let mut stmts = Vec::new();
        for (idx, child) in children.iter().enumerate() {
            let before_value = Some(idx) != value_at;
            let stmt_role = if before_value && matches!(role, BlockRole::Value | BlockRole::Lambda)
            {
                BlockRole::Unused
            } else {
                role
            };
            self.lower_stmt_into(child, stmt_role, &mut stmts);
        }
        stmts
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
        if node.kind() == SyntaxKind::ERROR {
            // A transparent error node: `Missing`, or the names it would have declared, then
            // whatever whole statements, values and blocks stand inside it (the block of an
            // `else` that follows no `if`).
            let refused: Vec<Name> = refused_names(node).collect();
            let stmt = if refused.is_empty() {
                Stmt::Missing
            } else {
                Stmt::Refused(refused)
            };
            let s = self.alloc_stmt(stmt, Some(node));
            out.push(s);
            for inner in node.children() {
                let kind = inner.kind();
                if is_stmt_node(kind)
                    || is_expr_node(kind)
                    || matches!(kind, SyntaxKind::ERROR | SyntaxKind::BLOCK)
                {
                    self.lower_stmt_into(&inner, role, out);
                }
            }
            return;
        }
        if let Some(s) = self.lower_markup_control(node) {
            out.push(s);
            return;
        }
        let Some(stmt) = ast::Stmt::cast(node.clone()) else {
            let s = if is_expr_node(node.kind()) {
                let e = self.lower_expr(node, role);
                self.alloc_stmt(Stmt::Expr(e), Some(node))
            } else if node.kind() == SyntaxKind::BLOCK {
                // Only an error node holds a block of its own.
                let blk = self.lower_block(node, role);
                let e = self.alloc_expr(Expr::Block(blk), Some(node));
                self.alloc_stmt(Stmt::Expr(e), Some(node))
            } else {
                self.alloc_stmt(Stmt::Missing, Some(node))
            };
            out.push(s);
            return;
        };
        if let ast::Stmt::ValueDecl(_) = &stmt {
            let refused = names_refused_in(node);
            if !refused.is_empty() {
                let s = self.alloc_stmt(Stmt::Refused(refused), Some(node));
                out.push(s);
            }
        }
        let s = self.lower_stmt(&stmt, role);
        out.push(s);
    }

    fn lower_stmt(&mut self, stmt: &ast::Stmt, role: BlockRole) -> StmtId {
        let node = stmt.syntax();
        let lowered = match stmt {
            ast::Stmt::ValueDecl(decl) => {
                let attr_args = self.lower_attributes(decl.attributes());
                let kind = value_kind(decl.modifier());
                let ty = match decl.ty() {
                    Some(ty) => self.lower_type_of_value(&ty, lacks_its_value(decl)),
                    None => self.lower_child_type(None),
                };
                let local = self.lower_named_local(decl.name_def(), LocalOrigin::Value(kind));
                let init = self.lower_value_after_eq(node, decl.expr());
                Stmt::Value {
                    attr_args,
                    kind,
                    ty,
                    local,
                    init,
                }
            }
            ast::Stmt::RefDecl(decl) => {
                let (ty, local) =
                    self.lower_typed_local(decl.ty(), decl.name_def(), LocalOrigin::Ref);
                Stmt::Ref { ty, local }
            }
            ast::Stmt::MountDecl(decl) => {
                let ty = match decl.ty() {
                    Some(ty) => {
                        let lacks_value = !has_token(decl.syntax(), SyntaxKind::EQ);
                        self.lower_type_of_value(&ty, lacks_value)
                    }
                    None => self.lower_child_type(None),
                };
                let local = self.lower_named_local(decl.name_def(), LocalOrigin::Mount);
                let init = self.lower_child_expr(decl.expr(), BlockRole::Value);
                let cleanup = self.lower_cleanup(decl.cleanup_clause());
                Stmt::Mount {
                    ty,
                    local,
                    init,
                    cleanup,
                }
            }
            ast::Stmt::EffectDecl(decl) => {
                let block = self.lower_child_block(decl.block(), BlockRole::Unused);
                let cleanup = self.lower_cleanup(decl.cleanup_clause());
                Stmt::Effect { block, cleanup }
            }
            ast::Stmt::FunctionDecl(decl) => Stmt::Function(self.lower_nested_function(decl)),
            ast::Stmt::AssignStmt(assign) => {
                let target = self.lower_child_expr(assign.lhs(), BlockRole::Value);
                let value = self.lower_child_expr(assign.rhs(), BlockRole::Value);
                // The parser builds an assignment only around its operator.
                let op = assign.op().map_or(AssignOp::Assign, assign_op);
                Stmt::Assign { target, op, value }
            }
            ast::Stmt::ExprStmt(expr_stmt) => match expr_stmt.expr() {
                Some(ast::Expr::Element(elem)) if role == BlockRole::Markup => {
                    // Markup's statement is the element itself.
                    let id = self.lower_element(elem.syntax());
                    return self.alloc_stmt(Stmt::Markup(id), Some(elem.syntax()));
                }
                Some(expr) => Stmt::Expr(self.lower_expr(expr.syntax(), role)),
                None => Stmt::Missing,
            },
            ast::Stmt::IfStmt(if_stmt) => return self.lower_if_stmt(if_stmt, role),
            ast::Stmt::ForStmt(for_stmt) => {
                let body_role = if role == BlockRole::Markup {
                    BlockRole::Markup
                } else {
                    BlockRole::Unused
                };
                return self.lower_for_stmt(for_stmt, body_role);
            }
            ast::Stmt::WhileStmt(while_stmt) => {
                let cond = self.lower_condition(while_stmt.condition());
                let body = self.lower_child_block(while_stmt.body(), BlockRole::Unused);
                Stmt::While { cond, body }
            }
            ast::Stmt::ReturnStmt(ret) => Stmt::Return(
                ret.expr()
                    .map(|e| self.lower_expr(e.syntax(), BlockRole::Value)),
            ),
            ast::Stmt::BreakStmt(_) => Stmt::Break,
            ast::Stmt::ContinueStmt(_) => Stmt::Continue,
            ast::Stmt::AfterResponseStmt(after) => {
                Stmt::AfterResponse(self.lower_child_block(after.block(), BlockRole::Unused))
            }
            ast::Stmt::HeadBlock(head) => {
                let entries = head
                    .head_entries()
                    .map(|entry| {
                        let value = self.lower_child_expr(entry.expr(), BlockRole::Value);
                        // Only a field has a name of its own before its `:`; a line is its call.
                        match entry.name_ref() {
                            Some(key) => HeadEntry::Field {
                                key: name_of(Some(key.syntax())),
                                value,
                            },
                            None => HeadEntry::Line(value),
                        }
                    })
                    .collect();
                Stmt::Head(entries)
            }
            ast::Stmt::StyleBlock(_) => {
                let style_id = self.body.styles.alloc(StyleRef);
                self.source_map
                    .style_map
                    .insert(style_id, SyntaxNodePtr::new(node));
                Stmt::Style(style_id)
            }
            ast::Stmt::AssertStmt(assert) => {
                Stmt::Assert(self.lower_child_expr(assert.expr(), BlockRole::Value))
            }
            ast::Stmt::MockStmt(mock) => {
                // The target is lowered as the value it names, so its names resolve as any
                // other's do.
                let target = self.lower_child_expr(mock.target(), BlockRole::Value);
                let value = self.lower_child_expr(mock.value(), BlockRole::Value);
                Stmt::Mock { target, value }
            }
            ast::Stmt::ProvideStmt(provide) => {
                Stmt::Provide(self.lower_child_expr(provide.expr(), BlockRole::Value))
            }
        };
        self.alloc_stmt(lowered, Some(node))
    }

    fn lower_cleanup(&mut self, cleanup: Option<ast::CleanupClause>) -> Option<BlockId> {
        cleanup
            .and_then(|clause| clause.block())
            .map(|block| self.lower_block(block.syntax(), BlockRole::Unused))
    }

    /// The type and the local of a declaration that introduces one (a value, a `ref`, a
    /// `mount`, a `for`'s item, a timer's parameter).
    pub(super) fn lower_typed_local(
        &mut self,
        ty: Option<ast::Type>,
        name_def: Option<ast::NameDef>,
        origin: LocalOrigin,
    ) -> (TypeRefId, LocalId) {
        let ty = self.lower_child_type(ty);
        (ty, self.lower_named_local(name_def, origin))
    }

    fn lower_named_local(
        &mut self,
        name_def: Option<ast::NameDef>,
        origin: LocalOrigin,
    ) -> LocalId {
        let name_node = name_def.as_ref().map(AstNode::syntax);
        self.alloc_local(
            Local {
                name: name_of(name_node),
                origin,
            },
            name_node,
        )
    }
}
