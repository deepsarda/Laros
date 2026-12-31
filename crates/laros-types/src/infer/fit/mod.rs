//! Whether a value fits where it goes, and the error of one that doesn't. What a package takes and gives is in
//! [`crossing`], and a value that's wrong by one step only in [`nearly`].

mod crossing;
mod handed_on;
mod nearly;

use laros_diagnostics::messages::T010;
use laros_diagnostics::{Arg, BodyNode, Message};
use laros_hir::{Expr, ExprId, InnerBodyId, LocalId};

use crate::fits::{
    Border, FitResult, FitSite, Misfit, across, as_held, fits, is_of_javascript, is_std_named,
    passed_params, peel_pii,
};
use crate::ty::Ty;

use super::InferCtx;
use super::result::Conversion;
use super::text::written_as_text;

pub(in crate::infer) use crossing::written_parts;
pub(in crate::infer) use nearly::step_to;

impl InferCtx<'_> {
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
            let [a, e] = [actual, expected].map(|ty| self.unifier.resolve_deep(ty));
            let held = as_held(self.db, &a, &e);
            self.unifier
                .solve_vars(held.as_ref().unwrap_or(actual), expected);
        }
        let a = self.unifier.resolve_deep(actual);
        let e = self.unifier.resolve_deep(expected);
        let e = self.asked_of(expr_id, &a, e);
        if self.check_given_back(expr_id, &a, &e, site) {
            return false;
        }
        if a.contains_unknown()
            || e.contains_unknown()
            || matches!(a, Ty::Var(_))
            || matches!(e, Ty::Var(_))
        {
            // How many parameters it has is known, whatever their types are.
            return !self.emit_lambda_count(expr_id, &a, &e);
        }
        let fit = fits(self.db, &a, &e, site);
        // With everything that's in it, also a label.
        let crosses_over = !fit.is_ok() && across(self.db, &a, &e, Border::IntoDatabase).is_ok();
        let leaves = crosses_over || fit.is_ok() && self.goes_out(expr_id);
        let is_known = if crosses_over && !is_of_javascript(&e) {
            self.check_read_from_package(expr_id, &e)
        } else if leaves {
            self.check_leaving(expr_id, &a)
        } else {
            true
        };
        if !is_known {
            return false;
        }
        // It needs a reason in every package, a database's too, whatever type the package says that it takes.
        if let Some(error) = self.password_that_goes_out(expr_id, &a) {
            self.emit_expr(expr_id, error);
            return false;
        }
        let border = self.border_of(expr_id, &a, &e);
        let (a, fit) = if border == Border::IntoDatabase {
            let plain = peel_pii(&a).0.clone();
            let fit = fits(self.db, &plain, &e, site);
            (plain, fit)
        } else {
            (a, fit)
        };
        let mut misfit = Misfit::Types;
        if !fit.is_ok() {
            match across(self.db, &a, &e, border) {
                Ok(()) => {
                    self.types.crossings.insert(expr_id, e);
                    return true;
                }
                Err(why) => misfit = why,
            }
        }
        // The parameter may be a type that has labels, like the `T` of a function that takes anything. What a function
        // gives is asked already.
        if leaves
            && !matches!(e.behind_null(), Ty::Fn(_))
            && border != Border::IntoDatabase
            && self.emit_label_that_leaves(expr_id, &a, site)
        {
            return false;
        }
        match fit {
            FitResult::Exact | FitResult::Narrowed | FitResult::Unknown => true,
            FitResult::IntoUnion(path) => {
                let way = Conversion::new(path, &a, &e);
                self.types.conversions.insert(expr_id, way);
                true
            }
            FitResult::Mismatch if self.is_other_address(&a, &e) => true,
            FitResult::Mismatch => {
                let mistake = self.mistake_of_owner(expr_id, &a, &e);
                let mistake = mistake.or_else(|| self.mistake_of_handed_on(expr_id, &a, &e));
                if let Some(mistake) = mistake.or_else(|| self.mistake_of_crossing(misfit)) {
                    self.emit_expr(expr_id, mistake);
                } else {
                    self.emit_fit_error(expr_id, &a, &e, site);
                }
                false
            }
        }
    }

    /// The way of an `actual` into `expected`, if that's a union which it enters.
    fn way_into(&self, actual: &Ty, expected: &Ty) -> Option<Conversion> {
        let [actual, expected] = [actual, expected].map(|ty| self.unifier.resolve_deep(ty));
        match fits(self.db, &actual, &expected, FitSite::Normal) {
            FitResult::IntoUnion(path) => Some(Conversion::new(path, &actual, &expected)),
            FitResult::Exact | FitResult::Narrowed | FitResult::Unknown | FitResult::Mismatch => {
                None
            }
        }
    }

    /// Notes which of the `values` enter a union as a `joined`, the type that nobody wrote and that each of them fits.
    pub(in crate::infer) fn note_ways_into(
        &mut self,
        values: impl IntoIterator<Item = ExprId>,
        joined: &Ty,
    ) {
        for value in values {
            let ty = self.types.expr_ty.get(value);
            if let Some(way) = ty.and_then(|ty| self.way_into(ty, joined)) {
                self.types.conversions.insert(value, way);
            }
        }
    }

    /// Notes whether what `holder` holds, an `actual`, enters a union as a `joined`.
    pub(in crate::infer) fn note_way_of_held(&mut self, holder: ExprId, actual: &Ty, joined: &Ty) {
        if let Some(way) = self.way_into(actual, joined) {
            self.types.inner_conversions.insert(holder, way);
        }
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
        let may_be_fewer = given.is_foreign();
        let [found, given] = [written, given].map(|it| passed_params(&it.params).count());
        let is_right = found == given || may_be_fewer && found < given;
        if is_right {
            return false;
        }
        let count = |params| match params {
            0 => "no arguments".to_owned(),
            1 => "1 argument".to_owned(),
            many => format!("{many} arguments"),
        };
        self.emit_expr(
            expr_id,
            T010::LambdaParamCount {
                found: count(found),
                given: count(given),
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
        let both = written.params.iter().zip(passed_params(&given.params));
        for (&(local, _), (written, given)) in self.body.inner[lambda].params.iter().zip(both) {
            has_mistake |= written != given;
            self.check_param_type(local, written, given);
        }
        has_mistake
    }

    /// Gives the parameter `local` its error if it's `written` as another type than the one that it's `given`.
    pub(in crate::infer) fn check_param_type(&mut self, local: LocalId, written: &Ty, given: &Ty) {
        let name = &self.body.locals[local].name;
        if written == given {
            return;
        }
        let given = Arg::Ty(self.print_given(given, written));
        let written = Arg::Ty(self.print_ty(written));
        let name = name.clone();
        let mistake = T010::LambdaParam {
            name,
            written,
            given,
        };
        self.emit_at_node(BodyNode::Local(local.into_raw()), mistake);
    }

    /// The error of an `actual` that only its label keeps from being an `expected`.
    pub(in crate::infer) fn mistake_of_label(
        &self,
        actual: &Ty,
        expected: &Ty,
        site: FitSite,
    ) -> Option<Message> {
        let Ty::Pii(inner) = actual else {
            return None;
        };
        let is_right = fits(self.db, inner, expected, site).is_ok()
            || across(self.db, inner, expected, Border::Anywhere).is_ok();
        let inner = Arg::Ty(self.print_ty(inner));
        is_right.then(|| T010::LabelNeedsReveal { inner }.into())
    }

    pub(in crate::infer) fn emit_fit_error(
        &mut self,
        expr_id: ExprId,
        actual: &Ty,
        expected: &Ty,
        site: FitSite,
    ) {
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

        let may_be_null = matches!(expected, Ty::Nullable(_));
        let does = |this: &Self, value: &Ty| {
            this.is_taken(expr_id, value, expected, site)
                || (!may_be_null && step_to(value, expected).is_some())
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
