//! Bidirectional expression typing (`check_expr` / `type_expr`): literals, paths,
//! `null`, `raise`/`notFound`, indexing, strings, and timers.

mod collections;
mod compare;
mod control;
mod is_try;
mod lambda;
mod one_type;
mod ops;
mod units;

pub(super) use units::{currency_of, written_number};

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::{T010, T011, T018, T024, T039};
use laros_diagnostics::{Arg, Message};
use laros_hir::{Expr, ExprId, Literal, MapKey, Resolution, StdKind, StrPart};

use crate::cases::Union;
use crate::fits::{
    FitSite, apply_pii, as_list_ty, has_text_form, is_text_value, peel_pii, std_adt_named,
    with_labeled_parts,
};
use crate::library::{provided_type, type_of_module, type_params_of};
use crate::ty::{Prim, Ty, TypeDefId};

use super::InferCtx;
use super::assign::{Code, StepUse};
use super::call::Called;
use super::markup::AddressOf;
use super::narrow::NarrowLifetime;
use super::pat::Matched;
use super::text::{mistake_in_text, text_of, type_of_text};

pub(in crate::infer) use lambda::OfLambda;
pub(in crate::infer) use one_type::TypeFrom;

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

    /// Checks `expr_id` against the `expected` type, or asks for its own where nothing says one.
    pub(super) fn type_or_check(&mut self, expr_id: ExprId, expected: Option<&Ty>) -> Ty {
        match said_by(expected) {
            Some(expected) => self.check_expr(expr_id, expected, FitSite::Normal),
            None => self.type_expr(expr_id, expected),
        }
    }

    /// What's `expected` of a value that's written out, like `[Low]`, or a `Low` on its own. It needs no label to go
    /// where one is expected, though each of its parts may have one, and it isn't `null`.
    pub(super) fn expected_of_written(&self, expected: Option<&Ty>) -> Option<Ty> {
        let Matched { ty, is_labeled } = Matched::of(&self.unifier.resolve_deep(expected?));
        Some(if is_labeled {
            with_labeled_parts(&ty)
        } else {
            ty
        })
    }

    /// The type of a value that's written out where an `expected` goes and is a `ty` there. It has labels of a labeled
    /// place only if one of its `parts` has one itself: what a lambda gives is personal then.
    pub(super) fn type_of_written(
        &self,
        ty: Ty,
        expected: Option<&Ty>,
        mut parts: impl Iterator<Item = ExprId>,
    ) -> Ty {
        let is_labeled =
            expected.is_some_and(|it| Matched::of(&self.unifier.resolve_deep(it)).is_labeled);
        let has_label = |part: ExprId| {
            let ty = self.types.expr_ty.get(part);
            ty.is_some_and(|ty| self.unifier.resolve_deep(ty).contains_label())
        };
        if is_labeled && !parts.any(has_label) {
            ty.without_labels()
        } else {
            ty
        }
    }

    /// Synthesizes (or checks using optional `expected` context) the type of `expr_id`.
    pub(super) fn type_expr(&mut self, expr_id: ExprId, expected: Option<&Ty>) -> Ty {
        laros_base::maybe_grow(|| {
            let ty = self.type_expr_inner(expr_id, expected);
            let ty = self.with_throw(expr_id, ty);
            let ty = self.read_field(expr_id, ty, expected);
            self.record_expr_ty(expr_id, ty)
        })
    }

    pub(in crate::infer) fn type_expr_inner(
        &mut self,
        expr_id: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        let expr = self.body.exprs[expr_id].clone();
        match expr {
            Expr::Missing | Expr::Refused { .. } => Ty::Unknown,
            Expr::Lit(lit) => {
                let ty = self.type_lit(&lit, expected);
                if let Literal::String(text) = &lit {
                    self.check_written(expr_id, &ty, text);
                }
                ty
            }
            Expr::Null => self.type_null(expr_id, expected),
            Expr::Nothing => std_adt_named("Markup", []),
            Expr::NotFound => {
                if !self.scope.in_component {
                    self.emit_expr(expr_id, T018::RaiseOutsideComponent {});
                }
                Ty::Never
            }
            Expr::Raise(None) => {
                if !self.scope.in_failed_arm {
                    self.emit_expr(expr_id, T018::RaiseOutsideFailed {});
                }
                Ty::Never
            }
            Expr::Raise(Some(val)) => {
                if !self.scope.in_component {
                    self.emit_expr(expr_id, T018::RaiseOutsideComponent {});
                }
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
                Ty::Never
            }
            Expr::SelfValue => {
                let declared = self.self_ty.clone().unwrap_or(Ty::Unknown);
                self.type_of_place(expr_id, declared)
            }
            Expr::Path(path) => self.type_path(expr_id, &path, expected),
            Expr::Call {
                callee,
                type_args,
                args,
            } => {
                // What a call is given is no address of the attribute's own, and no text.
                let address = self.scope.address.take();
                let gives_texts = std::mem::take(&mut self.scope.gives_texts);
                let ty = self.type_call(expr_id, callee, &type_args, &args, expected);
                self.scope.address = address;
                self.scope.gives_texts = gives_texts;
                ty
            }
            Expr::Field {
                base,
                name,
                optional,
            } => self.type_field_access(expr_id, base, &name, optional),
            Expr::Index { base, index } => self.type_index(expr_id, base, index),
            Expr::ChainEnd(inner) => self.type_expr(inner, expected),
            Expr::Unary { op, operand } => self.type_unary(expr_id, op, operand),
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
            Expr::Lambda(ib_id) => self.type_lambda(expr_id, ib_id, expected, None),
            Expr::Block(block_id) => self.check_block(block_id, expected),
            Expr::List(items) => {
                let ty = self.type_list(expr_id, &items, expected);
                self.type_of_written(ty, expected, items.iter().copied())
            }
            Expr::Map(entries) => {
                let ty = self.type_map(expr_id, &entries, expected);
                let parts = entries.iter().flat_map(|(key, value)| match key {
                    MapKey::Value(key) => vec![*key, *value],
                    MapKey::Name(_) => vec![*value],
                });
                self.type_of_written(ty, expected, parts)
            }
            Expr::EmptyBraces => self.type_empty_braces(expr_id, expected),
            Expr::Record { ty, fields } => self.type_record_lit(expr_id, ty, &fields, expected),
            Expr::Str { parts, tag } => {
                let ty = self.type_str(&parts, tag, expected);
                self.check_written(expr_id, &ty, &text_of(&parts));
                ty
            }
            Expr::Element(elem_id) => self.check_element(elem_id),
            Expr::Timer {
                arg, param, block, ..
            } => self.type_timer(arg, param, block),
        }
    }

    pub(in crate::infer) fn type_lit(&self, lit: &Literal, expected: Option<&Ty>) -> Ty {
        match lit {
            Literal::String(text) => {
                let is_case = |ty: &&Ty| {
                    let union = Union::of(self.db, ty);
                    union.is_some_and(|union| union.case_of_text(text).is_some())
                };
                let union = expected.map(Ty::behind_null).filter(is_case);
                union.map_or_else(|| type_of_text(expected, false), Ty::clone)
            }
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
            if matches!(resolved, Ty::Nullable(_) | Ty::JsValue)
                || resolved.contains_unknown()
                || resolved.contains_var()
            {
                return resolved;
            }
            // Concrete non-nullable expected type (e.g. `number x = null`).
            let message = self.null_for(&resolved);
            self.emit_expr(expr_id, message);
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
                if let Some(inner) = self.inner_functions.get(&local_id).cloned() {
                    return self.type_as_value(expr_id, &Called::of_inner(&inner, ""));
                }
                let declared = self.types.local_ty.get(local_id).cloned();
                let declared = declared.unwrap_or(Ty::Unknown);
                self.type_of_place(expr_id, declared)
            }
            Resolution::Item(key) => {
                let wanted = self.expected_of_written(expected);
                let means = self.res.expr_resolutions.get(expr_id);
                if let Some(message) =
                    wanted.and_then(|wanted| self.names_two_things(path, means, &wanted))
                {
                    self.emit_expr(expr_id, message);
                    return Ty::Unknown;
                }
                let declared = self.type_of_item(expr_id, &key);
                self.type_of_place(expr_id, declared)
            }
            Resolution::Currency(c) => Ty::adt(TypeDefId::Currency(c), []),
            Resolution::CaseWaiting => self.type_bare_case(expr_id, path, expected),
            Resolution::FieldWaiting => {
                self.type_field_name(expr_id, path.segments.last(), expected)
            }
            Resolution::External(binding) => {
                let declared = self.type_of_import(&binding);
                self.type_of_place(expr_id, declared)
            }
            Resolution::Std(std_id) => {
                if let Some(case) = self.case_named_like(std_id, expected) {
                    return self.type_named_case(expr_id, case);
                }
                if provided_type(std_id).is_some() {
                    let declared = self.type_of_provided(expr_id, &TypeDefId::Std(std_id));
                    return self.type_of_place(expr_id, declared);
                }
                let record = self.library_record(std_id);
                let ty = record.or_else(|| type_of_module(self.db, std_id));
                // In front of a `.`, the library's names have errors of their own.
                if ty.is_none()
                    && (std_id.kind() == StdKind::Type || type_params_of(std_id).is_some())
                    && !expected.is_some_and(Ty::contains_unknown)
                    && self.name_behind(expr_id).is_none()
                {
                    let def = TypeDefId::Std(std_id);
                    return self.type_of_a_types_name(expr_id, &def, def.name());
                }
                ty.unwrap_or(Ty::Unknown)
            }
            Resolution::TypeParam(_) | Resolution::SelfType | Resolution::Unknown => Ty::Unknown,
        }
    }

    fn type_index(&mut self, expr_id: ExprId, base: ExprId, index: ExprId) -> Ty {
        let base_ty = self.type_expr(base, None);
        let base_r = self.unifier.resolve_deep(&base_ty);
        let base_r = self.go_on_with_chain(expr_id, base, base_r, |this, value| {
            let value = value.behind_null();
            let is_map = matches!(value, Ty::Adt(adt) if adt.def.is_std_named("Map"));
            is_map || as_list_ty(value).is_some() || this.items_of_package(value).is_some()
        });
        let (base_r, _) = self.start_of_step(base, base_r, false);
        let step_use = self.target_steps.get(&expr_id).copied();
        // An item has the label of its list.
        let (items, is_labeled) = peel_pii(&base_r);
        if let Ty::Adt(adt) = items
            && adt.def.is_std_named("Map")
            && let [key, value] = &adt.args[..]
        {
            if step_use == Some(StepUse::Set) {
                let key = apply_pii(key.clone(), is_labeled);
                let _ = self.check_expr(index, &key, FitSite::Normal);
                return apply_pii(value.clone(), is_labeled);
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
        let elem = as_list_ty(items).cloned();
        if let Some(elem) = elem.or_else(|| self.items_of_package(items)) {
            if elem.is_unknown() {
                return Ty::Unknown;
            }
            // What's read at a labeled index has the label too. A list without one can't be changed there.
            let (number, by_a_labeled) = peel_pii(&idx_r);
            let is_refused = by_a_labeled && !is_labeled && step_use.is_some();
            let elem = apply_pii(elem, is_labeled || by_a_labeled);
            if !idx_r.contains_unknown() && (is_refused || *number != Ty::Prim(Prim::Number)) {
                self.emit_expr(
                    index,
                    T024::IndexNotNumber {
                        found: Arg::Ty(self.print_ty(&idx_r)),
                    },
                );
            }
            return if step_use.is_some() {
                elem
            } else {
                Ty::nullable(elem)
            };
        }
        let is_bytes = matches!(items, Ty::Adt(adt) if adt.def.is_std_named("Bytes"));
        // One byte, which can be read and not set.
        if is_bytes && step_use.is_none() {
            return Ty::nullable(apply_pii(Ty::Prim(Prim::Number), is_labeled));
        }
        self.emit_expr(
            expr_id,
            T024::NotIndexable {
                found: Arg::Ty(self.print_ty(&base_r)),
            },
        );
        Ty::Unknown
    }

    /// Checks what's written in the text `expr_id`, if it's a value of another type: a `Link`, a `PlainDate`.
    fn check_written(&mut self, expr_id: ExprId, ty: &Ty, text: &str) {
        let around = self.scope.address.as_ref();
        let holds_several = around.is_some_and(AddressOf::is_several);
        if !holds_several && let Some(mistake) = mistake_in_text(ty, text) {
            self.emit_expr(expr_id, mistake);
        }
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
        let wanted = type_of_text(expected, true);
        // What's put into an address is encoded, so there it may be anything that has one text.
        let is_address = !matches!(wanted, Ty::Prim(_));
        let is_for_everyone = is_address && !matches!(wanted.behind_null(), Ty::Pii(_));
        let db = self.db;
        // No text holds `null`, not even an address, where `has_text_form` would let it through.
        let is_right = |ty: &Ty| {
            let (value, _) = peel_pii(ty);
            !matches!(value, Ty::Nullable(_))
                && (is_text_value(db, value) || (is_address && has_text_form(db, value)))
        };
        let mut has_label = false;
        for part in parts {
            if let StrPart::Interp(expr_id) = *part {
                let ty = self.type_expr(expr_id, None);
                let resolved = self.unifier.resolve_deep(&ty);
                has_label |= peel_pii(&resolved).1;
                if is_for_everyone && peel_pii(resolved.behind_null()).1 {
                    self.emit_expr(expr_id, T039::PersonalData {});
                    continue;
                }
                if resolved.contains_unknown() || is_right(&resolved) {
                    continue;
                }
                if is_right(resolved.behind_null()) {
                    let (shown, ty) = (self.quote(expr_id), self.print_without_label(&resolved));
                    self.emit_expr(expr_id, T011::MaybeNullInText { shown, ty });
                } else {
                    let found = Arg::Ty(self.print_ty(&resolved));
                    let otherwise: Message = if self.is_only_names(peel_pii(&resolved).0) {
                        T011::CaseInText { found }.into()
                    } else {
                        T011::NotTextInterp { found }.into()
                    };
                    self.emit_unless_inside(
                        expr_id,
                        &resolved,
                        |_, value| is_right(value),
                        otherwise,
                    );
                }
            }
        }
        if has_label && !is_address {
            return Ty::pii(Ty::Prim(Prim::String));
        }
        wanted
    }

    fn type_timer(
        &mut self,
        arg: Option<ExprId>,
        param: Option<(laros_hir::LocalId, laros_hir::TypeRefId)>,
        block: laros_hir::BlockId,
    ) -> Ty {
        let duration = std_adt_named("Duration", []);
        if let Some(a) = arg {
            let _ = self.check_expr(a, &duration, FitSite::Normal);
        }
        if let Some((local, ty_ref)) = param {
            let ty = self.lower_type_ref(ty_ref);
            if !ty.contains_unknown() {
                self.check_param_type(local, &ty, &duration);
            }
            self.types.local_ty.insert(local, ty);
            self.local_lifetime.insert(local, NarrowLifetime::Immutable);
        }
        let _ = self.with_closure_scope(Code::Block, None, |this| this.check_block(block, None));
        std_adt_named("Timer", [])
    }

    pub(in crate::infer::expr) fn is_declared_union(&self, ty: &Ty) -> bool {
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

/// The type that `expected` says. An unknown one says none, so a value there has the type that it says itself. It's
/// only passed on to the parts of the value: what can't say its own type, like a `null`, has no error then.
pub(in crate::infer) fn said_by(expected: Option<&Ty>) -> Option<&Ty> {
    expected.filter(|expected| !expected.is_unknown())
}
