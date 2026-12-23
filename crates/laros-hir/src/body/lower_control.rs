//! `if` / `@if` chains, `for` / `@for`, `@match` and `@catch` lowering.

use laros_base::Name;
use laros_syntax::{
    SyntaxKind, SyntaxNode,
    ast::{self, AstNode},
};

use crate::item_tree::refused_names;

use super::LowerCtx;
use super::lower_shared::name_of;
use super::model::{
    BlockId, BlockRole, ElseBranch, Expr, ExprId, Local, LocalOrigin, Stmt, StmtId,
};

/// One `if` of a chain: its condition, its block, and its `else`, from an `IF_STMT` or a
/// `MARKUP_IF` alike.
struct IfLink {
    node: SyntaxNode,
    condition: Option<ast::Condition>,
    then_branch: Option<ast::Block>,
    else_branch: Option<ast::ElseBranch>,
}

impl IfLink {
    fn of_stmt(if_stmt: &ast::IfStmt) -> Self {
        Self {
            node: if_stmt.syntax().clone(),
            condition: if_stmt.condition(),
            then_branch: if_stmt.then_branch(),
            else_branch: if_stmt.else_branch(),
        }
    }

    fn of_markup(markup_if: &ast::MarkupIf) -> Self {
        Self {
            node: markup_if.syntax().clone(),
            condition: markup_if.condition(),
            then_branch: markup_if.then_branch(),
            else_branch: markup_if.else_branch(),
        }
    }

    /// The `if` its `else if` continues with.
    fn next(&self) -> Option<Self> {
        let else_branch = self.else_branch.as_ref()?;
        else_branch
            .if_stmt()
            .map(|s| Self::of_stmt(&s))
            .or_else(|| else_branch.markup_if().map(|m| Self::of_markup(&m)))
    }
}

/// The parts of a `for` or an `@for`.
struct ForParts {
    node: SyntaxNode,
    ty: Option<ast::Type>,
    name_def: Option<ast::NameDef>,
    iterable: Option<ast::Expr>,
    key: Option<ast::Expr>,
    body: Option<ast::Block>,
}

impl LowerCtx {
    /// `@if`, `@for`, `@match` and `@catch`, which stand in markup content and in no
    /// statement list of the grammar's.
    pub(super) fn lower_markup_control(&mut self, node: &SyntaxNode) -> Option<StmtId> {
        if let Some(markup_if) = ast::MarkupIf::cast(node.clone()) {
            return Some(self.lower_if_chain(IfLink::of_markup(&markup_if), BlockRole::Markup));
        }
        if let Some(markup_for) = ast::MarkupFor::cast(node.clone()) {
            let parts = ForParts {
                node: node.clone(),
                ty: markup_for.ty(),
                name_def: markup_for.name_def(),
                iterable: markup_for.iterable(),
                key: markup_for.for_key().and_then(|k| k.expr()),
                body: markup_for.body(),
            };
            return Some(self.lower_for(parts, BlockRole::Markup));
        }
        if node.kind() == SyntaxKind::MARKUP_MATCH {
            let e = self.lower_match_expr(node, BlockRole::Markup);
            return Some(self.alloc_stmt(Stmt::Expr(e), Some(node)));
        }
        let markup_catch = ast::MarkupCatch::cast(node.clone())?;
        let mut binds = markup_catch.name_defs().map(|name_def| {
            let name_node = name_def.syntax().clone();
            (name_of(Some(&name_node)), name_node)
        });
        let (first, second) = (binds.next(), binds.next());
        let mut bind = |bind: Option<(laros_base::Name, SyntaxNode)>| {
            bind.map(|(name, node)| {
                self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::CatchBind,
                    },
                    Some(&node),
                )
            })
        };
        let error_local = bind(first);
        let retry_local = bind(second);
        let block = self.lower_child_block(markup_catch.block(), BlockRole::Markup);
        Some(self.alloc_stmt(
            Stmt::Catch {
                error_local,
                retry_local,
                block,
            },
            Some(node),
        ))
    }

    pub(super) fn lower_if_stmt(&mut self, if_stmt: &ast::IfStmt, role: BlockRole) -> StmtId {
        self.lower_if_chain(IfLink::of_stmt(if_stmt), role)
    }

    /// An `if` and its `else if`s, read iteratively so a long chain never recurses: each
    /// condition and block in written order, the last `else` block, then the `If`s from
    /// the last to the first, each holding the next as its `else`.
    fn lower_if_chain(&mut self, first: IfLink, role: BlockRole) -> StmtId {
        let mut chain = vec![first];
        while let Some(next) = chain.last().and_then(IfLink::next) {
            chain.push(next);
        }

        // An `if` with no `else` has no value (Language specification → Statements → Blocks
        // and their values, rule 2), so where its value would be used, its branches' aren't.
        let has_else = chain.last().is_some_and(|tail| tail.else_branch.is_some());
        let role = if !has_else && matches!(role, BlockRole::Value | BlockRole::Lambda) {
            BlockRole::Unused
        } else {
            role
        };

        let mut lowered: Vec<(ExprId, BlockId)> = Vec::with_capacity(chain.len());
        for link in &chain {
            let cond = self.lower_condition(link.condition.clone());
            let then_block = self.lower_child_block(link.then_branch.clone(), role);
            lowered.push((cond, then_block));
        }

        let mut else_branch = chain
            .last()
            .and_then(|tail| tail.else_branch.as_ref())
            .and_then(ast::ElseBranch::block)
            .map(|block| ElseBranch::Block(self.lower_block(block.syntax(), role)));

        let mut first_stmt = None;
        for (link, (cond, then_block)) in chain.iter().zip(lowered).rev() {
            let s = self.alloc_stmt(
                Stmt::If {
                    cond,
                    then_block,
                    else_branch: else_branch.take(),
                },
                Some(&link.node),
            );
            else_branch = Some(ElseBranch::ElseIf(s));
            first_stmt = Some(s);
        }
        first_stmt.expect("an `if` chain holds at least its first `if`")
    }

    /// The value a `CONDITION` holds, the declaration refused in its place, or `Missing`.
    pub(super) fn lower_condition(&mut self, condition: Option<ast::Condition>) -> ExprId {
        match condition {
            Some(condition) => self.lower_tested(condition.expr(), condition.syntax()),
            None => self.alloc_expr(Expr::Missing, None),
        }
    }

    /// `value`, a child of `parent` that a condition tests: all of it, or the right side of an
    /// `&&`. With none, `parent` may hold a declaration written there, which declares nothing
    /// (Language specification → Expressions → Precedence, rule 2).
    pub(super) fn lower_tested(&mut self, value: Option<ast::Expr>, parent: &SyntaxNode) -> ExprId {
        if value.is_some() {
            return self.lower_child_expr(value, BlockRole::Value);
        }
        let declaration = parent
            .children()
            .filter(|child| child.kind() == SyntaxKind::ERROR)
            .map(|error| (refused_names(&error).collect::<Vec<Name>>(), error))
            .find(|(names, _)| !names.is_empty());
        let Some((names, error)) = declaration else {
            return self.alloc_expr(Expr::Missing, None);
        };
        let value = error.children().find_map(ast::Expr::cast);
        let value = self.lower_child_expr(value, BlockRole::Value);
        self.alloc_expr(Expr::Refused { names, value }, Some(&error))
    }

    pub(super) fn lower_for_stmt(
        &mut self,
        for_stmt: &ast::ForStmt,
        body_role: BlockRole,
    ) -> StmtId {
        let parts = ForParts {
            node: for_stmt.syntax().clone(),
            ty: for_stmt.ty(),
            name_def: for_stmt.name_def(),
            iterable: for_stmt.iterable(),
            key: for_stmt.for_key().and_then(|k| k.expr()),
            body: for_stmt.body(),
        };
        self.lower_for(parts, body_role)
    }

    fn lower_for(&mut self, parts: ForParts, body_role: BlockRole) -> StmtId {
        let (ty, local) = self.lower_typed_local(parts.ty, parts.name_def, LocalOrigin::ForItem);
        let items = self.lower_child_expr(parts.iterable, BlockRole::Value);
        let key = parts
            .key
            .map(|key| self.lower_expr(key.syntax(), BlockRole::Value));
        let body = self.lower_child_block(parts.body, body_role);
        self.alloc_stmt(
            Stmt::For {
                local,
                ty,
                items,
                key,
                body,
            },
            Some(&parts.node),
        )
    }
}
