//! What a value, a block or a function shows where markup stands.

use laros_base::{ItemKind, maybe_grow};
use laros_hir::visit::{BodyVisitor, walk_stmt};
use laros_hir::{
    BinaryOp, BlockId, BlockRole, Body, CallArg, ElementId, ElseBranch, Expr, ExprId, InnerBodyId,
    LocalId, MatchArm, MatchArmBody, Resolution, Stmt, StmtId, TypeRefId,
};

use super::{Builder, Inserted};
use crate::shape::{BranchKind, Fill, FillTo, Origin, Param, ShapeId, ShapeKind, TemplateId};

impl Builder<'_> {
    /// What a block shows: every statement of one that holds markup, and the last one of a block
    /// that gives a value.
    pub(super) fn block(&mut self, id: BlockId, out: &mut Vec<ShapeId>) {
        let block = &self.body.blocks[id];
        let shown = match block.role {
            BlockRole::Markup => 0,
            BlockRole::Value | BlockRole::Lambda | BlockRole::Unused => {
                block.stmts.len().saturating_sub(1)
            }
        };
        for &stmt in &block.stmts[shown..] {
            self.stmt(stmt, out);
        }
    }

    pub(super) fn stmt(&mut self, id: StmtId, out: &mut Vec<ShapeId>) {
        let body = self.body;
        maybe_grow(|| match &body.stmts[id] {
            Stmt::Markup(element) => self.element(*element, out),
            // An `@match` is a statement as an `@if` is, while an `@{ }` holds a value.
            Stmt::Expr(value) => {
                if let Expr::Match { arms, .. } = &body.exprs[*value] {
                    self.arms(arms, Origin::Stmt(id), out);
                } else {
                    self.value(*value, out);
                }
            }
            Stmt::If { .. } => {
                let mut children = Vec::new();
                self.if_chain(id, &mut children);
                self.branch(BranchKind::If, children, Origin::Stmt(id), out);
            }
            Stmt::For { body: row, .. } => {
                let mut children = Vec::new();
                self.block(*row, &mut children);
                self.branch(BranchKind::For, children, Origin::Stmt(id), out);
            }
            Stmt::Catch { block, .. } => self.block(*block, out),
            Stmt::Value { .. }
            | Stmt::Ref { .. }
            | Stmt::Mount { .. }
            | Stmt::Effect { .. }
            | Stmt::Function(_)
            | Stmt::Assign { .. }
            | Stmt::While { .. }
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::AfterResponse(_)
            | Stmt::Head(_)
            | Stmt::Style(_)
            | Stmt::Assert(_)
            | Stmt::Mock { .. }
            | Stmt::Provide(_)
            | Stmt::Setting { .. }
            | Stmt::EnvDefault { .. }
            | Stmt::Refused(_)
            | Stmt::Missing => {}
        });
    }

    /// The content of an `if`, of each `else if` after it and of its `else`.
    fn if_chain(&mut self, first: StmtId, out: &mut Vec<ShapeId>) {
        for block in blocks_of_if(self.body, first) {
            self.block(block, out);
        }
    }

    /// The content of each arm of a `match`.
    fn arms(&mut self, arms: &[MatchArm], origin: Origin, out: &mut Vec<ShapeId>) {
        let mut children = Vec::new();
        for arm in arms {
            match arm.body {
                MatchArmBody::Expr(value) => self.value(value, &mut children),
                MatchArmBody::Block(block) => self.block(block, &mut children),
            }
        }
        self.branch(BranchKind::Match, children, origin, out);
    }

    fn branch(
        &mut self,
        kind: BranchKind,
        children: Vec<ShapeId>,
        origin: Origin,
        out: &mut Vec<ShapeId>,
    ) {
        out.push(self.add(ShapeKind::Branch(kind), children, origin));
    }

    /// A value where markup stands: in `@{ }`, or on a line of its own.
    pub(super) fn value(&mut self, id: ExprId, out: &mut Vec<ShapeId>) {
        let body = self.body;
        let origin = Origin::Expr(id);
        maybe_grow(|| match &body.exprs[id] {
            Expr::Element(element) => self.element(*element, out),
            Expr::If {
                then_expr,
                else_expr,
                ..
            }
            | Expr::Binary {
                op: BinaryOp::Nullish,
                lhs: then_expr,
                rhs: else_expr,
            } => {
                let mut children = Vec::new();
                self.value(*then_expr, &mut children);
                self.value(*else_expr, &mut children);
                self.branch(BranchKind::If, children, origin, out);
            }
            Expr::Match { arms, .. } => self.arms(arms, origin, out),
            Expr::Block(block) => self.block(*block, out),
            Expr::Lit(_) | Expr::Str { tag: None, .. } => {
                out.push(self.add(ShapeKind::TextHole, Vec::new(), origin));
            }
            // What a function gives is shown where it's handed to a component, like the row of a
            // `row=@{(Todo t) => <Row todo=@{t} />}`.
            Expr::Lambda(function) => self.given(body.inner[*function].block, out),
            Expr::Call { callee, args, .. } => self.read_value(id, *callee, args, out),
            Expr::Missing
            | Expr::Refused { .. }
            | Expr::Path(_)
            | Expr::Field { .. }
            | Expr::Index { .. }
            | Expr::ChainEnd(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::List(_)
            | Expr::Map(_)
            | Expr::EmptyBraces
            | Expr::Record { .. }
            | Expr::Str { tag: Some(_), .. }
            | Expr::Timer { .. }
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::SelfValue => self.read_value(id, id, &[], out),
        });
    }

    /// A value that isn't written here: `name` is what it's read from, or the function that's
    /// called for it with `args`.
    fn read_value(&mut self, id: ExprId, name: ExprId, args: &[CallArg], out: &mut Vec<ShapeId>) {
        let kind = match self.inserted.get(id) {
            Some(Inserted::Text) => ShapeKind::TextHole,
            Some(Inserted::SafeHtml) => ShapeKind::Unchecked,
            Some(Inserted::Markup) => self.markup_of(name, args),
            None => return,
        };
        out.push(self.add(kind, Vec::new(), Origin::Expr(id)));
    }

    /// Follows markup back to where it's written.
    fn markup_of(&mut self, name: ExprId, args: &[CallArg]) -> ShapeKind {
        match self.names.expr_resolutions.get(name) {
            Some(&Resolution::Local(local)) => {
                if let Some(place) = self.body.params.iter().position(|&param| param == local) {
                    let name = self.body.locals[local].name.clone();
                    ShapeKind::Insert(Param { name, place })
                } else if let Some(template) = self.template_of(local) {
                    ShapeKind::Shown(template)
                } else {
                    ShapeKind::Unchecked
                }
            }
            Some(Resolution::Item(item))
                if matches!(item.kind, ItemKind::Function | ItemKind::Constant) =>
            {
                let fills = args.iter().enumerate();
                // What an error took out may have stood for several, so no place after it is sure.
                let fills = fills.take_while(|(_, arg)| !arg.is_lost());
                let fills = fills.filter_map(|(place, arg)| {
                    let to = arg.name.clone().map_or(FillTo::Place(place), FillTo::Name);
                    self.fill(to, arg.value)
                });
                ShapeKind::Use {
                    fills: fills.collect(),
                    item: item.clone(),
                }
            }
            _ => ShapeKind::Unchecked,
        }
    }

    /// The template of a constant or of a local function.
    fn template_of(&mut self, local: LocalId) -> Option<TemplateId> {
        if let Some(&known) = self.shown.get(local) {
            return Some(known);
        }
        let body = self.body;
        let mut functions = body.inner.iter().map(|(_, function)| function);
        let function = functions.find(|function| function.local == Some(local));
        let constant = self.constants.get(local).copied();
        if function.is_none() && constant.is_none() {
            return None;
        }
        Some(self.template(|builder, roots| {
            // A function can show itself, so its template is known before it's read.
            let template = builder.shape.templates.len() - 1;
            builder.shown.insert(local, template);
            if let Some(function) = function {
                builder.given(function.block, roots);
            } else if let Some(constant) = constant {
                builder.value(constant, roots);
            }
        }))
    }

    /// A template for `value`, if it's markup that a use hands to the body it uses.
    pub(super) fn fill(&mut self, to: FillTo, value: ExprId) -> Option<Fill> {
        self.is_markup(value).then(|| Fill {
            to,
            template: self.template(|builder, roots| builder.value(value, roots)),
        })
    }

    /// What a function gives: the value of each `return`, and that of its last statement.
    pub(super) fn given(&mut self, block: BlockId, out: &mut Vec<ShapeId>) {
        for value in returned(self.body, block) {
            self.value(value, out);
        }
        self.block(block, out);
    }

    pub(super) fn gives_markup(&self, block: BlockId) -> bool {
        let returned = returned(self.body, block);
        returned.iter().any(|&value| self.is_markup(value)) || self.ends_in_markup(block)
    }

    fn ends_in_markup(&self, block: BlockId) -> bool {
        let body = self.body;
        let last = body.blocks[block].stmts.last();
        maybe_grow(|| match last.map(|&stmt| (stmt, &body.stmts[stmt])) {
            Some((_, Stmt::Markup(_))) => true,
            Some((_, Stmt::Expr(value))) => self.is_markup(*value),
            Some((stmt, Stmt::If { .. })) => {
                let mut blocks = blocks_of_if(body, stmt).into_iter();
                blocks.any(|block| self.ends_in_markup(block))
            }
            _ => false,
        })
    }

    /// Whether a value is markup, or a function that gives some.
    fn is_markup(&self, id: ExprId) -> bool {
        maybe_grow(|| match &self.body.exprs[id] {
            Expr::Element(_) => true,
            Expr::If {
                then_expr,
                else_expr,
                ..
            }
            | Expr::Binary {
                op: BinaryOp::Nullish,
                lhs: then_expr,
                rhs: else_expr,
            } => self.is_markup(*then_expr) || self.is_markup(*else_expr),
            Expr::Match { arms, .. } => arms.iter().any(|arm| match arm.body {
                MatchArmBody::Expr(value) => self.is_markup(value),
                MatchArmBody::Block(block) => self.ends_in_markup(block),
            }),
            Expr::Block(block) => self.ends_in_markup(*block),
            Expr::Lambda(function) => self.gives_markup(self.body.inner[*function].block),
            Expr::Missing
            | Expr::Refused { .. }
            | Expr::Path(_)
            | Expr::Lit(_)
            | Expr::Call { .. }
            | Expr::Field { .. }
            | Expr::Index { .. }
            | Expr::ChainEnd(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::List(_)
            | Expr::Map(_)
            | Expr::EmptyBraces
            | Expr::Record { .. }
            | Expr::Str { .. }
            | Expr::Timer { .. }
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::SelfValue => matches!(self.inserted.get(id), Some(Inserted::Markup)),
        })
    }
}

/// The block of an `if`, of each `else if` after it and of its `else`.
fn blocks_of_if(body: &Body, first: StmtId) -> Vec<BlockId> {
    let mut blocks = Vec::new();
    let mut next = Some(first);
    while let Some(Stmt::If {
        then_block,
        else_branch,
        ..
    }) = next.take().map(|link| &body.stmts[link])
    {
        blocks.push(*then_block);
        match else_branch {
            Some(ElseBranch::Block(block)) => blocks.push(*block),
            Some(ElseBranch::ElseIf(stmt)) => next = Some(*stmt),
            None => {}
        }
    }
    blocks
}

/// The value of each `return` of a function, in written order.
fn returned(body: &Body, block: BlockId) -> Vec<ExprId> {
    struct Returned(Vec<ExprId>);
    impl BodyVisitor for Returned {
        fn visit_stmt(&mut self, body: &Body, id: StmtId) {
            if let Stmt::Return(Some(value)) = body.stmts[id] {
                self.0.push(value);
            }
            walk_stmt(self, body, id);
        }

        // A `return` in there is one of another function, or there can't be one.
        fn visit_inner_body(&mut self, _: &Body, _: InnerBodyId) {}
        fn visit_element(&mut self, _: &Body, _: ElementId) {}
        fn visit_type_ref(&mut self, _: &Body, _: TypeRefId) {}
    }
    let mut returned = Returned(Vec::new());
    returned.visit_block(body, block);
    returned.0
}
