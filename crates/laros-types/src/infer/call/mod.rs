//! Call expression typing: direct items, callable values, and dispatch to `cases`/`method`/`args`.

mod args;
mod cases;
mod method;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T013, T015};
use laros_hir::{CallArg, Expr, ExprId, Resolution, TypeRefId};

use crate::decl::{DeclDb, ItemSignatureKind, TypeDeclKind};
use crate::fits::{FitSite, fits, implements_interface};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::result::{Instantiation, Obligation};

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
                Resolution::Local(_) => {
                    let callee_ty = self.type_expr(callee, None);
                    return self.call_fn_value(
                        expr_id,
                        path.segments.last().map_or("call", Name::as_str),
                        &callee_ty,
                        args,
                    );
                }
                Resolution::External(_)
                | Resolution::Currency(_)
                | Resolution::TypeParam(_)
                | Resolution::SelfType
                | Resolution::FieldWaiting
                | Resolution::Unknown => {
                    for a in args {
                        let _ = self.type_expr(a.value, None);
                    }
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
        self.call_fn_value(expr_id, "value", &callee_ty, args)
    }

    fn call_item(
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
                for a in args {
                    let _ = self.type_expr(a.value, None);
                }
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
                    for a in args {
                        let _ = self.type_expr(a.value, None);
                    }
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
            ItemSignatureKind::Function(fn_sig) => {
                let n_tp = fn_sig.type_params.len();
                let targs: Vec<Ty> = if !type_args.is_empty() {
                    if type_args.len() != n_tp {
                        let expected_text = if n_tp == 1 {
                            "1 type".to_owned()
                        } else {
                            format!("{n_tp} types")
                        };
                        self.emit_expr(
                            expr_id,
                            T013::WrongTypeArgCount {
                                callee: name.clone(),
                                expected: expected_text,
                                found: Arg::Count(type_args.len() as u32),
                            },
                        );
                    }
                    (0..n_tp)
                        .map(|i| {
                            type_args
                                .get(i)
                                .map_or(Ty::Unknown, |&t| self.lower_type_ref(t))
                        })
                        .collect()
                } else {
                    (0..n_tp).map(|_| Ty::Var(self.unifier.fresh())).collect()
                };

                let params: Vec<(Name, Ty, bool)> = fn_sig
                    .params
                    .iter()
                    .map(|p| (p.name.clone(), p.ty.subst_params(&targs), p.has_default))
                    .collect();
                let ret = fn_sig.return_ty.subst_params(&targs);

                let mistakes_before = self.mistakes_so_far();
                self.check_args_simple(expr_id, &name, &params, args);
                let has_mistake = self.mistakes_so_far() > mistakes_before;

                if let Some(exp) = expected
                    && !ret.is_unknown()
                    && ret.contains_var()
                {
                    self.unifier.solve_vars(&ret, exp);
                }

                if n_tp > 0 {
                    for (targ, param) in targs.iter().zip(&fn_sig.type_params) {
                        let Ty::Var(var) = self.unifier.resolve_deep(targ) else {
                            continue;
                        };
                        // Otherwise that mistake is the reason, and it has its error.
                        if !has_mistake {
                            self.emit_expr(
                                expr_id,
                                T013::UninferredTypeParam {
                                    callee: name.clone(),
                                    param: param.name.clone(),
                                },
                            );
                        }
                        // So a call around this one doesn't get the error again.
                        self.unifier.bind(var, Ty::Unknown);
                    }
                    let resolved_args: Vec<Ty> =
                        targs.iter().map(|t| self.unifier.resolve_deep(t)).collect();
                    for c in &fn_sig.constraints {
                        if let Some(iface) = &c.interface
                            && let Some(arg_ty) = resolved_args.get(c.param.0 as usize)
                            && !arg_ty.contains_var()
                            && !arg_ty.contains_unknown()
                        {
                            self.obligations.push(Obligation {
                                expr: expr_id,
                                ty: arg_ty.clone(),
                                interface: iface.clone(),
                            });
                            if !implements_interface(self.db, arg_ty, iface) {
                                self.emit_expr(
                                    expr_id,
                                    T013::ConstraintNotMet {
                                        ty: Arg::Ty(self.print_ty(arg_ty)),
                                        interface: Arg::Ty(iface.name().into()),
                                    },
                                );
                            }
                        }
                    }
                    self.instantiations.insert(
                        expr_id,
                        Instantiation {
                            callee_or_type: Some(TypeDefId::Item(key.clone())),
                            type_args: resolved_args,
                        },
                    );
                }

                self.record_expr_ty(
                    callee,
                    Ty::func(
                        params.into_iter().map(|(_, t, _)| t).collect::<Vec<_>>(),
                        ret.clone(),
                    ),
                );
                ret
            }
            ItemSignatureKind::Component(_)
            | ItemSignatureKind::Page(_)
            | ItemSignatureKind::Layout(_)
            | ItemSignatureKind::Interface
            | ItemSignatureKind::Collection
            | ItemSignatureKind::Tag { .. }
            | ItemSignatureKind::Impl { .. }
            | ItemSignatureKind::Constant { .. }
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
                for a in args {
                    let _ = self.type_expr(a.value, None);
                }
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
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        }
        match resolved {
            Ty::Fn(fn_ty) => {
                let params: Vec<(Name, Ty, bool)> = fn_ty
                    .params
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (Name::new(&format!("arg{}", i + 1)), t.clone(), false))
                    .collect();
                self.check_args_simple(expr_id, callee_name, &params, args);
                fn_ty.ret.clone()
            }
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
                for a in args {
                    let _ = self.type_expr(a.value, None);
                }
                Ty::Unknown
            }
        }
    }
}
