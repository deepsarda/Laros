//! Method calls and static member calls (`xs.map(...)`, `record.with(...)`, `log.info(...)`,
//! `Shape.Circle(1)`, `number.parse(...)`).

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T014, T015};
use laros_hir::{CallArg, ExprId, Resolution, TypeRefId};

use crate::decl::DeclDb;
use crate::fits::FitSite;
use crate::stdlib::{MemberKind, SpecialMember, StdLib};
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::narrow::NarrowEnv;
use super::super::result::MemberRef;

impl InferCtx<'_> {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::infer::call) fn call_field_callee(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        base: ExprId,
        name: &Name,
        optional: bool,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        // Check `log.info` / `log.warn` / `log.error` / `log.debug` unnamed args after message.
        if let Some(Resolution::Std(std_id)) = self.res.expr_resolutions.get(base)
            && std_id.name() == "log"
        {
            for (idx, a) in args.iter().enumerate() {
                if idx > 0 && a.name.is_none() {
                    self.emit_expr(a.value, T015::LogUnnamedArg {});
                }
                let _ = self.type_expr(a.value, None);
            }
            self.members.insert(expr_id, MemberRef::ProjectMember);
            return Ty::Void;
        }

        // Check shadowed stdlib module (`format.date(d)`).
        if let Some(Resolution::Local(local)) = self.res.expr_resolutions.get(base)
            && let Some(shadowed) = self.res.shadowed_std_modules.get(*local)
        {
            self.emit_expr(
                callee,
                T014::ShadowedStdModule {
                    name: shadowed.clone(),
                },
            );
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        }

        // Static call on `List.range`, `number.parse`, `Shape.Circle(1)`, etc.
        if let Some(res) = self.res.expr_resolutions.get(base).cloned() {
            match res {
                Resolution::Item(key) if key.kind == ItemKind::Union => {
                    let union_def = TypeDefId::Item(key.clone());
                    let param_count = self.db.signature(&key).type_param_count();
                    let targs: Vec<Ty> = if !type_args.is_empty() {
                        type_args.iter().map(|&t| self.lower_type_ref(t)).collect()
                    } else {
                        (0..param_count)
                            .map(|_| Ty::Var(self.unifier.fresh()))
                            .collect()
                    };
                    if let Some((member_idx, case_ty, fields)) =
                        self.lookup_union_member(&union_def, &targs, name.as_str())
                    {
                        self.cases.insert(expr_id, (union_def.clone(), member_idx));
                        self.members.insert(
                            callee,
                            MemberRef::UnionCase {
                                union_def,
                                member_index: member_idx,
                            },
                        );
                        if fields.is_empty() && args.is_empty() {
                            self.emit_expr(expr_id, T015::FieldlessCaseCall { case: name.clone() });
                        } else {
                            let params: Vec<(Name, Ty, bool)> =
                                fields.into_iter().map(|(n, t)| (n, t, false)).collect();
                            self.check_args_simple(expr_id, name.as_str(), &params, args);
                        }
                        return case_ty;
                    }
                }
                Resolution::Std(std_id) => {
                    let owner = std_id.name();
                    if let Some(sig) = StdLib::get().lookup_member(owner, name.as_str()) {
                        self.members.insert(
                            callee,
                            MemberRef::StdMember {
                                owner,
                                name: sig.name,
                            },
                        );
                        let mut subst_args: Vec<Ty> = Vec::new();
                        for (i, _) in sig.type_params.iter().enumerate() {
                            if let Some(&ta) = type_args.get(i) {
                                subst_args.push(self.lower_type_ref(ta));
                            } else {
                                subst_args.push(Ty::Var(self.unifier.fresh()));
                            }
                        }
                        let params: Vec<(Name, Ty, bool)> = sig
                            .params
                            .iter()
                            .map(|p| {
                                (
                                    Name::new(p.name),
                                    p.ty.to_ty(None, 0, 0).subst_params(&subst_args),
                                    p.has_default,
                                )
                            })
                            .collect();
                        let ret = sig.ret.to_ty(None, 0, 0).subst_params(&subst_args);
                        self.check_args_with_std_sig(
                            expr_id,
                            sig,
                            &params,
                            args,
                            &subst_args,
                            None,
                        );
                        let _ = expected;
                        return ret;
                    }
                }
                Resolution::Local(_)
                | Resolution::Item(_)
                | Resolution::TypeParam(_)
                | Resolution::SelfType
                | Resolution::External(_)
                | Resolution::Currency(_)
                | Resolution::CaseWaiting
                | Resolution::FieldWaiting
                | Resolution::Unknown => {}
            }
        }

        // Instance method call: `base.name(args)`.
        let base_ty = self.type_expr(base, None);
        let base_resolved = self.unifier.resolve_deep(&base_ty);
        if base_resolved.contains_unknown() {
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        }

        let effective_base = match &base_resolved {
            Ty::Nullable(inner) if optional => inner.as_ref().clone(),
            Ty::Nullable(inner) => {
                // Only emit `T016` when the call actually fails on the wide nullable type.
                if !self.check_narrowing_ended_diagnostic(callee, base) {
                    self.emit_expr(
                        callee,
                        T014::NullableReceiver {
                            inner: Arg::Ty(self.print_ty(inner)),
                            name: name.clone(),
                        },
                    );
                }
                for a in args {
                    let _ = self.type_expr(a.value, None);
                }
                return Ty::Unknown;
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
            | Ty::Adt(_)
            | Ty::Fn(_)
            | Ty::Pii(_)
            | Ty::Owned(_)) => other.clone(),
        };

        let narrowed_case = NarrowEnv::expr_place(self.body, self.res, base)
            .and_then(|p| self.narrow.get(&p))
            .and_then(|n| n.case);

        let Some(member) =
            self.resolve_instance_member(callee, base, &effective_base, narrowed_case, name)
        else {
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        };

        self.members.insert(callee, member.member_ref.clone());

        // Check `mut` receiver requirement for mutating stdlib methods (`list.append(x)`).
        if member.needs_mut {
            let is_mut = match self.res.expr_resolutions.get(base) {
                Some(Resolution::Local(local)) => self.local_mut.contains(local),
                _ => false,
            };
            if !is_mut {
                self.emit_expr(
                    expr_id,
                    T015::NeedsMutReceiver {
                        name: name.clone(),
                        twin: member.copy_twin.unwrap_or("copy"),
                    },
                );
            }
        }

        // Check arguments against the method's parameters (supporting `alt_ty` and `optional_index_param`).
        if let Some(params) = &member.fn_params {
            if member.special == Some(SpecialMember::RecordWith) {
                for a in args {
                    if let Some(aname) = &a.name {
                        if let Some((_, fty, _)) = params
                            .iter()
                            .find(|(pn, _, _)| pn.as_str() == aname.as_str())
                        {
                            let _ = self.check_expr(a.value, fty, FitSite::Normal);
                        } else {
                            if !a.is_lost() && !self.has_lost_part(&effective_base) {
                                self.emit_expr(
                                    a.value,
                                    T015::UnknownField {
                                        record: Arg::Ty(self.print_ty(&effective_base)),
                                        field: aname.clone(),
                                    },
                                );
                            }
                            let _ = self.type_expr(a.value, None);
                        }
                    } else {
                        let _ = self.type_expr(a.value, None);
                    }
                }
            } else if let Some(sig) = member.std_sig {
                self.check_args_with_std_sig(
                    expr_id,
                    sig,
                    params,
                    args,
                    &member.owner_type_args,
                    Some(&effective_base),
                );
            } else {
                self.check_args_simple(expr_id, name.as_str(), params, args);
            }
        } else {
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
        }

        // Special member rules (`List.sum()`, `List.join()`, `List.sorted()` / `min()` / `max()`).
        let mut ret = member.fn_ret.unwrap_or(member.ty);
        if let Some(special) = member.special {
            ret = self.check_special_member_call(expr_id, special, &member.owner_type_args, ret);
        }

        // For `std` methods like `List.map`, infer return type vars from expected type if helpful.
        if let Some(exp) = expected
            && !ret.is_unknown()
            && ret.contains_var()
        {
            self.unifier.solve_vars(&ret, exp);
        }

        if let Some(sig) = member.std_sig
            && sig.kind == MemberKind::Property
            && !args.is_empty()
        {
            self.emit_expr(
                expr_id,
                T015::NotCallable {
                    found: Arg::Ty(self.print_ty(&ret)),
                },
            );
        }

        if optional { Ty::nullable(ret) } else { ret }
    }
}
