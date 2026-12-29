//! Bidirectional expression typing (`check_expr` / `type_expr`): literals, paths, bare cases,
//! `null`, `raise`/`notFound`, indexing, strings, and timers.

mod collections;
mod control;
mod is_try;
mod ops;
mod units;

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T011, T014, T018, T022, T024};
use laros_hir::{Expr, ExprId, Literal, Resolution, StrPart, TimerKind};

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::fits::{FitSite, as_list_ty, is_text_value, peel_pii, std_adt_named};
use crate::ty::{Prim, Ty, TypeDefId};

use super::InferCtx;
use super::assign::{Code, StepUse};
use super::narrow::{NarrowLifetime, Place};

impl InferCtx<'_> {
    /// Checks `expr_id` against `expected` at `site`, propagating `expected` downward and
    /// recording rule-9 union conversions.
    pub(super) fn check_expr(&mut self, expr_id: ExprId, expected: &Ty, site: FitSite) -> Ty {
        let exp = self.unifier.resolve_deep(expected);
        let actual = self.type_expr(expr_id, Some(&exp));
        self.check_fit_and_record(expr_id, &actual, &exp, site);
        self.record_expr_ty(expr_id, actual.clone());
        actual
    }

    /// Checks `expr_id` against the `expected` type, or asks for its own where nothing expects one.
    pub(super) fn type_or_check(&mut self, expr_id: ExprId, expected: Option<&Ty>) -> Ty {
        match expected {
            Some(expected) => self.check_expr(expr_id, expected, FitSite::Normal),
            None => self.type_expr(expr_id, None),
        }
    }

    /// Synthesizes (or checks using optional `expected` context) the type of `expr_id`.
    pub(super) fn type_expr(&mut self, expr_id: ExprId, expected: Option<&Ty>) -> Ty {
        laros_base::maybe_grow(|| {
            let ty = self.type_expr_inner(expr_id, expected);
            self.record_expr_ty(expr_id, ty)
        })
    }

    fn type_expr_inner(&mut self, expr_id: ExprId, expected: Option<&Ty>) -> Ty {
        let expr = self.body.exprs[expr_id].clone();
        match expr {
            Expr::Missing | Expr::Refused { .. } => Ty::Unknown,
            Expr::Lit(lit) => self.type_lit(lit, expected),
            Expr::Null => self.type_null(expr_id, expected),
            Expr::Nothing => std_adt_named("Markup", []),
            Expr::NotFound => {
                if !self.scope.in_component {
                    self.emit_expr(expr_id, T018::RaiseOutsideComponent {});
                }
                Ty::Never
            }
            Expr::Raise(opt_val) => {
                if !self.scope.in_component {
                    self.emit_expr(expr_id, T018::RaiseOutsideComponent {});
                }
                if let Some(val) = opt_val {
                    let vty = self.type_expr(val, None);
                    let vr = self.unifier.resolve_deep(&vty);
                    if !vr.contains_unknown()
                        && !matches!(&vr, Ty::Adt(adt) if adt.def.is_std_named("RequestError"))
                    {
                        self.emit_expr(
                            val,
                            T018::RaiseWrongType {
                                found: Arg::Ty(self.print_ty(&vr)),
                            },
                        );
                    }
                }
                Ty::Never
            }
            Expr::SelfValue => self.self_ty.clone().unwrap_or(Ty::Unknown),
            Expr::Path(path) => self.type_path(expr_id, &path, expected),
            Expr::Call {
                callee,
                type_args,
                args,
            } => self.type_call(expr_id, callee, &type_args, &args, expected),
            Expr::Field {
                base,
                name,
                optional,
            } => self.type_field_access(expr_id, base, &name, optional),
            Expr::Index { base, index } => self.type_index(expr_id, base, index),
            Expr::ChainEnd(inner) => self.type_expr(inner, expected),
            Expr::Unary { op, operand } => self.type_unary(expr_id, op, operand, expected),
            Expr::Binary { op, lhs, rhs } => self.type_binary(expr_id, op, lhs, rhs, expected),
            Expr::Is { value, target } => self.type_is(expr_id, value, target),
            Expr::Try(operand) => self.type_try(expr_id, operand, expected),
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => self.type_if_expr(expr_id, cond, then_expr, else_expr, expected),
            Expr::Match { value, arms, role } => {
                self.type_match_expr(expr_id, value, &arms, role, expected)
            }
            Expr::Lambda(ib_id) => self.type_lambda(expr_id, ib_id, expected),
            Expr::Block(block_id) => self.check_block(block_id, expected),
            Expr::List(items) => self.type_list(expr_id, &items, expected),
            Expr::Map(entries) => self.type_map(expr_id, &entries, expected),
            Expr::EmptyBraces => self.type_empty_braces(expr_id, expected),
            Expr::Record { ty, fields } => self.type_record_lit(expr_id, ty, &fields),
            Expr::Braces(entries) => self.type_braces(expr_id, &entries, expected),
            Expr::Str { parts, tag } => self.type_str(&parts, tag, expected),
            Expr::Element(elem_id) => self.check_element(elem_id),
            Expr::Timer {
                kind,
                arg,
                param,
                block,
            } => self.type_timer(kind, arg, param, block),
        }
    }

    pub(in crate::infer) fn type_lit(&self, lit: Literal, expected: Option<&Ty>) -> Ty {
        match lit {
            Literal::String(_) => type_of_text(expected, false),
            Literal::Number(_) => Ty::Prim(Prim::Number),
            Literal::Bool(_) => Ty::Prim(Prim::Boolean),
            Literal::Duration { .. } => std_adt_named("Duration", []),
            Literal::Size { .. } => std_adt_named("Size", []),
            Literal::Percent(_) => std_adt_named("Percent", []),
            Literal::Rate { .. } => std_adt_named("Rate", []),
        }
    }

    fn type_null(&mut self, expr_id: ExprId, expected: Option<&Ty>) -> Ty {
        if let Some(exp) = expected {
            let resolved = self.unifier.resolve_deep(exp);
            if matches!(resolved, Ty::Nullable(_))
                || resolved.contains_unknown()
                || resolved.contains_var()
            {
                return resolved;
            }
            // Concrete non-nullable expected type (e.g. `number x = null`).
            self.emit_expr(
                expr_id,
                T010::Mismatch {
                    found: Arg::Ty("null".into()),
                    expected: Arg::Ty(self.print_ty(&resolved)),
                },
            );
            return Ty::Unknown;
        }
        self.emit_expr(expr_id, T010::UnreadableNull {});
        Ty::Unknown
    }

    fn type_path(&mut self, expr_id: ExprId, path: &laros_hir::Path, expected: Option<&Ty>) -> Ty {
        let Some(res) = self.res.expr_resolutions.get(expr_id).cloned() else {
            return Ty::Unknown;
        };
        match res {
            Resolution::Local(local_id) => {
                let place = Place::local(local_id);
                if let Some(n) = self.narrow.get(&place) {
                    return n.ty.clone();
                }
                self.local_ty.get(local_id).cloned().unwrap_or(Ty::Unknown)
            }
            Resolution::Item(key) => match &self.db.signature(&key).kind {
                ItemSignatureKind::Constant { ty } => ty.clone(),
                ItemSignatureKind::Function(fn_sig) => {
                    let params: Box<[Ty]> = fn_sig.params.iter().map(|p| p.ty.clone()).collect();
                    Ty::func(params, fn_sig.return_ty.clone())
                }
                ItemSignatureKind::Record { .. }
                | ItemSignatureKind::Component(_)
                | ItemSignatureKind::Page(_)
                | ItemSignatureKind::Layout(_)
                | ItemSignatureKind::Union { .. }
                | ItemSignatureKind::Newtype
                | ItemSignatureKind::Interface
                | ItemSignatureKind::Collection
                | ItemSignatureKind::Tag { .. }
                | ItemSignatureKind::Impl { .. }
                | ItemSignatureKind::Cookie { .. }
                | ItemSignatureKind::Metric { .. }
                | ItemSignatureKind::Session { .. }
                | ItemSignatureKind::Store
                | ItemSignatureKind::Config
                | ItemSignatureKind::Tokens
                | ItemSignatureKind::Theme
                | ItemSignatureKind::Test
                | ItemSignatureKind::Setup
                | ItemSignatureKind::Missing => Ty::adt(TypeDefId::Item(key), []),
            },
            Resolution::Currency(c) => Ty::adt(TypeDefId::Currency(c), []),
            Resolution::CaseWaiting => self.type_bare_case(expr_id, path, expected),
            Resolution::FieldWaiting => expected.cloned().unwrap_or(Ty::Unknown),
            Resolution::Std(std_id) => {
                if std_id.name() == "True" {
                    self.emit_expr(expr_id, T022::TrueCapitalized {});
                    return Ty::Prim(Prim::Boolean);
                }
                if std_id.name() == "None" {
                    if let Some(exp) = expected
                        && let Some(ty) = self.try_bare_case_on_expected(expr_id, "None", exp)
                    {
                        return ty;
                    }
                    self.emit_expr(expr_id, T022::NoneOnNullable {});
                    return Ty::Unknown;
                }
                Ty::Unknown
            }
            Resolution::External(_)
            | Resolution::TypeParam(_)
            | Resolution::SelfType
            | Resolution::Unknown => {
                if let Some(seg) = path.segments.last()
                    && seg.as_str() == "None"
                    && let Some(exp) = expected
                    && let Some(ty) = self.try_bare_case_on_expected(expr_id, "None", exp)
                {
                    return ty;
                }
                Ty::Unknown
            }
        }
    }

    fn try_bare_case_on_expected(
        &mut self,
        expr_id: ExprId,
        case_name: &str,
        expected: &Ty,
    ) -> Option<Ty> {
        let resolved = self.unifier.resolve_deep(expected);
        let base = match &resolved {
            Ty::Nullable(inner) => inner.as_ref(),
            other @ (Ty::Prim(_)
            | Ty::Void
            | Ty::Never
            | Ty::Unknown
            | Ty::JsValue
            | Ty::SelfTy
            | Ty::Param(_)
            | Ty::Var(_)
            | Ty::Package(_)
            | Ty::CatchErr(_)
            | Ty::Adt(_)
            | Ty::Fn(_)
            | Ty::Pii(_)
            | Ty::Owned(_)) => other,
        };
        if let Ty::Adt(adt) = base
            && let Some((member_idx, case_ty, _)) =
                self.lookup_union_member(&adt.def, &adt.args, case_name)
        {
            self.cases.insert(expr_id, (adt.def.clone(), member_idx));
            return Some(case_ty);
        }
        None
    }

    fn type_bare_case(
        &mut self,
        expr_id: ExprId,
        path: &laros_hir::Path,
        expected: Option<&Ty>,
    ) -> Ty {
        let Some(case_name) = path.segments.last() else {
            return Ty::Unknown;
        };
        if case_name.as_str() == "True" {
            self.emit_expr(expr_id, T022::TrueCapitalized {});
            return Ty::Prim(Prim::Boolean);
        }
        if let Some(exp) = expected {
            if let Some(ty) = self.try_bare_case_on_expected(expr_id, case_name.as_str(), exp) {
                return ty;
            }
            let resolved = self.unifier.resolve_deep(exp);
            if resolved.contains_unknown()
                || resolved.contains_var()
                || self.has_lost_part(&resolved)
            {
                return Ty::Unknown;
            }
            if matches!(resolved, Ty::Nullable(_)) && case_name.as_str() == "None" {
                self.emit_expr(expr_id, T022::NoneOnNullable {});
                return Ty::Unknown;
            }
            if matches!(resolved, Ty::Nullable(_)) && case_name.as_str() == "Some" {
                self.emit_expr(expr_id, T014::UseSomeNull {});
                return Ty::Unknown;
            }
            if case_name.as_str() == "None" {
                self.emit_expr(expr_id, T022::NoneOnNullable {});
                return Ty::Unknown;
            }
            if case_name.as_str() == "Some" {
                self.emit_expr(expr_id, T014::UseSomeNull {});
                return Ty::Unknown;
            }
            // Concrete non-matching expected type (e.g. `number x = Circle`).
            self.emit_expr(
                expr_id,
                T010::Mismatch {
                    found: Arg::Ty(case_name.as_str().into()),
                    expected: Arg::Ty(self.print_ty(&resolved)),
                },
            );
            return Ty::Unknown;
        }
        if case_name.as_str() == "None" {
            self.emit_expr(expr_id, T022::NoneOnNullable {});
            return Ty::Unknown;
        }
        if case_name.as_str() == "Some" {
            self.emit_expr(expr_id, T014::UseSomeNull {});
            return Ty::Unknown;
        }
        self.emit_expr(
            expr_id,
            T010::UnreadableBareCase {
                case: case_name.clone(),
            },
        );
        Ty::Unknown
    }

    fn type_index(&mut self, expr_id: ExprId, base: ExprId, index: ExprId) -> Ty {
        let base_ty = self.type_expr(base, None);
        let base_r = self.unifier.resolve_deep(&base_ty);
        let (base_r, _) = self.start_of_step(base, base_r, false);
        let step_use = self.target_steps.get(&expr_id).copied();
        if let Ty::Adt(adt) = &base_r
            && adt.def.is_std_named("Map")
            && let [key, value] = &adt.args[..]
        {
            if step_use == Some(StepUse::Set) {
                let _ = self.check_expr(index, key, FitSite::Normal);
                return value.clone();
            }
            let _ = self.type_expr(index, Some(key));
            self.emit_expr(expr_id, T024::MapIndex {});
            return Ty::Unknown;
        }
        let idx_ty = self.type_expr(index, Some(&Ty::Prim(Prim::Number)));
        let idx_r = self.unifier.resolve_deep(&idx_ty);

        if base_r.contains_unknown() {
            return Ty::Unknown;
        }
        if let Some(elem) = as_list_ty(&base_r) {
            if !idx_r.contains_unknown() && !matches!(idx_r, Ty::Prim(Prim::Number)) {
                self.emit_expr(
                    index,
                    T024::IndexNotNumber {
                        found: Arg::Ty(self.print_ty(&idx_r)),
                    },
                );
            }
            return if step_use.is_some() {
                elem.clone()
            } else {
                Ty::nullable(elem.clone())
            };
        }
        let is_bytes = matches!(&base_r, Ty::Adt(adt) if adt.def.is_std_named("Bytes"));
        // One byte, which can be read and not set.
        if is_bytes && step_use.is_none() {
            return Ty::nullable(Ty::Prim(Prim::Number));
        }
        self.emit_expr(
            expr_id,
            T024::NotIndexable {
                found: Arg::Ty(self.print_ty(&base_r)),
            },
        );
        Ty::Unknown
    }

    fn type_str(&mut self, parts: &[StrPart], tag: Option<ExprId>, expected: Option<&Ty>) -> Ty {
        if let Some(t) = tag {
            let _ = self.type_expr(t, None);
        }
        self.type_text(parts, expected)
    }

    /// The type of a text with `@{ }` in it. A label on what's in one is on the whole text (Language specification →
    /// Types → Labels).
    pub(in crate::infer) fn type_text(&mut self, parts: &[StrPart], expected: Option<&Ty>) -> Ty {
        let mut has_label = false;
        for part in parts {
            if let StrPart::Interp(expr_id) = *part {
                let ty = self.type_expr(expr_id, None);
                let resolved = self.unifier.resolve_deep(&ty);
                let (value, is_pii) = peel_pii(&resolved);
                has_label |= is_pii;
                if !resolved.contains_unknown() && !is_text_value(self.db, value) {
                    let found = Arg::Ty(self.print_ty(&resolved));
                    self.emit_expr(expr_id, T011::NotTextInterp { found });
                }
            }
        }
        if has_label {
            return Ty::pii(Ty::Prim(Prim::String));
        }
        type_of_text(expected, true)
    }

    fn type_timer(
        &mut self,
        _kind: TimerKind,
        arg: Option<ExprId>,
        param: Option<(laros_hir::LocalId, laros_hir::TypeRefId)>,
        block: laros_hir::BlockId,
    ) -> Ty {
        if let Some(a) = arg {
            let _ = self.type_expr(a, None);
        }
        if let Some((local, ty_ref)) = param {
            let ty = self.lower_type_ref(ty_ref);
            self.local_ty.insert(local, ty);
            self.local_lifetime.insert(local, NarrowLifetime::Immutable);
        }
        let _ = self.with_closure_scope(Code::Block, None, false, |this| {
            this.check_block(block, None)
        });
        std_adt_named("Timer", [])
    }

    pub(in crate::infer::expr) fn emit_key_error_if_any(&mut self, key_expr: ExprId) {
        if self.reported_key_errors.contains(&key_expr) {
            return;
        }
        if let Some((_, diag)) = self.res.key_errors.iter().find(|(id, _)| *id == key_expr) {
            self.reported_key_errors.insert(key_expr);
            self.diagnostics.push(diag.clone());
        }
    }

    pub(in crate::infer::expr) fn is_user_union(&self, ty: &Ty) -> bool {
        matches!(ty, Ty::Adt(adt) if adt.def.key().is_some_and(|key| key.kind == ItemKind::Union))
    }

    pub(in crate::infer::expr) fn member_name_of_type_ref(
        &self,
        ty_ref: laros_hir::TypeRefId,
    ) -> Option<&str> {
        match &self.body.types[ty_ref] {
            laros_hir::TypeRef::Named { path, .. } => path.segments.last().map(Name::as_str),
            laros_hir::TypeRef::Nullable(_)
            | laros_hir::TypeRef::Function { .. }
            | laros_hir::TypeRef::Missing => None,
        }
    }
}

/// The type of a text written where `expected` is: a `string`, or one of the types whose values are written as
/// texts too (Language specification → Lexical structure → A string literal as another type's literal).
fn type_of_text(expected: Option<&Ty>, has_values: bool) -> Ty {
    let string = Ty::Prim(Prim::String);
    let Some(wanted) = expected else {
        return string;
    };
    let inner = if let Ty::Nullable(inner) | Ty::Pii(inner) = wanted {
        inner
    } else {
        wanted
    };
    let Ty::Adt(adt) = inner else {
        return string;
    };
    let TypeDefId::Std(id) = adt.def else {
        return string;
    };
    let is_address = matches!(id.name(), "Url" | "Link");
    let is_checked_text = matches!(
        id.name(),
        "PlainDate"
            | "PlainTime"
            | "PlainDateTime"
            | "ZonedDateTime"
            | "Instant"
            | "TimeZone"
            | "Duration"
            | "Size"
            | "Percent"
            | "Regex"
    );
    // Only an address may have values in it.
    if is_address || (is_checked_text && !has_values) {
        wanted.clone()
    } else {
        string
    }
}
