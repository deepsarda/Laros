//! Method calls and static member calls (`xs.map(...)`, `record.with(...)`, `log.info(...)`,
//! `Shape.Circle(1)`, `number.parse(...)`).

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T014, T015};
use laros_hir::{CallArg, ExprId, LibraryFile, LibraryOwner, Resolution, TypeRefId};

use crate::decl::DeclDb;
use crate::fits::{FitSite, apply_pii};
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::member::Member;
use super::super::narrow::NarrowEnv;
use super::super::result::MemberRef;
use super::function::Receiver;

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
                    let forms = LibraryFile::forms(LibraryOwner::Std(std_id), name, false);
                    if let Some(ret) = self.call_library(
                        expr_id, callee, name, &forms, None, type_args, args, expected,
                    ) {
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

        // What every `T?` has: `user.orBug("…")`.
        if matches!(base_resolved, Ty::Nullable(_)) && !optional {
            let forms = LibraryFile::forms(LibraryOwner::Nullable, name, true);
            let on = Receiver {
                expr: base,
                ty: base_resolved.clone(),
            };
            if let Some(ret) = self.call_library(
                expr_id,
                callee,
                name,
                &forms,
                Some(on),
                type_args,
                args,
                expected,
            ) {
                return ret;
            }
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

        let ret = match member {
            Member::Library { forms, on, is_pii } => {
                // A function that changes the value it's called on needs a `mut`: `list.append(x)`.
                if let Some(updating) = forms.iter().find(|it| it.updates.as_ref() == Some(name)) {
                    let is_mut = match self.res.expr_resolutions.get(base) {
                        Some(Resolution::Local(local)) => self.local_mut.contains(local),
                        _ => false,
                    };
                    if !is_mut {
                        self.emit_expr(
                            expr_id,
                            T015::NeedsMutReceiver {
                                name: name.clone(),
                                twin: updating.key.name.ident().map_or("copy", Name::as_str),
                            },
                        );
                    }
                }
                let on = Receiver { expr: base, ty: on };
                let ret = self.call_library(
                    expr_id,
                    callee,
                    name,
                    &forms,
                    Some(on),
                    type_args,
                    args,
                    expected,
                );
                apply_pii(ret.unwrap_or(Ty::Unknown), is_pii)
            }
            Member::With { member, ty, fields } => {
                self.members.insert(callee, member);
                self.check_with(&effective_base, &fields, args);
                ty
            }
            Member::Method {
                member,
                params,
                ret,
            } => {
                self.members.insert(callee, member);
                self.check_args_simple(expr_id, name.as_str(), &params, args);
                ret
            }
            // Only a field that holds a function can be called.
            Member::Value { member, ty } => {
                self.members.insert(callee, member);
                self.call_fn_value(expr_id, name.as_str(), &ty, args)
            }
        };

        if let Some(exp) = expected
            && !ret.is_unknown()
            && ret.contains_var()
        {
            self.unifier.solve_vars(&ret, exp);
        }

        if optional { Ty::nullable(ret) } else { ret }
    }

    /// Checks the arguments of `.with(…)` on the record `record`, which has these `fields`.
    fn check_with(&mut self, record: &Ty, fields: &[(Name, Ty)], args: &[CallArg]) {
        for a in args {
            let Some(name) = &a.name else {
                let _ = self.type_expr(a.value, None);
                continue;
            };
            if let Some((_, ty)) = fields.iter().find(|(field, _)| field == name) {
                let _ = self.check_expr(a.value, ty, FitSite::Normal);
                continue;
            }
            if !a.is_lost() && !self.has_lost_part(record) {
                self.emit_expr(
                    a.value,
                    T015::UnknownField {
                        record: Arg::Ty(self.print_ty(record)),
                        field: name.clone(),
                    },
                );
            }
            let _ = self.type_expr(a.value, None);
        }
    }
}
