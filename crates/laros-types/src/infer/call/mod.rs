//! Call expression typing: direct items, callable values, and dispatch to `cases`/`method`/`args`.

mod amounts;
mod another_function;
mod args;
mod cases;
mod function;
mod here;
mod library;
mod log;
mod method;
mod places;
mod sending;
mod steering;
mod task;
mod together;
mod type_params;

use laros_base::Name;
use laros_diagnostics::messages::{T015, T041, T047};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, ItemPart};
use laros_hir::{
    CallArg, CurrencyId, Expr, ExprId, Literal, Resolution, StdId, StrPart, TypeRefId,
};

use crate::decl::{DeclDb, ItemSignatureKind, Runs, TypeDeclKind};
use crate::fits::FitSite;
use crate::library::forms_of;
use crate::packages::{is_class_itself, is_of_a_package};
use crate::ty::{FnOf, Ty, TypeDefId};

use super::InferCtx;
use super::expr::said_by;

pub(in crate::infer) use args::AskedParam;
pub use args::places_of;
pub(in crate::infer) use function::{Called, InnerFunction};
pub(in crate::infer) use together::Together;
pub(in crate::infer) use type_params::TypeParams;

impl InferCtx<'_> {
    pub(super) fn type_call(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let callee_expr = self.body.exprs[callee].clone();
        self.check_currency_of_amount(callee, args);

        if let Expr::Path(path) = &callee_expr
            && let Some(res) = self.res.expr_resolutions.get(callee).cloned()
        {
            match res {
                Resolution::Item(key) => {
                    return self.call_item(expr_id, callee, &key, type_args, args, expected);
                }
                Resolution::Std(std_id) => {
                    return self.call_std(expr_id, callee, std_id, type_args, args, expected);
                }
                Resolution::CaseWaiting => {
                    return self.call_bare_case(expr_id, callee, path, args, expected);
                }
                Resolution::Local(_) | Resolution::External(_) => {
                    let name = path.segments.last().map_or("call", Name::as_str);
                    if let Resolution::Local(local) = res
                        && let Some(inner) = self.inner_functions.get(&local).cloned()
                    {
                        let called = Called::of_inner(&inner, name);
                        return self.call_function(expr_id, &called, type_args, args, expected);
                    }
                    let callee_ty = self.type_expr(callee, None);
                    return self
                        .call_value(expr_id, callee, name, &callee_ty, type_args, args, expected);
                }
                Resolution::Currency(_)
                | Resolution::TypeParam(_)
                | Resolution::SelfType
                | Resolution::FieldWaiting
                | Resolution::Unknown => {
                    self.read_args(args);
                    return Ty::Unknown;
                }
            }
        }

        if let Expr::Field {
            base,
            name,
            optional,
        } = callee_expr
        {
            return self.call_field_callee(
                expr_id, callee, base, &name, optional, type_args, args, expected,
            );
        }

        let callee_ty = self.type_expr(callee, None);
        let callee_ty = self.go_on_with_chain(
            expr_id,
            callee,
            callee_ty,
            |_, value| matches!(value, Ty::Fn(function) if function.is_foreign()),
        );
        self.call_value(
            expr_id, callee, "value", &callee_ty, type_args, args, expected,
        )
    }

    /// Calls a value: a function, or an object of a package that can be called, as a class is by its name.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::infer::call) fn call_value(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        name: &str,
        callee_ty: &Ty,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let callee_ty = self.unifier.resolve_deep(callee_ty);
        if let Ty::Adt(adt) = &callee_ty
            && is_of_a_package(&adt.def)
        {
            let forms = forms_of(self.db, &adt.def, &Name::new(adt.def.name()), false);
            let name = Name::new(name);
            let ret = self.call_library(
                expr_id, callee, &name, forms, None, type_args, args, expected,
            );
            if let Some(ret) = ret {
                return ret;
            }
        }
        // One that may be missing has the error of a value that may be `null`, and not of one that's no function.
        if let Ty::Nullable(function) = &callee_ty
            && matches!(**function, Ty::Fn(_))
        {
            self.emit_fit_error(callee, &callee_ty, function, FitSite::Normal);
            self.read_args(args);
            return Ty::Unknown;
        }
        self.call_fn_value(expr_id, name, &callee_ty, args)
    }

    /// Warns of `$1` or `$<name>` in a text that a replacement puts in as it's written (API reference → 20.3
    /// Diagnostics, Lints).
    fn check_group_reference(&mut self, value: ExprId) {
        let written = &self.body.exprs[value];
        let group = if let Expr::Lit(Literal::String(text)) = written {
            group_reference(text)
        } else if let Expr::Str { parts, tag: None } = written {
            parts.iter().find_map(|part| {
                let StrPart::Text(text) = part else {
                    return None;
                };
                group_reference(text)
            })
        } else {
            None
        };
        let Some(group) = group else {
            return;
        };
        let anchor = self.anchor_at(BodyNode::Expr(value.into_raw()));
        let allow_on = Anchor::Item {
            item: self.body_ref.item.clone(),
            part: ItemPart::Name,
        };
        let warning = Diagnostic::new(
            T047 {
                group: Arg::Text(group.into()),
            },
            anchor,
        );
        self.diagnostics.push(warning.with_allow_on(allow_on));
    }

    /// Warns of a currency that's withdrawn, where a call names it to make an amount: `Money(500, Bgn)`,
    /// `Money.of("5.00", Bgn)`, `price.converted(to: Bgn, …)` (API reference → 1.9 `Money<C>`, `Currency` and
    /// `Rounding`).
    fn check_currency_of_amount(&mut self, callee: ExprId, args: &[CallArg]) {
        let is_money = |expr: ExprId| {
            let found = self.res.expr_resolutions.get(expr);
            matches!(found, Some(Resolution::Std(id)) if id.name() == "Money")
        };
        let makes_an_amount = if let Expr::Field { base, name, .. } = &self.body.exprs[callee] {
            is_money(*base) || name.as_str() == "converted"
        } else {
            is_money(callee)
        };
        if !makes_an_amount {
            return;
        }
        for arg in args {
            let found = self.res.expr_resolutions.get(arg.value);
            let named = if let Expr::Path(path) = &self.body.exprs[arg.value] {
                // It waits for the type that's expected, like the case of any union.
                let is_case = matches!(
                    found,
                    Some(Resolution::CaseWaiting | Resolution::Currency(_))
                );
                path.segments.first().filter(|_| is_case)
            } else if let Expr::Field { base, name, .. } = &self.body.exprs[arg.value] {
                let union = self.union_named(*base);
                union.filter(|it| it.is_std(StdId::CURRENCY)).map(|_| name)
            } else {
                None
            };
            if let Some(currency) = named
                && CurrencyId::of(currency.as_str()).is_some_and(CurrencyId::is_withdrawn)
            {
                let currency = currency.clone();
                let anchor = self.anchor_at(BodyNode::Expr(arg.value.into_raw()));
                let allow_on = Anchor::Item {
                    item: self.body_ref.item.clone(),
                    part: ItemPart::Name,
                };
                let warning = Diagnostic::new(T041 { currency }, anchor);
                self.diagnostics.push(warning.with_allow_on(allow_on));
            }
        }
    }

    pub(in crate::infer::call) fn call_item(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        key: &laros_base::ItemKey,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let name = key.name.ident().map_or("item", Name::as_str).to_owned();
        let sig = self.db.signature(key);

        match &sig.kind {
            ItemSignatureKind::Record { .. } => {
                self.emit_expr(expr_id, T015::RecordCall {});
                self.read_args(args);
                Ty::Unknown
            }
            ItemSignatureKind::Newtype => {
                let inner = self
                    .db
                    .type_decl(key)
                    .and_then(|d| {
                        if let TypeDeclKind::Newtype { inner, .. } = &d.kind {
                            Some(inner.clone())
                        } else {
                            None
                        }
                    })
                    .unwrap_or(Ty::Unknown);
                let value = AskedParam::new(Name::new("value"), inner, false);
                self.check_args_simple(expr_id, &name, &[value], args);
                Ty::adt(TypeDefId::Item(key.clone()), [])
            }
            ItemSignatureKind::Union { .. } => self.call_union(
                expr_id,
                TypeDefId::Item(key.clone()),
                type_args,
                args,
                expected,
            ),
            ItemSignatureKind::Function(function) => {
                let called = Called::new(function, &name);
                let mistakes_before = self.mistakes_so_far();
                let ty = self.call_function(expr_id, &called, type_args, args, expected);
                if self.mistakes_so_far() == mistakes_before {
                    self.check_owners(callee, function, &sig.owner_slots, args);
                }
                ty
            }
            // It may hold a function: `() => number roll = …` at the top of a file.
            ItemSignatureKind::Constant { .. } => {
                let ty = self.type_expr(callee, None);
                self.call_value(expr_id, callee, &name, &ty, type_args, args, expected)
            }
            ItemSignatureKind::Component(_)
            | ItemSignatureKind::Page(_)
            | ItemSignatureKind::Layout(_)
            | ItemSignatureKind::Interface { .. }
            | ItemSignatureKind::Collection
            | ItemSignatureKind::Tag { .. }
            | ItemSignatureKind::Impl { .. }
            | ItemSignatureKind::Cookie { .. }
            | ItemSignatureKind::Metric { .. }
            | ItemSignatureKind::Session { .. }
            | ItemSignatureKind::Store
            | ItemSignatureKind::Config { .. }
            | ItemSignatureKind::Tokens
            | ItemSignatureKind::Theme
            | ItemSignatureKind::Test
            | ItemSignatureKind::Setup
            | ItemSignatureKind::Missing => {
                self.emit_expr(
                    expr_id,
                    T015::NotCallable {
                        found: Arg::Ty(name.into()),
                    },
                );
                self.read_args(args);
                Ty::Unknown
            }
        }
    }

    /// Calls the union `def` by its name, which puts a member's value into its case (Language specification → Types →
    /// Using one type where another is expected).
    pub(in crate::infer::call) fn call_union(
        &mut self,
        expr_id: ExprId,
        def: TypeDefId,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let name = def.name().to_owned();
        let type_args = self.type_args_of_union(&def, type_args);
        let union = Ty::adt(def, type_args);
        if let Some(expected) = said_by(expected) {
            self.unifier.solve_vars(&union, expected);
        }
        let union = self.unifier.resolve_deep(&union);
        // A value can't be held against a type parameter that nothing has said yet.
        let is_open = union.contains_var();
        let value = if is_open { Ty::Unknown } else { union.clone() };
        let value = AskedParam::new(Name::new("value"), value, false);
        self.check_args_simple(expr_id, &name, &[value], args);
        union
    }

    pub(in crate::infer::call) fn call_fn_value(
        &mut self,
        expr_id: ExprId,
        callee_name: &str,
        callee_ty: &Ty,
        args: &[CallArg],
    ) -> Ty {
        let resolved = self.unifier.resolve_deep(callee_ty);
        if resolved.contains_unknown() {
            self.read_args(args);
            return Ty::Unknown;
        }
        if is_class_itself(&resolved) {
            self.emit_expr(expr_id, T015::ClassNotCallable { name: callee_name });
            self.read_args(args);
            return Ty::Unknown;
        }
        match resolved {
            Ty::Fn(fn_ty) => {
                self.check_args_of_value(expr_id, callee_name, &fn_ty.params, args);
                let runs = match fn_ty.of {
                    FnOf::Laros => Runs::Caller,
                    FnOf::Package { waits, throws } => Runs::Foreign { waits, throws },
                };
                self.type_given_by(expr_id, runs, fn_ty.ret.clone(), Ty::Void)
            }
            Ty::JsValue => {
                self.emit_expr(expr_id, T015::JsValueCall {});
                self.read_args(args);
                Ty::Unknown
            }
            other @ (Ty::Prim(_)
            | Ty::Void
            | Ty::Never
            | Ty::Unknown
            | Ty::SelfTy
            | Ty::Param(_)
            | Ty::Var(_)
            | Ty::Nullable(_)
            | Ty::Adt(_)
            | Ty::Pii(_)
            | Ty::Owned(_)) => {
                self.emit_expr(
                    expr_id,
                    T015::NotCallable {
                        found: Arg::Ty(self.print_ty(&other)),
                    },
                );
                self.read_args(args);
                Ty::Unknown
            }
        }
    }
}

/// The first `$1` or `$<name>` in `text`, as JavaScript writes what a group of a pattern found.
fn group_reference(text: &str) -> Option<&str> {
    text.match_indices('$').find_map(|(at, _)| {
        let after = &text[at + 1..];
        let length = if after.starts_with(|c: char| matches!(c, '1'..='9')) {
            1
        } else {
            let name = after.strip_prefix('<')?;
            let end = name.find('>')?;
            (end > 0).then_some(end + 2)?
        };
        Some(&text[at..=at + length])
    })
}
