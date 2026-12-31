//! Blocks and their statements: what's declared, what runs under a condition, and what a block gives.

use laros_hir::{
    AssignOp, BlockId, BlockRole, ElseBranch, Expr, ExprId, HeadEntry, LocalId, LocalOrigin,
    MatchArm, MatchArmBody, Resolution, StdId, Stmt, StmtId,
};

use super::super::model::{
    BodyPlace, Branch, LinkEnd, LinkKind, Named, NodeId, NodeKind, Origin, SinkKind, StepKind,
    ValueNode,
};
use super::bodies::{Gives, Source};
use super::reads::{Read, waited};
use super::{Cause, Context, Walk, number};

impl Walk<'_> {
    /// Walks the block of the body itself. Its last line is what the body gives, if it `gives` a value.
    pub(super) fn body(&mut self, block: BlockId, gives: Gives) {
        self.bodies[self.here].gives = gives;
        let last = self.of.body.blocks[block].stmts.last();
        let mut reads = Vec::new();
        self.block(block, gives == Gives::Markup, &mut reads);
        if let Some(&last) = last.filter(|_| gives != Gives::Nothing && !reads.is_empty()) {
            let cause = self.enter(Origin::Stmt(last));
            self.give(&reads, cause);
        }
    }

    /// Walks a block. What its last line gives goes to `reads`, where the block gives a value, and is walked as markup
    /// if the block `shows` it.
    pub(super) fn block(&mut self, block: BlockId, shows: bool, reads: &mut Vec<Read>) {
        let shows = self.is_shown(block, shows);
        let block = &self.of.body.blocks[block];
        let gives = matches!(block.role, BlockRole::Value | BlockRole::Lambda);
        let last = block.stmts.last().filter(|_| gives);
        for stmt in &block.stmts {
            if let Stmt::Function(function) = self.of.body.stmts[*stmt]
                && let Some(local) = self.of.body.inner[function].local
            {
                self.homes.insert(local, self.here);
            }
        }
        // A `head` may name what the block declares below it.
        let is_head = |stmt: &&StmtId| matches!(self.of.body.stmts[**stmt], Stmt::Head(_));
        let (heads, lines): (Vec<_>, Vec<_>) = block.stmts.iter().partition(is_head);
        for stmt in lines.into_iter().chain(heads) {
            let mut unused = Vec::new();
            let is_last = last == Some(stmt);
            let reads = if is_last { &mut *reads } else { &mut unused };
            let shows = shows && (is_last || !gives);
            laros_base::maybe_grow(|| self.stmt(*stmt, shows, reads));
        }
    }

    /// Whether the lines of `block` are markup, or its last one is. `shows` says so for a block whose value is used.
    fn is_shown(&self, block: BlockId, shows: bool) -> bool {
        match self.of.body.blocks[block].role {
            BlockRole::Markup => true,
            BlockRole::Value | BlockRole::Lambda => shows,
            BlockRole::Unused => false,
        }
    }

    /// Walks a statement, as markup if it `shows` something.
    pub(super) fn stmt(&mut self, stmt: StmtId, shows: bool, reads: &mut Vec<Read>) {
        let of = self.of;
        match &of.body.stmts[stmt] {
            &Stmt::Value {
                kind, local, init, ..
            } => self.value(kind, local, init),
            &Stmt::Expr(value) if shows => self.shown(value, reads),
            &Stmt::Expr(value) => self.read(value, reads),
            &Stmt::Assert(value) => {
                self.reads(value);
            }
            &Stmt::Markup(element) => self.element(element),
            Stmt::If {
                cond,
                then_block,
                else_branch,
            } => {
                let cause = self.enter(Origin::Stmt(stmt));
                if self.is_shown(*then_block, shows) {
                    self.shown_if(*cond, *then_block, else_branch.as_ref(), cause, reads);
                    return;
                }
                let tested = self.tested(*cond, reads);
                self.decided(&tested, Branch::Then, |this| {
                    this.block(*then_block, false, reads);
                });
                self.decided(&tested, Branch::Else, |this| {
                    this.other(else_branch.as_ref(), false, reads);
                });
            }
            &Stmt::For {
                local, items, body, ..
            } if self.is_shown(body, shows) => {
                let cause = self.enter(Origin::Stmt(stmt));
                self.shown_for(local, items, body, cause);
            }
            &Stmt::For {
                local, items, body, ..
            } => {
                let list = self.items(local, items);
                let by = self.nodes_of(&list);
                self.decided(&by, Branch::Row, |this| {
                    this.block(body, false, &mut Vec::new())
                });
            }
            &Stmt::While { cond, body } => {
                let tested = self.tested(cond, &mut Vec::new());
                self.decided(&tested, Branch::Row, |this| {
                    this.block(body, false, &mut Vec::new());
                });
            }
            &Stmt::Return(value) => {
                let cause = self.enter(Origin::Stmt(stmt));
                if let Some(value) = value {
                    let mut given = Vec::new();
                    if self.bodies[self.here].gives == Gives::Markup {
                        self.shown(value, &mut given);
                    } else {
                        self.read(value, &mut given);
                    }
                    self.give(&given, cause);
                }
            }
            &Stmt::Function(function) => self.nested_function(function),
            &Stmt::Assign { target, op, value } => {
                let cause = self.enter(Origin::Stmt(stmt));
                self.assign(target, op, value, cause);
            }
            &Stmt::Ref { local, .. } => {
                self.declare(ValueNode::Ref, local, None);
            }
            &Stmt::Mount {
                local,
                init,
                cleanup,
                ..
            } => {
                let node = self.declare(ValueNode::Mount, local, None);
                let place = BodyPlace::Mount(stmt);
                self.block_at(place, Context::Effect, Some(node), |this| {
                    let cause = this.enter(Origin::Expr(init));
                    let made = this.reads(init);
                    this.give(&made, cause);
                });
                self.cleanup(stmt, cleanup);
            }
            &Stmt::Effect { block, cleanup } => {
                self.block_at(BodyPlace::Effect(stmt), Context::Effect, None, |this| {
                    this.body(block, Gives::Nothing);
                    this.cleanup(stmt, cleanup);
                });
            }
            &Stmt::AfterResponse(block) => {
                self.block_at(
                    BodyPlace::AfterResponse(stmt),
                    Context::Server,
                    None,
                    |this| {
                        this.body(block, Gives::Nothing);
                    },
                );
            }
            Stmt::Head(entries) => {
                for value in entries.iter().map(HeadEntry::value) {
                    let cause = self.enter(Origin::Expr(value));
                    let ty = self.of.types.expr_ty.get(value).cloned();
                    let line = self.node(NodeKind::Sink(SinkKind::Head), cause, ty);
                    let reads = self.reads(value);
                    self.uses(&reads, line);
                }
            }
            &Stmt::Catch {
                error_local,
                retry_local,
                block,
            } => {
                let boundary = self.around.part;
                self.decided(boundary.as_slice(), Branch::Catch, |this| {
                    for named in [error_local, retry_local].into_iter().flatten() {
                        this.declare(ValueNode::Caught, named, None);
                    }
                    this.block(block, true, &mut Vec::new());
                });
            }
            // The rows of the walk table that aren't built yet.
            Stmt::Mock { .. }
            | Stmt::Provide(_)
            | Stmt::Setting { .. }
            | Stmt::EnvDefault { .. } => {}
            Stmt::Break | Stmt::Continue | Stmt::Style(_) | Stmt::Refused(_) | Stmt::Missing => {}
        }
    }

    /// Walks the `cleanup` of the `effect` or the `mount` `of`.
    fn cleanup(&mut self, of: StmtId, cleanup: Option<BlockId>) {
        if let Some(block) = cleanup {
            self.block_at(BodyPlace::Cleanup(of), Context::Effect, None, |this| {
                this.body(block, Gives::Nothing);
            });
        }
    }

    /// `target = value`. One like `+=` reads the old value too, and any other one only what picks the place: the `i` of
    /// `items[i].name = "a"`.
    fn assign(&mut self, target: ExprId, op: AssignOp, value: ExprId, cause: Cause) {
        let step = self.node(NodeKind::Step(StepKind::Assign), cause, None);
        let mut reads = self.reads(value);
        if op.operator().is_some() {
            self.read(target, &mut reads);
        } else {
            let mut at = target;
            while let &(Expr::Field { base, .. } | Expr::Index { base, .. }) =
                &self.of.body.exprs[at]
            {
                if let Expr::Index { index, .. } = self.of.body.exprs[at] {
                    self.made_from([index], &mut reads);
                }
                at = base;
            }
            // What isn't a value of the program has to be there to change: `dom.document.title = "Done"`.
            if at != target && self.names_the_page(at) {
                self.read(target, &mut reads);
            }
        }
        self.uses(&reads, step);
        self.writes(step, target, cause);
    }

    /// Whether `expr` is the name `dom` or that of an element.
    fn names_the_page(&self, expr: ExprId) -> bool {
        match self.of.names.expr_resolutions.get(expr) {
            Some(&Resolution::Local(local)) => {
                self.of.body.locals[local].origin == LocalOrigin::Ref
            }
            named => named == Some(&Resolution::Std(StdId::DOM)),
        }
    }

    /// Links the node with the variable that it changes, or changes a part of. One in a store, like the live value
    /// `Shop.cart`, has a node of its own at each place that names it.
    pub(super) fn writes(&mut self, node: u32, target: ExprId, cause: Cause) {
        let of = self.of;
        let mut at = target;
        while let &(Expr::Field { base, .. } | Expr::Index { base, .. }) = &of.body.exprs[at] {
            if let Some(kind @ NodeKind::Value(ValueNode::Named(Named::StoreField(..)))) =
                self.outside(at)
            {
                let ty = of.types.expr_ty.get(at).cloned();
                let to = self.node(kind, cause, ty);
                self.link(LinkKind::Writes, node, LinkEnd::Node(to), cause);
                return;
            }
            at = base;
        }
        let Some(&Resolution::Local(local)) = of.names.expr_resolutions.get(at) else {
            return;
        };
        let written = self.locals.get(local).and_then(|read| read.first());
        if let Some(Source::Node { body, node: to }) = written.map(|read| read.from) {
            let to = if body == self.here {
                LinkEnd::Node(to)
            } else {
                LinkEnd::Outer(NodeId {
                    body: self.bodies[body].graph.id.clone(),
                    index: to,
                })
            };
            self.link(LinkKind::Writes, node, to, cause);
        }
    }

    /// Walks the `else` of an `if`.
    pub(super) fn other(&mut self, other: Option<&ElseBranch>, shows: bool, reads: &mut Vec<Read>) {
        match other {
            Some(&ElseBranch::Block(block)) => self.block(block, shows, reads),
            Some(&ElseBranch::ElseIf(stmt)) => {
                laros_base::maybe_grow(|| self.stmt(stmt, shows, reads));
            }
            None => {}
        }
    }

    /// Walks a condition, and gives the nodes that decide it. A value that's chosen by it is made from it too.
    pub(super) fn tested(&mut self, cond: ExprId, chosen: &mut Vec<Read>) -> Vec<u32> {
        let mut tested = Vec::new();
        self.made_from([cond], &mut tested);
        for read in &mut tested {
            read.is_condition = true;
        }
        let by = self.nodes_of(&tested);
        chosen.append(&mut tested);
        by
    }

    /// Walks the list of a `for`, and lets its name stand for each value in it, which no field names.
    pub(super) fn items(&mut self, local: LocalId, items: ExprId) -> Vec<Read> {
        let mut list = Vec::new();
        self.made_from([items], &mut list);
        self.locals.insert(local, waited(&list));
        list
    }

    /// Walks a `match` in code, whose arms give the values of `reads`.
    pub(super) fn arms(&mut self, value: ExprId, arms: &[MatchArm], reads: &mut Vec<Read>) {
        let matched = self.reads(value);
        let by = self.nodes_of(&matched);
        let term = self.term_of(value);
        for (at, arm) in arms.iter().enumerate() {
            self.bind(arm.pat, &matched, &term);
            self.decided(&by, Branch::Arm(number(at)), |this| match arm.body {
                MatchArmBody::Expr(value) => this.read(value, reads),
                MatchArmBody::Block(block) => this.block(block, false, reads),
            });
        }
        reads.extend(matched.iter().map(Read::picking));
    }

    /// Links what the body gives with its values.
    fn give(&mut self, reads: &[Read], cause: Cause) {
        let result = self.bodies[self.here].graph.result.unwrap_or_else(|| {
            // Whatever decides about one `return`, the body has a result.
            let outer = std::mem::take(&mut self.deciding);
            let result = self.node(NodeKind::Value(ValueNode::Result), cause, None);
            self.deciding = outer;
            result
        });
        self.bodies[self.here].graph.result = Some(result);
        self.uses(reads, result);
    }
}
