//! Which code of a block can run while nobody is signed in. What a test says of a value is the type checker's word, so
//! nothing in here decides by itself what narrows.

use std::collections::{BTreeSet, HashSet};

use laros_base::ItemKey;
use laros_hir::visit::{BodyVisitor, walk_element, walk_expr, walk_inner_body, walk_stmt};
use laros_hir::{BinaryOp, Body, ElementId, ElseBranch, Expr, ExprId, InnerBodyId, Stmt, StmtId};
use laros_types::decl::Runs;
use laros_types::{DeclDb, ForAGuest, ItemSignatureKind, Narrowed, Place, PlaceRoot, Ty};

use crate::body_graph::{Origin, TypedBody};

/// What of a block runs while nobody is signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestRun {
    /// Whether the item takes a value that's `null` then.
    pub fixes: bool,
    /// The code that can't run.
    never: HashSet<Origin>,
}

impl GuestRun {
    #[must_use]
    pub fn can_run(&self, code: Origin) -> bool {
        !self.never.contains(&code)
    }
}

/// Follows the block `of` the declaration `item` while nobody is signed in.
#[must_use]
pub fn guest_run(db: &dyn DeclDb, item: &ItemKey, of: TypedBody<'_>) -> GuestRun {
    let names = names_of(db, item, of);
    let body = of.body;
    let mut walk = Walk {
        of,
        run: GuestRun {
            fixes: !names.is_empty(),
            never: HashSet::new(),
        },
        names,
        runs: true,
    };
    walk.visit_block(body, body.root);
    walk.run
}

/// The names in `item` whose value is `null` while nobody is signed in: the types in its `uses`, and the parameters
/// that get such a value.
fn names_of(db: &dyn DeclDb, item: &ItemKey, of: TypedBody<'_>) -> BTreeSet<PlaceRoot> {
    let signature = db.signature(item);
    let signed_in = db.signed_in();
    let is_visitor = |ty: &Ty| {
        matches!(ty, Ty::Nullable(_)) && signed_in.for_a_guest(ty) == Some(ForAGuest::Null)
    };
    let (_, uses) = signature.requires_and_uses();
    let used = uses.iter().filter(|ty| is_visitor(ty));
    let used = used.filter_map(|ty| {
        let Ty::Adt(value) = ty.behind_null() else {
            return None;
        };
        value.def.as_item().cloned().map(PlaceRoot::Item)
    });
    // What the browser sends to an exposed function doesn't say who's signed in.
    let is_sent = matches!(
        &signature.kind,
        ItemSignatureKind::Function(function) if function.runs == Runs::Exposed
    );
    let params = of.body.params.iter().filter(|&&param| {
        let ty = of.types.local_ty.get(param);
        !is_sent && ty.is_some_and(is_visitor)
    });
    let params = params.map(|&param| PlaceRoot::Local(param));
    used.chain(params).collect()
}

struct Walk<'a> {
    of: TypedBody<'a>,
    run: GuestRun,
    /// The names whose value is `null`.
    names: BTreeSet<PlaceRoot>,
    /// Whether the code that's being walked can run.
    runs: bool,
}

impl Walk<'_> {
    fn mark(&mut self, code: Origin) {
        if !self.runs {
            self.run.never.insert(code);
        }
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
        if let &Stmt::Value { local, .. } = written {
            self.mark(Origin::Local(local));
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
        walk_expr(self, body, expr);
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
        self.runs &= self.of.types.expr_ty.get(expr) != Some(&Ty::Never);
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
        let runs = self.runs;
        walk_inner_body(self, body, inner);
        self.runs = runs;
    }
}
