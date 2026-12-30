//! Finalization (`into_result`), `fits` recording, and diagnostic emission helpers for [`InferCtx`].

use laros_base::{ArenaMap, Name};
use laros_diagnostics::messages::{T010, T017};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, ItemPart, Message};
use laros_hir::{ElementId, Expr, ExprId, InnerBodyId, PatId, StmtId, TypeRef};

use crate::fits::{FitResult, FitSite, crosses, fits, is_std_named, label_in, peel_pii};
use crate::ty::Ty;

use super::InferCtx;
use super::narrow::{Narrowed, Narrowing};
use super::result::{BodyTypes, CatchBlockInfo, Conversion, PlainTrySite};
use super::text::written_as_text;

impl InferCtx<'_> {
    /// What the walk through one body found out: finalizes every type-bearing field in `InferCtx`, so zero
    /// [`Ty::Var`] ever escapes [`BodyTypes`].
    pub(in crate::infer) fn into_result(
        mut self,
    ) -> (BodyTypes, Vec<CatchBlockInfo>, Vec<Diagnostic>) {
        let instantiations = self.instantiate();
        let Self {
            db: _,
            item: _,
            body_ref: _,
            body: _,
            res: _,
            body_kinds: _,
            around: _,
            inner_functions: _,
            local_ty,
            local_mut: _,
            nulls_of_chain: _,
            target_steps: _,
            local_lifetime: _,
            local_task_uses: _,
            expr_ty,
            read_alone: _,
            unknown_exprs: _,
            pat_ty,
            cases,
            pat_cases,
            members,
            conversions,
            error_conversions,
            read_out_of,
            crossings,
            narrowings,
            generic_uses: _,
            tag_type_args,
            catch_blocks,
            plain_try_sites,
            unifier,
            narrow: _,
            assigned: _,
            failing_calls: _,
            field_reads,
            may_throw: _,
            joined: _,
            handlers: _,
            scope: _,
            choice: _,
            unused: _,
            self_ty: _,
            diagnostics,
        } = self;

        let mut final_expr_ty = ArenaMap::new();
        for (id, ty) in expr_ty.iter() {
            final_expr_ty.insert(id, unifier.finalize_ty(ty));
        }
        let mut final_pat_ty = ArenaMap::new();
        for (id, ty) in pat_ty.iter() {
            final_pat_ty.insert(id, unifier.finalize_ty(ty));
        }
        let mut final_local_ty = ArenaMap::new();
        for (id, ty) in local_ty.iter() {
            final_local_ty.insert(id, unifier.finalize_ty(ty));
        }
        let crossings = crossings.into_iter();
        let final_crossings = crossings
            .map(|(id, ty)| (id, unifier.finalize_ty(&ty)))
            .collect();
        let final_narrowings = narrowings
            .into_iter()
            .map(|(id, n)| {
                (
                    id,
                    Narrowing {
                        if_true: n
                            .if_true
                            .into_iter()
                            .map(|(p, nr)| {
                                (
                                    p,
                                    Narrowed {
                                        ty: unifier.finalize_ty(&nr.ty),
                                        case: nr.case,
                                    },
                                )
                            })
                            .collect(),
                        if_false: n
                            .if_false
                            .into_iter()
                            .map(|(p, nr)| {
                                (
                                    p,
                                    Narrowed {
                                        ty: unifier.finalize_ty(&nr.ty),
                                        case: nr.case,
                                    },
                                )
                            })
                            .collect(),
                    },
                )
            })
            .collect();
        let final_tag_type_args = tag_type_args
            .into_iter()
            .map(|(id, tys)| (id, tys.iter().map(|ty| unifier.finalize_ty(ty)).collect()))
            .collect();
        let final_plain_try_sites = plain_try_sites
            .into_iter()
            .map(|site| PlainTrySite {
                try_expr: site.try_expr,
                operand_expr: site.operand_expr,
                value_ty: unifier.finalize_ty(&site.value_ty),
            })
            .collect();

        let types = BodyTypes {
            expr_ty: final_expr_ty,
            pat_ty: final_pat_ty,
            local_ty: final_local_ty,
            cases,
            pat_cases,
            members,
            conversions,
            error_conversions,
            read_out_of,
            crossings: final_crossings,
            narrowings: final_narrowings,
            instantiations,
            tag_type_args: final_tag_type_args,
            plain_try_sites: final_plain_try_sites,
            field_reads,
        };
        (types, catch_blocks, diagnostics)
    }

    /// Records an error at an expression. Every error at one goes through here, so none is ever at an
    /// [`Expr::Missing`]: that may have no place in the text, and the parser has already said what's missing.
    pub(in crate::infer) fn emit_expr(&mut self, expr_id: ExprId, msg: impl Into<Message>) {
        if matches!(self.body.exprs[expr_id], Expr::Missing) {
            return;
        }
        self.diagnostics.push(Diagnostic::new(
            msg,
            Anchor::Body {
                body: self.body_ref.clone(),
                node: BodyNode::Expr(expr_id.into_raw()),
            },
        ));
    }

    /// The code of an expression, for a message that names it.
    pub(in crate::infer) fn quote(&self, expr_id: ExprId) -> Arg {
        Arg::Quote(Anchor::Body {
            body: self.body_ref.clone(),
            node: BodyNode::Expr(expr_id.into_raw()),
        })
    }

    pub(in crate::infer) fn emit_pat(&mut self, pat_id: PatId, msg: impl Into<Message>) {
        self.diagnostics.push(Diagnostic::new(
            msg,
            Anchor::Body {
                body: self.body_ref.clone(),
                node: BodyNode::Pat(pat_id.into_raw()),
            },
        ));
    }

    pub(in crate::infer) fn emit_stmt(&mut self, stmt_id: StmtId, msg: impl Into<Message>) {
        self.diagnostics.push(Diagnostic::new(
            msg,
            Anchor::Body {
                body: self.body_ref.clone(),
                node: BodyNode::Stmt(stmt_id.into_raw()),
            },
        ));
    }

    pub(in crate::infer) fn emit_element_attr(
        &mut self,
        elem_id: ElementId,
        attr_idx: u32,
        msg: impl Into<Message>,
    ) {
        self.diagnostics.push(Diagnostic::new(
            msg,
            Anchor::Body {
                body: self.body_ref.clone(),
                node: BodyNode::AttrName {
                    element: elem_id.into_raw(),
                    attr: attr_idx,
                },
            },
        ));
    }

    pub(in crate::infer) fn emit_element(&mut self, elem_id: ElementId, msg: impl Into<Message>) {
        self.diagnostics.push(Diagnostic::new(
            msg,
            Anchor::Body {
                body: self.body_ref.clone(),
                node: BodyNode::ElementName(elem_id.into_raw()),
            },
        ));
    }

    pub(in crate::infer) fn emit_item_missing_return(&mut self, expected: &Ty) {
        self.diagnostics.push(Diagnostic::new(
            T017::MissingReturn {
                expected: Arg::Ty(self.print_ty(expected)),
            },
            Anchor::Item {
                item: self.item.clone(),
                part: ItemPart::Name,
            },
        ));
    }

    pub(in crate::infer) fn check_fit_and_record(
        &mut self,
        expr_id: ExprId,
        actual: &Ty,
        expected: &Ty,
        site: FitSite,
    ) -> bool {
        // Solve any `InferVar`s structurally first, then ALWAYS validate via `fits` on the
        // resolved types so outer constructor mismatches (e.g. `string x = []`, `string x = Set()`)
        // as well as `FitSite`, invariance, and rule-9 conversions are never bypassed.
        if actual.contains_var() || expected.contains_var() {
            self.unifier.solve_vars(actual, expected);
        }
        let a = self.unifier.resolve_deep(actual);
        let e = self.unifier.resolve_deep(expected);
        if a.contains_unknown()
            || e.contains_unknown()
            || matches!(a, Ty::Var(_))
            || matches!(e, Ty::Var(_))
        {
            // How many parameters it has is known, whatever their types are.
            return !self.emit_lambda_count(expr_id, &a, &e);
        }
        // It needs a reason in every package, a database's too, whatever type the package says that it takes.
        if self.joined.contains(&expr_id) && is_std_named(a.behind_null(), "Password") {
            self.emit_expr(expr_id, T010::PasswordToPackage {});
            return false;
        }
        // A database's package may read a `Pii`.
        let takes_labels = self.goes_to_the_database(expr_id);
        let a = if takes_labels {
            peel_pii(&a).0.clone()
        } else {
            a
        };
        if crosses(self.db, &a, &e, takes_labels) {
            self.crossings.insert(expr_id, e);
            return true;
        }
        let fit = fits(self.db, &a, &e, site);
        // The parameter of a package may be a type that has labels, like the `T` of a function that takes anything.
        let leaves =
            crosses(self.db, &a, &e, true) || (fit.is_ok() && self.joined.contains(&expr_id));
        if leaves && !takes_labels && self.emit_label_that_leaves(expr_id, &a, site) {
            return false;
        }
        match fit {
            FitResult::Exact | FitResult::Narrowed | FitResult::Unknown => true,
            FitResult::IntoUnion(path) => {
                let behind_null = matches!(a, Ty::Nullable(_)) && matches!(e, Ty::Nullable(_));
                self.conversions
                    .insert(expr_id, Conversion { path, behind_null });
                true
            }
            FitResult::Mismatch if self.is_other_address(&a, &e) => true,
            FitResult::Mismatch => {
                self.emit_fit_error(expr_id, &a, &e, site);
                false
            }
        }
    }

    /// Gives the error of a value that leaves Laros with a label in it. `false` where it has none.
    fn emit_label_that_leaves(&mut self, expr_id: ExprId, ty: &Ty, site: FitSite) -> bool {
        let Some((path, label)) = label_in(self.db, ty) else {
            return false;
        };
        if path.is_empty() {
            let plain = if let Ty::Fn(function) = ty {
                Ty::func(function.params.clone(), function.ret.without_labels())
            } else {
                ty.without_labels()
            };
            self.emit_fit_error(expr_id, ty, &plain, site);
            return true;
        }
        let path: Vec<&str> = path.iter().map(Name::as_str).collect();
        self.emit_expr(
            expr_id,
            T010::LabelInside {
                ty: Arg::Ty(self.print_ty(ty)),
                label: Arg::Ty(self.print_ty(&label)),
                field: path.join("."),
            },
        );
        true
    }

    /// Whether `value` is a lambda that leaves off the type of a parameter, which is an error.
    pub(super) fn has_param_without_type(&self, value: ExprId) -> bool {
        let Expr::Lambda(lambda) = self.body.exprs[value] else {
            return false;
        };
        let mut types = self.body.inner[lambda].params.iter().map(|&(_, ty)| ty);
        types.any(|ty| matches!(self.body.types[ty], TypeRef::Missing))
    }

    /// Gives the error of a lambda that has more or fewer parameters than it's called with. `false` where it has as
    /// many, or where no function is expected.
    fn emit_lambda_count(&mut self, expr_id: ExprId, actual: &Ty, expected: &Ty) -> bool {
        if !matches!(self.body.exprs[expr_id], Expr::Lambda(_)) {
            return false;
        }
        let (Ty::Fn(written), Ty::Fn(given)) = (actual, expected.behind_null()) else {
            return false;
        };
        // One without a type has its error, so what's written may be meant otherwise.
        if self.has_param_without_type(expr_id) || written.params.len() == given.params.len() {
            return false;
        }
        let count = |params: &[Ty]| match params.len() {
            0 => "no arguments".to_owned(),
            1 => "1 argument".to_owned(),
            many => format!("{many} arguments"),
        };
        self.emit_expr(
            expr_id,
            T010::LambdaParamCount {
                found: count(&written.params),
                given: count(&given.params),
            },
        );
        true
    }

    /// Gives the error of a lambda that doesn't have the parameters it's called with. `false` where it
    /// has them, or where no function is expected.
    fn emit_lambda_params(
        &mut self,
        expr_id: ExprId,
        lambda: InnerBodyId,
        actual: &Ty,
        expected: &Ty,
    ) -> bool {
        if self.emit_lambda_count(expr_id, actual, expected) {
            return true;
        }
        let (Ty::Fn(written), Ty::Fn(given)) = (actual, expected.behind_null()) else {
            return false;
        };
        let mut has_mistake = false;
        let both = written.params.iter().zip(&given.params);
        for (&(local, _), (written, given)) in self.body.inner[lambda].params.iter().zip(both) {
            if written == given {
                continue;
            }
            has_mistake = true;
            let name = &self.body.locals[local].name;
            // One without a name has its error, and no place for another.
            if name.is_missing() {
                continue;
            }
            self.diagnostics.push(Diagnostic::new(
                T010::LambdaParam {
                    name: name.clone(),
                    written: Arg::Ty(self.print_ty(written)),
                    given: Arg::Ty(self.print_ty(given)),
                },
                Anchor::Body {
                    body: self.body_ref.clone(),
                    node: BodyNode::Local(local.into_raw()),
                },
            ));
        }
        has_mistake
    }

    /// The error of an `actual` that only its label keeps from being an `expected`.
    pub(super) fn mistake_of_label(
        &self,
        actual: &Ty,
        expected: &Ty,
        site: FitSite,
    ) -> Option<Message> {
        let Ty::Pii(inner) = actual else {
            return None;
        };
        let is_right = fits(self.db, inner, expected, site).is_ok()
            || crosses(self.db, inner, expected, false);
        let inner = Arg::Ty(self.print_ty(inner));
        is_right.then(|| T010::LabelNeedsReveal { inner }.into())
    }

    fn emit_fit_error(&mut self, expr_id: ExprId, actual: &Ty, expected: &Ty, site: FitSite) {
        if let Some(mistake) = self.mistake_of_label(actual, expected, site) {
            self.emit_expr(expr_id, mistake);
            return;
        }
        if let (Ty::Nullable(actual), Ty::Nullable(expected)) = (actual, expected)
            && let Ty::Pii(inner) = actual.as_ref()
            && fits(self.db, inner, expected, site).is_ok()
        {
            let inner = Arg::Ty(self.print_ty(inner));
            self.emit_expr(expr_id, T010::LabelBehindNull { inner });
            return;
        }

        if let Expr::Lambda(lambda) = self.body.exprs[expr_id]
            && self.emit_lambda_params(expr_id, lambda, actual, expected)
        {
            return;
        }

        // A test took the `null` away, but it says nothing here any more.
        if let Ty::Nullable(inner) = actual
            && fits(self.db, inner, expected, site).is_ok()
            && self.check_narrowing_ended_diagnostic(expr_id, expr_id)
        {
            return;
        }

        if let (Ty::Fn(a), Ty::Fn(b)) = (actual, expected)
            && a.params == b.params
            && let FitResult::IntoUnion(path) = fits(self.db, &a.ret, &b.ret, FitSite::Normal)
            && let Some((union_def, _)) = path.first()
        {
            self.emit_expr(
                expr_id,
                T010::FnReturnUnion {
                    found: Arg::Ty(self.print_ty(&a.ret)),
                    expected: Arg::Ty(self.print_ty(&b.ret)),
                    r#union: Arg::Ty(union_def.name().into()),
                },
            );
            return;
        }

        if site == FitSite::InsidePackageTypeArg
            && fits(self.db, actual, expected, FitSite::Normal)
                .conversion_path()
                .is_some()
        {
            self.emit_expr(
                expr_id,
                T010::PkgTypeArgUnion {
                    found: Arg::Ty(self.print_ty(actual)),
                    expected: Arg::Ty(self.print_ty(expected)),
                },
            );
            return;
        }

        let does = |this: &Self, value: &Ty| {
            fits(this.db, value, expected, site).is_ok() || crosses(this.db, value, expected, false)
        };
        if let Some(message) = self.held_inside(actual, does) {
            self.emit_expr(expr_id, message);
            return;
        }

        if is_std_named(expected.behind_null(), "Link") {
            if let Some(mistake) = self.mistake_of_address(actual) {
                self.emit_expr(expr_id, mistake);
                return;
            }
            let written = actual.behind_null();
            if *written == Ty::STRING || is_std_named(written, "Url") {
                let found = Arg::Ty(self.print_ty(actual));
                self.emit_expr(expr_id, T010::StringForLink { found });
                return;
            }
        }
        // Each of them reads a text while the app runs, except for a role.
        let has_parse = written_as_text(expected).filter(|&name| name != "AriaRole");
        if *actual.behind_null() == Ty::STRING
            && let Some(name) = has_parse
        {
            let (found, expected) = (Arg::Ty(self.print_ty(actual)), Arg::Ty(name.into()));
            self.emit_expr(expr_id, T010::StringForText { found, expected });
            return;
        }

        self.emit_mismatch(expr_id, actual, expected, site);
    }
}
