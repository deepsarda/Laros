//! Member access resolution & typing: fields, narrowed union case fields, `impl` methods,
//! Core-5 stdlib members, foreign-language aliases, and nullable receiver diagnostics.

mod special;

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T014;
use laros_hir::{ExprId, Resolution};

use crate::decl::{DeclDb, ItemSignatureKind, TypeDeclKind, UnionMemberKind};
use crate::fits::{apply_pii, peel_pii};
use crate::stdlib::{ForeignReplacement, MemberKind, MemberSig, SpecialMember, StdLib};
use crate::ty::{Prim, Ty, TypeDefId};

use super::InferCtx;
use super::narrow::NarrowEnv;
use super::result::MemberRef;

/// Metadata for a resolved member read or method call.
pub(super) struct ResolvedMember {
    pub(super) member_ref: MemberRef,
    pub(super) ty: Ty,
    pub(super) std_sig: Option<&'static MemberSig>,
    /// For `impl` or `Std` methods whose parameter types are concrete/substitutable.
    pub(super) fn_params: Option<Vec<(Name, Ty, bool)>>,
    pub(super) fn_ret: Option<Ty>,
    pub(super) special: Option<SpecialMember>,
    pub(super) owner_type_args: Vec<Ty>,
    pub(super) needs_mut: bool,
    pub(super) copy_twin: Option<&'static str>,
}

impl InferCtx<'_> {
    /// Types `base.name` or `base?.name`, recording `self.members[expr_id]` and returning the
    /// expression's type.
    pub(super) fn type_field_access(
        &mut self,
        expr_id: ExprId,
        base: ExprId,
        name: &Name,
        optional: bool,
    ) -> Ty {
        // Check shadowed stdlib module (`string format = "short"; format.date(d)`).
        if let Some(Resolution::Local(local)) = self.res.expr_resolutions.get(base)
            && let Some(shadowed) = self.res.shadowed_std_modules.get(*local)
        {
            self.emit_expr(
                expr_id,
                T014::ShadowedStdModule {
                    name: shadowed.clone(),
                },
            );
            self.members.insert(expr_id, MemberRef::Unknown);
            return self.record_expr_ty(expr_id, Ty::Unknown);
        }

        // Check project modules (`db.file.fn`, `content.col`, `env.KEY`) resolved by front end.
        if let Some(proj) = self.res.member_resolutions.get(expr_id) {
            self.members.insert(expr_id, MemberRef::ProjectMember);
            let ty = self.type_project_member(proj);
            return self.record_expr_ty(expr_id, ty);
        }

        // Check static member on a type name or stdlib module (`Shape.Circle`, `number.parse`, `List.range`).
        if let Some(res) = self.res.expr_resolutions.get(base).cloned() {
            match res {
                Resolution::Item(key) if key.kind == ItemKind::Union => {
                    let union_def = TypeDefId::Item(key.clone());
                    let param_count = self.db.signature(&key).type_param_count();
                    let args: Vec<Ty> = (0..param_count)
                        .map(|_| Ty::Var(self.unifier.fresh()))
                        .collect();
                    if let Some((member_idx, case_ty, fields)) =
                        self.lookup_union_member(&union_def, &args, name.as_str())
                    {
                        self.members.insert(
                            expr_id,
                            MemberRef::UnionCase {
                                union_def: union_def.clone(),
                                member_index: member_idx,
                            },
                        );
                        self.cases.insert(expr_id, (union_def, member_idx));
                        let out_ty = if fields.is_empty() {
                            case_ty
                        } else {
                            let param_tys: Box<[Ty]> = fields.into_iter().map(|(_, t)| t).collect();
                            Ty::func(param_tys, case_ty)
                        };
                        return self.record_expr_ty(expr_id, out_ty);
                    }
                    if !self.has_lost_part(&Ty::adt(union_def, [])) {
                        self.emit_expr(
                            expr_id,
                            T014::FieldNotOnUnion {
                                r#type: Arg::Ty(
                                    key.name.ident().map_or("union", Name::as_str).into(),
                                ),
                                name: name.clone(),
                            },
                        );
                    }
                    self.members.insert(expr_id, MemberRef::Unknown);
                    return self.record_expr_ty(expr_id, Ty::Unknown);
                }
                Resolution::Std(std_id) => {
                    let owner = std_id.name();
                    if let Some(sig) = StdLib::get().lookup_member(owner, name.as_str()) {
                        self.members.insert(
                            expr_id,
                            MemberRef::StdMember {
                                owner,
                                name: sig.name,
                            },
                        );
                        let ret = sig.ret.to_ty(None, 0, 0);
                        let params: Box<[Ty]> =
                            sig.params.iter().map(|p| p.ty.to_ty(None, 0, 0)).collect();
                        let ty = if sig.kind == MemberKind::Property {
                            ret
                        } else {
                            Ty::func(params, ret)
                        };
                        return self.record_expr_ty(expr_id, ty);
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

        // Instance member lookup.
        let base_ty = self.type_expr(base, None);
        let base_resolved = self.unifier.resolve_deep(&base_ty);
        if base_resolved.contains_unknown() {
            self.members.insert(expr_id, MemberRef::Unknown);
            return self.record_expr_ty(expr_id, Ty::Unknown);
        }

        // Handle nullable receiver. Only report `T016` (ended narrowing) when member access
        // actually fails on the wide nullable type — never on valid `s?.length`.
        let effective_base = match &base_resolved {
            Ty::Nullable(inner) if optional => inner.as_ref().clone(),
            Ty::Nullable(inner) => {
                if !self.check_narrowing_ended_diagnostic(expr_id, base) {
                    self.emit_expr(
                        expr_id,
                        T014::NullableReceiver {
                            inner: Arg::Ty(self.print_ty(inner)),
                            name: name.clone(),
                        },
                    );
                }
                self.members.insert(expr_id, MemberRef::Unknown);
                return self.record_expr_ty(expr_id, Ty::Unknown);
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

        // Check union narrowed to a new case (`shape is Circle; shape.radius`).
        let narrowed_case = NarrowEnv::expr_place(self.body, self.res, base)
            .and_then(|p| self.narrow.get(&p))
            .and_then(|n| n.case);

        let resolved =
            self.resolve_instance_member(expr_id, base, &effective_base, narrowed_case, name);
        let Some(member) = resolved else {
            self.members.insert(expr_id, MemberRef::Unknown);
            return self.record_expr_ty(expr_id, Ty::Unknown);
        };

        // Record the concrete member reference even when this exact field place is narrowed.
        self.members.insert(expr_id, member.member_ref);

        if !optional
            && let Some(place) = NarrowEnv::expr_place(self.body, self.res, expr_id)
            && let Some(narrowed) = self.narrow.get(&place)
        {
            return self.record_expr_ty(expr_id, narrowed.ty.clone());
        }

        let out_ty = if optional {
            Ty::nullable(member.ty)
        } else {
            member.ty
        };
        self.record_expr_ty(expr_id, out_ty)
    }

    pub(super) fn resolve_instance_member(
        &mut self,
        expr_id: ExprId,
        base_expr: ExprId,
        receiver: &Ty,
        narrowed_case: Option<usize>,
        name: &Name,
    ) -> Option<ResolvedMember> {
        let (peeled, is_pii) = peel_pii(receiver);
        let peeled = peeled.clone();
        // `Owned<T>` transparently accesses `T`'s members.
        let (base_ty, _) = match &peeled {
            Ty::Owned(inner) => (inner.as_ref(), true),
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
            | Ty::Fn(_)
            | Ty::Pii(_)) => (other, false),
        };

        let member_name = name.as_str();

        // 1. User types: records, unions (when narrowed to a new case), newtypes, collections, `impl` methods.
        if let Ty::Adt(adt) = base_ty {
            if let Some(member) = self.lookup_user_type_member(
                &adt.def,
                &adt.args,
                narrowed_case,
                member_name,
                is_pii,
            ) {
                return Some(member);
            }
            if let Some(member) =
                self.lookup_impl_method(&adt.def, &adt.args, base_ty, member_name, is_pii)
            {
                return Some(member);
            }
        }

        // 2. Built-in owner members (`string`, `number`, `List`, `Map`, `Result`).
        let (owner_name, owner_args): (&'static str, Vec<Ty>) = match base_ty {
            Ty::Prim(Prim::String) => ("string", Vec::new()),
            Ty::Prim(Prim::Number) => ("number", Vec::new()),
            Ty::Adt(adt) => match adt.def {
                TypeDefId::Std(id) => (id.name(), adt.args.to_vec()),
                TypeDefId::Item(_) | TypeDefId::Currency(_) => ("", Vec::new()),
            },
            Ty::Prim(Prim::Boolean)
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
            | Ty::Fn(_)
            | Ty::Pii(_)
            | Ty::Owned(_) => ("", Vec::new()),
        };

        if !owner_name.is_empty() {
            let stdlib = StdLib::get();
            if let Some(sig) = stdlib.lookup_member(owner_name, member_name) {
                let method_param_offset = owner_args.len() as u32;
                let mut subst_args = owner_args.clone();
                for _ in sig.type_params {
                    subst_args.push(Ty::Var(self.unifier.fresh()));
                }

                let raw_ret = sig
                    .ret
                    .to_ty(Some(base_ty), 0, method_param_offset)
                    .subst_params(&subst_args);
                let ret = apply_pii(raw_ret, is_pii);
                let params: Vec<(Name, Ty, bool)> = sig
                    .params
                    .iter()
                    .map(|p| {
                        let t =
                            p.ty.to_ty(Some(base_ty), 0, method_param_offset)
                                .subst_params(&subst_args);
                        (Name::new(p.name), t, p.has_default)
                    })
                    .collect();

                let ty = if sig.kind == MemberKind::Property {
                    ret.clone()
                } else {
                    Ty::func(
                        params.iter().map(|(_, t, _)| t.clone()).collect::<Vec<_>>(),
                        ret.clone(),
                    )
                };

                return Some(ResolvedMember {
                    member_ref: MemberRef::StdMember {
                        owner: sig.owner,
                        name: sig.name,
                    },
                    ty,
                    std_sig: Some(sig),
                    fn_params: Some(params),
                    fn_ret: Some(ret),
                    special: sig.special,
                    owner_type_args: owner_args,
                    needs_mut: sig.kind == MemberKind::MutatingMethod,
                    copy_twin: sig.flags.copy_twin,
                });
            }

            // Data-driven foreign-language member alias hint from `StdLib`.
            if let Some(alias) = stdlib.lookup_foreign_alias(owner_name, member_name) {
                match alias.replacement {
                    ForeignReplacement::Member(laros_member) => {
                        self.emit_expr(
                            expr_id,
                            T014::ForeignMember {
                                owner: alias.owner,
                                foreign: alias.foreign,
                                member: laros_member,
                            },
                        );
                    }
                    ForeignReplacement::Guidance(guidance) => {
                        self.emit_expr(
                            expr_id,
                            T014::ForeignGuidance {
                                owner: alias.owner,
                                foreign: alias.foreign,
                                guidance,
                            },
                        );
                    }
                }
                return None;
            }
        }

        if self.has_lost_part(base_ty) {
            return None;
        }

        // Only report `T016` (ended narrowing) here when lookup actually failed on the wide type.
        if self.check_narrowing_ended_diagnostic(expr_id, base_expr) {
            return None;
        }

        // Union field access without narrowing.
        if let Ty::Adt(adt) = base_ty
            && matches!(&adt.def, TypeDefId::Item(k) if k.kind == ItemKind::Union)
        {
            self.emit_expr(
                expr_id,
                T014::FieldNotOnUnion {
                    r#type: Arg::Ty(self.print_ty(base_ty)),
                    name: name.clone(),
                },
            );
            return None;
        }

        self.emit_expr(
            expr_id,
            T014::NoSuchMember {
                ty: Arg::Ty(self.print_ty(base_ty)),
                name: name.clone(),
            },
        );
        None
    }

    fn lookup_user_type_member(
        &self,
        def: &TypeDefId,
        args: &[Ty],
        narrowed_case: Option<usize>,
        member_name: &str,
        is_pii: bool,
    ) -> Option<ResolvedMember> {
        let TypeDefId::Item(key) = def else {
            return None;
        };
        let decl = self.db.type_decl(key)?;
        match &decl.kind {
            TypeDeclKind::Record { fields, .. } => {
                if member_name == "with" {
                    let receiver = apply_pii(Ty::adt(def.clone(), args.to_vec()), is_pii);
                    return Some(ResolvedMember {
                        member_ref: MemberRef::RecordWith { owner: def.clone() },
                        ty: receiver.clone(),
                        std_sig: None,
                        fn_params: Some(
                            fields
                                .iter()
                                .map(|f| (f.name.clone(), f.ty.subst_params(args), true))
                                .collect(),
                        ),
                        fn_ret: Some(receiver),
                        special: Some(SpecialMember::RecordWith),
                        owner_type_args: args.to_vec(),
                        needs_mut: false,
                        copy_twin: None,
                    });
                }
                let (idx, f) = fields
                    .iter()
                    .enumerate()
                    .find(|(_, f)| f.name.as_str() == member_name)?;
                Some(ResolvedMember {
                    member_ref: MemberRef::Field {
                        owner: def.clone(),
                        index: idx,
                    },
                    ty: apply_pii(f.ty.subst_params(args), is_pii),
                    std_sig: None,
                    fn_params: None,
                    fn_ret: None,
                    special: None,
                    owner_type_args: args.to_vec(),
                    needs_mut: false,
                    copy_twin: None,
                })
            }
            TypeDeclKind::Collection { fields } => {
                let (idx, f) = fields
                    .iter()
                    .enumerate()
                    .find(|(_, f)| f.name.as_str() == member_name)?;
                Some(ResolvedMember {
                    member_ref: MemberRef::Field {
                        owner: def.clone(),
                        index: idx,
                    },
                    ty: apply_pii(f.ty.clone(), is_pii),
                    std_sig: None,
                    fn_params: None,
                    fn_ret: None,
                    special: None,
                    owner_type_args: Vec::new(),
                    needs_mut: false,
                    copy_twin: None,
                })
            }
            TypeDeclKind::Newtype { inner, .. } => {
                if member_name != "value" {
                    return None;
                }
                Some(ResolvedMember {
                    member_ref: MemberRef::NewtypeValue { owner: def.clone() },
                    ty: apply_pii(inner.clone(), is_pii),
                    std_sig: None,
                    fn_params: None,
                    fn_ret: None,
                    special: Some(SpecialMember::NewtypeValue),
                    owner_type_args: Vec::new(),
                    needs_mut: false,
                    copy_twin: None,
                })
            }
            TypeDeclKind::Union { members, .. } => {
                let case_idx = narrowed_case?;
                let member = members.get(case_idx)?;
                let UnionMemberKind::NewCase { fields, .. } = &member.kind else {
                    return None;
                };
                let (f_idx, f) = fields
                    .iter()
                    .enumerate()
                    .find(|(_, f)| f.name.as_str() == member_name)?;
                Some(ResolvedMember {
                    member_ref: MemberRef::CaseField {
                        union_def: def.clone(),
                        case_index: case_idx,
                        field_index: f_idx,
                    },
                    ty: apply_pii(f.ty.subst_params(args), is_pii),
                    std_sig: None,
                    fn_params: None,
                    fn_ret: None,
                    special: None,
                    owner_type_args: args.to_vec(),
                    needs_mut: false,
                    copy_twin: None,
                })
            }
            TypeDeclKind::Interface { .. } => None,
        }
    }

    fn lookup_impl_method(
        &self,
        def: &TypeDefId,
        args: &[Ty],
        base_ty: &Ty,
        member_name: &str,
        is_pii: bool,
    ) -> Option<ResolvedMember> {
        let impls = self.db.impls_of(def);
        for block in &impls.blocks {
            if let Some(m) = block
                .methods
                .iter()
                .find(|m| m.name.as_str() == member_name)
                && let ItemSignatureKind::Function(fn_sig) = &self.db.signature(&m.key).kind
            {
                let params: Vec<(Name, Ty, bool)> = fn_sig
                    .params
                    .iter()
                    .map(|p| (p.name.clone(), p.ty.subst_self(base_ty), p.has_default))
                    .collect();
                let ret = apply_pii(fn_sig.return_ty.subst_self(base_ty), is_pii);
                let fn_ty = Ty::func(
                    params.iter().map(|(_, t, _)| t.clone()).collect::<Vec<_>>(),
                    ret.clone(),
                );
                return Some(ResolvedMember {
                    member_ref: MemberRef::ImplMethod {
                        owner: def.clone(),
                        method_key: m.key.clone(),
                        name: m.name.clone(),
                    },
                    ty: fn_ty,
                    std_sig: None,
                    fn_params: Some(params),
                    fn_ret: Some(ret),
                    special: None,
                    owner_type_args: args.to_vec(),
                    needs_mut: false,
                    copy_twin: None,
                });
            }
        }
        None
    }
}
