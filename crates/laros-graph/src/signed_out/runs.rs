//! Which code of a block can run while nobody is signed in. What a test says of a value is the type checker's word, so
//! nothing in here decides by itself what narrows.

use std::collections::{BTreeSet, HashMap, HashSet};

use laros_base::{ItemKey, Name};
use laros_hir::visit::{BodyVisitor, walk_element, walk_expr, walk_inner_body, walk_stmt};
use laros_hir::{
    BinaryOp, BlockRole, Body, ElementId, ElseBranch, Expr, ExprId, InnerBodyId, LocalId,
    MatchArmBody, Resolution, Stmt, StmtId, ValueKind,
};
use laros_types::decl::Runs;
use laros_types::{DeclDb, ForAGuest, ItemSignatureKind, Narrowed, Place, PlaceRoot, Ty};

use crate::body_graph::{Origin, TypedBody};

/// What of a block runs while nobody is signed in, and what it gives then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestRun {
    /// Whether the item takes a value that's `null` then.
    pub fixes: bool,
    /// The values that it may give, without those that are `null`.
    pub given: Vec<ExprId>,
    /// The code that can't run.
    never: HashSet<Origin>,
    /// The values that are surely `null`.
    nulls: HashSet<ExprId>,
    /// What each constant is set to.
    constants: HashMap<LocalId, ExprId>,
}

impl GuestRun {
    #[must_use]
    pub fn can_run(&self, code: Origin) -> bool {
        !self.never.contains(&code)
    }

    /// Whether `value` is surely `null`: `Viewer`, `Viewer?.name`, or a constant that can only be set to such a value.
    #[must_use]
    pub fn is_null(&self, value: ExprId) -> bool {
        self.nulls.contains(&value)
    }

    /// What the constant `local` is set to.
    pub(super) fn set_to(&self, local: LocalId) -> Option<ExprId> {
        self.constants.get(&local).copied()
    }

    /// Each value that `value` may turn out to be, without a `null` and what's in code that can't run.
    pub(super) fn values_of(&self, of: TypedBody<'_>, value: ExprId) -> Vec<ExprId> {
        let mut values = of.body.values_of(value);
        values.retain(|&value| {
            let leaves = of.types.expr_ty.get(value) == Some(&Ty::Never);
            self.can_run(Origin::Expr(value)) && !leaves && !self.is_null(value)
        });
        values
    }
}

/// Follows the block `of` the declaration `item` while nobody is signed in.
#[must_use]
pub fn guest_run(db: &dyn DeclDb, item: &ItemKey, of: TypedBody<'_>) -> GuestRun {
    follow(of, Visitor::of(db, item).names_in(of.body))
}

/// Follows the block `of` while there's no `value`, which is one of its `uses`: an `Admin` where the caller is none. What
/// can't run then may count on one.
#[must_use]
pub fn run_without(of: TypedBody<'_>, value: &ItemKey) -> GuestRun {
    follow(of, [PlaceRoot::Item(value.clone())].into())
}

/// Follows the block `of` while the values of `names` are `null`.
fn follow(of: TypedBody<'_>, names: BTreeSet<PlaceRoot>) -> GuestRun {
    let body = of.body;
    let mut walk = Walk {
        of,
        run: GuestRun {
            fixes: !names.is_empty(),
            given: Vec::new(),
            never: HashSet::new(),
            nulls: HashSet::new(),
            constants: HashMap::new(),
        },
        names,
        runs: true,
        is_inside: false,
    };
    walk.visit_block(body, body.root);
    if body.blocks[body.root].role == BlockRole::Value {
        for value in body.given_by_block(body.root) {
            walk.give(value);
        }
    }
    walk.run
}

/// What a declaration takes that's `null` while nobody is signed in.
pub(super) struct Visitor {
    /// The types in its `uses`.
    used: Vec<ItemKey>,
    /// Its parameters, by their places and names.
    pub(super) params: Vec<(usize, Name)>,
}

impl Visitor {
    pub(super) fn of(db: &dyn DeclDb, item: &ItemKey) -> Self {
        let signature = db.signature(item);
        let signed_in = db.signed_in();
        let is_null = |ty: &Ty| {
            matches!(ty, Ty::Nullable(_)) && signed_in.for_a_guest(ty) == Some(ForAGuest::Null)
        };
        let (_, uses) = signature.requires_and_uses();
        let used = uses.iter().filter(|ty| is_null(ty)).filter_map(|ty| {
            let Ty::Adt(value) = ty.behind_null() else {
                return None;
            };
            value.def.as_item().cloned()
        });
        // What the browser sends to an exposed function doesn't say who's signed in.
        let params: &[_] = if let ItemSignatureKind::Function(function) = &signature.kind
            && function.runs != Runs::Exposed
        {
            &function.params
        } else {
            &[]
        };
        let params = params
            .iter()
            .enumerate()
            .filter(|(_, it)| is_null(&it.ty.without_owner()));
        Self {
            used: used.collect(),
            params: params.map(|(at, it)| (at, it.name.clone())).collect(),
        }
    }

    pub(super) fn is_none(&self) -> bool {
        self.used.is_empty() && self.params.is_empty()
    }

    /// The names that they have in `body`, the declaration's own.
    fn names_in(self, body: &Body) -> BTreeSet<PlaceRoot> {
        let params = self
            .params
            .iter()
            .filter_map(|&(at, _)| body.params.get(at));
        let params = params.map(|&param| PlaceRoot::Local(param));
        let used = self.used.into_iter().map(PlaceRoot::Item);
        used.chain(params).collect()
    }
}

struct Walk<'a> {
    of: TypedBody<'a>,
    run: GuestRun,
    /// The names whose value is `null`.
    names: BTreeSet<PlaceRoot>,
    /// Whether the code that's being walked can run.
    runs: bool,
    /// Whether it stands in a function or a lambda of the block, whose `return` isn't the block's.
    is_inside: bool,
}

impl Walk<'_> {
    fn mark(&mut self, code: Origin) {
        if !self.runs {
            self.run.never.insert(code);
        }
    }

    fn give(&mut self, value: ExprId) {
        let values = self.run.values_of(self.of, value);
        self.run.given.extend(values);
    }

    /// Walks code that can run if `runs` says so, and gives whether code gets to its end.
    fn branch(&mut self, runs: bool, walk: impl FnOnce(&mut Self)) -> bool {
        self.runs = runs;
        walk(self);
        self.runs
    }

    /// Walks the test `cond`, then the code for where it's true and that for where it's false.
    fn either(
        &mut self,
        cond: ExprId,
        if_true: impl FnOnce(&mut Self),
        if_false: impl FnOnce(&mut Self),
    ) {
        self.visit_expr(self.of.body, cond);
        let says = self.of.types.narrowings.get(&cond);
        let [first, second] = says.map_or([self.runs; 2], |says| {
            [&says.if_true, &says.if_false].map(|says| self.runs && !self.needs_a_visitor(says))
        });
        let first = self.branch(first, if_true);
        let second = self.branch(second, if_false);
        self.runs = first || second;
    }

    /// Whether what a test `says` holds only where somebody is signed in.
    fn needs_a_visitor(&self, says: &[(Place, Narrowed)]) -> bool {
        says.iter().any(|(place, narrowed)| {
            let may_be_null = matches!(narrowed.ty, Ty::Nullable(_) | Ty::Unknown);
            !may_be_null && place.fields.is_empty() && self.names.contains(&place.root)
        })
    }

    fn stmt(&mut self, body: &Body, stmt: StmtId) {
        self.mark(Origin::Stmt(stmt));
        let runs = self.runs;
        let written = &body.stmts[stmt];
        if let Stmt::If {
            cond,
            then_block,
            else_branch,
        } = written
        {
            self.either(
                *cond,
                |this| this.visit_block(body, *then_block),
                |this| match else_branch {
                    Some(ElseBranch::Block(block)) => this.visit_block(body, *block),
                    Some(ElseBranch::ElseIf(next)) => this.visit_stmt(body, *next),
                    None => {}
                },
            );
            return;
        }
        if let &Stmt::While { cond, body: block } = written {
            self.either(cond, |this| this.visit_block(body, block), |_| {});
        } else {
            walk_stmt(self, body, stmt);
        }
        if let &Stmt::Value {
            kind, local, init, ..
        } = written
        {
            self.mark(Origin::Local(local));
            if let Some(init) = init.filter(|_| kind == ValueKind::Const) {
                self.run.constants.insert(local, init);
                if self.run.values_of(self.of, init).is_empty() {
                    self.names.insert(PlaceRoot::Local(local));
                }
            }
        } else if let &Stmt::Return(Some(value)) = written {
            if !self.is_inside {
                self.give(value);
            }
        } else if matches!(
            written,
            Stmt::For { .. }
                | Stmt::While { .. }
                | Stmt::Catch { .. }
                | Stmt::Mount { .. }
                | Stmt::Effect { .. }
                | Stmt::AfterResponse(_)
        ) {
            // The code behind it runs, however often it goes round, and whatever happens in it.
            self.runs = runs;
        }
        self.runs &= !matches!(written, Stmt::Return(_) | Stmt::Break | Stmt::Continue);
    }

    fn expr(&mut self, body: &Body, expr: ExprId) {
        self.mark(Origin::Expr(expr));
        let runs = self.runs;
        let written = &body.exprs[expr];
        if let &Expr::If {
            cond,
            then_expr,
            else_expr,
        } = written
        {
            self.either(
                cond,
                |this| this.visit_expr(body, then_expr),
                |this| this.visit_expr(body, else_expr),
            );
            return;
        }
        if let Expr::Match { value, arms, .. } = written {
            self.visit_expr(body, *value);
            let runs = self.runs;
            let mut ends = false;
            for arm in arms {
                let says = self.of.types.arm_narrowings.get(&arm.pat);
                let is_ruled_out = says.is_some_and(|says| self.needs_a_visitor(says));
                ends |= self.branch(runs && !is_ruled_out, |this| match arm.body {
                    MatchArmBody::Expr(value) => this.visit_expr(body, value),
                    MatchArmBody::Block(block) => this.visit_block(body, block),
                });
            }
            self.runs = ends;
            return;
        }
        if let &Expr::Binary {
            op: BinaryOp::And,
            lhs,
            rhs,
        } = written
        {
            self.either(lhs, |this| this.visit_expr(body, rhs), |_| {});
        } else if let &Expr::Binary {
            op: BinaryOp::Or,
            lhs,
            rhs,
        } = written
        {
            self.either(lhs, |_| {}, |this| this.visit_expr(body, rhs));
        } else if let Expr::Call { callee, args, .. } = written {
            self.visit_expr(body, *callee);
            self.runs &= !self.is_skipped(body, *callee);
            self.mark(Origin::Expr(expr));
            for arg in args {
                self.visit_expr(body, arg.value);
            }
        } else {
            walk_expr(self, body, expr);
        }
        if matches!(
            written,
            Expr::Timer { .. }
                | Expr::Binary {
                    op: BinaryOp::Nullish,
                    ..
                }
        ) {
            self.runs = runs;
        }
        if self.finds_null(body, expr) {
            self.run.nulls.insert(expr);
            self.runs = runs;
        }
        self.runs &= self.of.types.expr_ty.get(expr) != Some(&Ty::Never);
    }

    /// Whether `expr` is surely `null`: a name that is, or a chain that a `?.` behind such a value ends.
    fn finds_null(&self, body: &Body, expr: ExprId) -> bool {
        let written = &body.exprs[expr];
        if let Expr::Path(_) = written {
            let name = match self.of.names.expr_resolutions.get(expr) {
                Some(&Resolution::Local(local)) => PlaceRoot::Local(local),
                Some(Resolution::Item(item)) => PlaceRoot::Item(item.clone()),
                _ => return false,
            };
            self.names.contains(&name)
        } else if let &(Expr::ChainEnd(inner)
        | Expr::Try(inner)
        | Expr::Field {
            base: inner,
            optional: true,
            ..
        }) = written
        {
            self.run.is_null(inner)
        } else if let &(Expr::Field { base: inner, .. }
        | Expr::Index { base: inner, .. }
        | Expr::Call { callee: inner, .. }) = written
        {
            self.is_skipped(body, inner)
        } else {
            *written == Expr::Null
        }
    }

    /// Whether what stands behind `inner` in its chain never runs, since a `?.` in `inner` finds `null`.
    fn is_skipped(&self, body: &Body, inner: ExprId) -> bool {
        let is_link = matches!(
            body.exprs[inner],
            Expr::Field { .. } | Expr::Index { .. } | Expr::Call { .. }
        );
        is_link && self.run.is_null(inner)
    }
}

impl BodyVisitor for Walk<'_> {
    fn visit_stmt(&mut self, body: &Body, stmt: StmtId) {
        laros_base::maybe_grow(|| self.stmt(body, stmt));
    }

    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        laros_base::maybe_grow(|| self.expr(body, expr));
    }

    fn visit_element(&mut self, body: &Body, element: ElementId) {
        self.mark(Origin::Element(element));
        for (at, _) in (0..).zip(&body.elements[element].attrs) {
            self.mark(Origin::Attr(element, at));
        }
        walk_element(self, body, element);
    }

    fn visit_inner_body(&mut self, body: &Body, inner: InnerBodyId) {
        let of = &body.inner[inner];
        for local in of.params.iter().map(|&(param, _)| param).chain(of.local) {
            self.mark(Origin::Local(local));
        }
        let outer = (self.runs, self.is_inside);
        self.is_inside = true;
        walk_inner_body(self, body, inner);
        (self.runs, self.is_inside) = outer;
    }
}
