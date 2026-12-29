//! Call expression typing: direct items, callable values, and dispatch to `cases`/`method`/`args`.

mod args;
mod cases;
mod function;
mod library;
mod method;
mod task;
mod together;
mod type_params;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T015};
use laros_hir::{CallArg, Expr, ExprId, Resolution, TypeRefId};

use crate::decl::{DeclDb, ItemSignatureKind, Runs, TypeDeclKind};
use crate::fits::{FitSite, fits};
use crate::library::forms_of;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::packages::is_of_a_package;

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
                        return self
                            .call_function(expr_id, callee, &called, type_args, args, expected);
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
        if let Ty::Adt(adt) = self.unifier.resolve_deep(callee_ty)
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
        self.call_fn_value(expr_id, name, callee_ty, args)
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
                self.check_args_simple(expr_id, &name, &[(Name::new("value"), inner, false)], args);
                Ty::adt(TypeDefId::Item(key.clone()), [])
            }
            ItemSignatureKind::Union { type_params } => {
                let targs: Vec<Ty> = if !type_args.is_empty() {
                    type_args.iter().map(|&t| self.lower_type_ref(t)).collect()
                } else {
                    type_params
                        .iter()
                        .map(|_| Ty::Var(self.unifier.fresh()))
                        .collect()
                };
                let union_ty = Ty::adt(TypeDefId::Item(key.clone()), targs);
                if args.len() != 1 {
                    self.emit_expr(
                        expr_id,
                        T015::WrongArgCount {
                            callee: name,
                            expected: "1 argument".to_owned(),
                            found: Arg::Count(args.len() as u32),
                        },
                    );
                    self.read_args(args);
                    return union_ty;
                }
                let val_expr = args[0].value;
                let arg_ty = self.type_expr(val_expr, Some(&union_ty));
                let arg_r = self.unifier.resolve_deep(&arg_ty);
                let union_r = self.unifier.resolve_deep(&union_ty);
                if !arg_r.contains_unknown()
                    && !union_r.contains_unknown()
                    && !union_r.contains_var()
                    && !fits(self.db, &arg_r, &union_r, FitSite::Normal).is_ok()
                {
                    self.emit_expr(
                        val_expr,
                        T010::Mismatch {
                            found: Arg::Ty(self.print_ty(&arg_r)),
                            expected: Arg::Ty(self.print_ty(&union_r)),
                        },
                    );
                }
                let _ = expected;
                union_ty
            }
            ItemSignatureKind::Function(sig) => {
                let called = Called::new(sig, &name);
                self.call_function(expr_id, callee, &called, type_args, args, expected)
            }
            // It may hold a function: `() => number roll = …` at the top of a file.
            ItemSignatureKind::Constant { ty } => self.call_fn_value(expr_id, &name, ty, args),
            ItemSignatureKind::Component(_)
            | ItemSignatureKind::Page(_)
            | ItemSignatureKind::Layout(_)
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
        match resolved {
            Ty::Fn(fn_ty) => {
                self.check_args_of_value(expr_id, callee_name, &fn_ty.params, args);
                self.type_given_by(expr_id, Runs::Caller, fn_ty.ret.clone(), Ty::Void)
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
            | Ty::CatchErr(_)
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
