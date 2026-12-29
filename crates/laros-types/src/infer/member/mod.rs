//! Member access resolution & typing: fields, narrowed union case fields, `impl` methods, the
//! library's functions, names of other languages, and nullable receiver diagnostics.

mod special;

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T014;
use laros_diagnostics::words::{MemberWord, member_word};
use laros_hir::{ExprId, LibraryFile, LibraryFunction, LibraryOwner, Resolution, StdId, StdKind};

use crate::decl::{DeclDb, ItemSignatureKind, TypeDeclKind, UnionMemberKind};
use crate::fits::{apply_pii, peel_pii};
use crate::library::{is_written_with_braces, members_of};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::narrow::NarrowEnv;
use super::result::MemberRef;

/// What a name behind a `.` is.
pub(super) enum Member {
    /// A field, a fact of the library, or the `value` of a newtype.
    Value { member: MemberRef, ty: Ty },
    /// `.with(…)` of a record, which takes its fields.
    With {
        member: MemberRef,
        ty: Ty,
        fields: Vec<(Name, Ty)>,
    },
    /// A method of an `impl`: each parameter with its type, and whether it has a default.
    Method {
        member: MemberRef,
        params: Vec<(Name, Ty, bool)>,
        ret: Ty,
    },
    /// A function of the library, on the value `on`.
    Library {
        forms: Vec<&'static LibraryFunction>,
        on: Ty,
        /// Whether it stands behind a `Pii`, which the result then has too.
        is_pii: bool,
    },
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
                    let forms = LibraryFile::forms(LibraryOwner::Std(std_id), name, false);
                    if let Some((member, ty)) = self.type_of_library_function(&forms, None) {
                        self.members.insert(expr_id, member);
                        return self.record_expr_ty(expr_id, ty);
                    }
                    if std_id.kind() == StdKind::Module
                        && let module = TypeDefId::Std(std_id)
                        && let Some(Member::Value { member, ty }) =
                            self.declared_member(&module, &[], None, name, false)
                    {
                        self.members.insert(expr_id, member);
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
        let (effective_base, null_skips_it) = self.start_of_step(base, base_resolved, optional);
        if let Ty::Nullable(inner) = &effective_base {
            if self.target_steps.contains_key(&expr_id) {
                self.emit_null_in_target(expr_id);
            } else if !self.check_narrowing_ended_diagnostic(expr_id, base) {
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

        let (member, ty) = match member {
            Member::Value { member, ty } | Member::With { member, ty, .. } => (member, ty),
            Member::Method {
                member,
                params,
                ret,
            } => {
                let params: Vec<Ty> = params.into_iter().map(|(_, ty, _)| ty).collect();
                (member, Ty::func(params, ret))
            }
            Member::Library { forms, on, .. } => self
                .type_of_library_function(&forms, Some(&on))
                .unwrap_or((MemberRef::Unknown, Ty::Unknown)),
        };

        // Record the concrete member reference even when this exact field place is narrowed.
        self.members.insert(expr_id, member);

        if !optional
            && let Some(place) = NarrowEnv::expr_place(self.body, self.res, expr_id)
            && let Some(narrowed) = self.narrow.get(&place)
        {
            return self.record_expr_ty(expr_id, narrowed.ty.clone());
        }

        let out_ty = self.end_of_step(expr_id, ty, null_skips_it);
        self.record_expr_ty(expr_id, out_ty)
    }

    /// What a step behind `base` works on, and whether a `null` skips the step. One does behind `?.`, and in the
    /// rest of its chain: `a?.b.c` is `null` as a whole where `a` is, so `.c` works on the `b` of an `a` that's
    /// there (Language specification → Expressions → Member access and indexing, rule 2).
    pub(super) fn start_of_step(&self, base: ExprId, ty: Ty, optional: bool) -> (Ty, bool) {
        if let Ty::Nullable(inner) = &ty
            && (optional || self.nulls_of_chain.contains(&base))
        {
            return (inner.as_ref().clone(), true);
        }
        // Without a `null` in front, `?.` skips nothing: `findAll()?.length`.
        (ty, false)
    }

    /// The type of a step that gives a `ty`, or `null` where one skips it.
    pub(super) fn end_of_step(&mut self, step: ExprId, ty: Ty, null_skips_it: bool) -> Ty {
        if !null_skips_it {
            return ty;
        }
        // A `null` that the step gives itself isn't the chain's: the next step has to look for it.
        if !matches!(self.unifier.resolve_deep(&ty), Ty::Nullable(_)) {
            self.nulls_of_chain.insert(step);
        }
        Ty::nullable(ty)
    }

    /// Finds the member `name` of a value of type `receiver`, or gives an error at `expr_id`.
    pub(super) fn resolve_instance_member(
        &mut self,
        expr_id: ExprId,
        base_expr: ExprId,
        receiver: &Ty,
        narrowed_case: Option<usize>,
        name: &Name,
    ) -> Option<Member> {
        let (peeled, is_pii) = peel_pii(receiver);
        // An `Owned<T>` has the members of its `T`.
        let base_ty = if let Ty::Owned(inner) = peeled {
            inner
        } else {
            peeled
        };
        let members_of = members_of(base_ty);

        if let Some((def, args)) = &members_of {
            if let Some(member) = self.declared_member(def, args, narrowed_case, name, is_pii) {
                return Some(member);
            }
            if let Some(member) = self.impl_method(def, base_ty, name, is_pii) {
                return Some(member);
            }
            if let TypeDefId::Std(id) = def {
                let forms = LibraryFile::forms(LibraryOwner::Std(*id), name, true);
                if !forms.is_empty() {
                    return Some(Member::Library {
                        forms,
                        on: base_ty.clone(),
                        is_pii,
                    });
                }
                if let Some(laros) = member_word(id.name(), name.as_str()) {
                    self.emit_member_word(expr_id, id.name(), name, laros);
                    return None;
                }
            }
        }

        if self.has_lost_part(base_ty) {
            return None;
        }

        // `format.date(day)`, where `format` is a local `string`.
        if let Some(module) = self.hidden_module_with(base_expr, name) {
            self.emit_expr(expr_id, T014::ShadowedStdModule { name: module });
            return None;
        }

        // Only report `T016` (ended narrowing) here when lookup actually failed on the wide type.
        if self.check_narrowing_ended_diagnostic(expr_id, base_expr)
            || self.emit_not_yet_open(base_expr, base_ty, |this, value| {
                this.has_member(value, name)
            })
        {
            return None;
        }

        let ty = Arg::Ty(self.print_ty(base_ty));
        let name = name.clone();
        let key = members_of.as_ref().and_then(|(def, _)| def.key());
        if key.is_some_and(|key| key.kind == ItemKind::Union) {
            self.emit_expr(expr_id, T014::FieldNotOnUnion { r#type: ty, name });
        } else {
            self.emit_expr(expr_id, T014::NoSuchMember { ty, name });
        }
        None
    }

    /// The module of the library that the local variable `base` hides, if it has a member `name`.
    fn hidden_module_with(&self, base: ExprId, name: &Name) -> Option<Name> {
        let Resolution::Local(local) = self.res.expr_resolutions.get(base)? else {
            return None;
        };
        let module = self.res.shadowed_std_modules.get(*local)?;
        let id = StdId::of(module.as_str(), StdKind::Module)?;
        let is_function = !LibraryFile::forms(LibraryOwner::Std(id), name, false).is_empty();
        let has_member = is_function
            || self
                .declared_member(&TypeDefId::Std(id), &[], None, name, false)
                .is_some();
        has_member.then(|| module.clone())
    }

    /// Whether a value of the type `ty`, or what a `T?` holds, has a member `name`.
    fn has_member(&self, ty: &Ty, name: &Name) -> bool {
        let ty = ty.behind_null();
        members_of(ty).is_some_and(|(def, args)| {
            let is_of_the_library =
                |id| !LibraryFile::forms(LibraryOwner::Std(id), name, true).is_empty();
            self.declared_member(&def, args, None, name, false)
                .is_some()
                || self.impl_method(&def, ty, name, false).is_some()
                || matches!(def, TypeDefId::Std(id) if is_of_the_library(id))
        })
    }

    /// The error for a member called as in another language, `names.push(x)`.
    fn emit_member_word(
        &mut self,
        expr_id: ExprId,
        owner: &'static str,
        foreign: &Name,
        laros: MemberWord,
    ) {
        let foreign = foreign.as_str().to_owned();
        match laros {
            MemberWord::Member(member) => self.emit_expr(
                expr_id,
                T014::ForeignMember {
                    owner,
                    foreign,
                    member,
                },
            ),
            MemberWord::Guidance(guidance) => self.emit_expr(
                expr_id,
                T014::ForeignGuidance {
                    owner,
                    foreign,
                    guidance,
                },
            ),
        }
    }

    /// The member `name` that the declaration of the type `def` gives it: a field, a fact, `.with(…)` or
    /// `.value`.
    fn declared_member(
        &self,
        def: &TypeDefId,
        args: &[Ty],
        narrowed_case: Option<usize>,
        name: &Name,
        is_pii: bool,
    ) -> Option<Member> {
        let decl = self.db.type_decl(def.key()?)?;
        let value = |member: MemberRef, ty: Ty| {
            let ty = apply_pii(ty, is_pii);
            Some(Member::Value { member, ty })
        };
        match &decl.kind {
            TypeDeclKind::Record { fields, .. } | TypeDeclKind::Collection { fields } => {
                let is_record = matches!(decl.kind, TypeDeclKind::Record { .. });
                if is_record && name.as_str() == "with" && is_written_with_braces(def) {
                    let fields = fields.iter();
                    return Some(Member::With {
                        member: MemberRef::RecordWith { owner: def.clone() },
                        ty: apply_pii(Ty::adt(def.clone(), args.to_vec()), is_pii),
                        fields: fields
                            .map(|field| (field.name.clone(), field.ty.subst_params(args)))
                            .collect(),
                    });
                }
                let index = fields.iter().position(|field| field.name == *name)?;
                let owner = def.clone();
                value(
                    MemberRef::Field { owner, index },
                    fields[index].ty.subst_params(args),
                )
            }
            TypeDeclKind::Newtype { inner, .. } if name.as_str() == "value" => value(
                MemberRef::NewtypeValue { owner: def.clone() },
                inner.clone(),
            ),
            TypeDeclKind::Union { members, .. } => {
                let case_index = narrowed_case?;
                let UnionMemberKind::NewCase { fields, .. } = &members.get(case_index)?.kind else {
                    return None;
                };
                let field_index = fields.iter().position(|field| field.name == *name)?;
                value(
                    MemberRef::CaseField {
                        union_def: def.clone(),
                        case_index,
                        field_index,
                    },
                    fields[field_index].ty.subst_params(args),
                )
            }
            TypeDeclKind::Newtype { .. } | TypeDeclKind::Interface { .. } => None,
        }
    }

    fn impl_method(
        &self,
        def: &TypeDefId,
        base_ty: &Ty,
        name: &Name,
        is_pii: bool,
    ) -> Option<Member> {
        let impls = self.db.impls_of(def);
        let mut methods = impls.blocks.iter().flat_map(|block| &block.methods);
        methods.find_map(|method| {
            let signature = (method.name == *name).then(|| self.db.signature(&method.key))?;
            let ItemSignatureKind::Function(sig) = &signature.kind else {
                return None;
            };
            Some(Member::Method {
                member: MemberRef::ImplMethod {
                    owner: def.clone(),
                    method_key: method.key.clone(),
                    name: method.name.clone(),
                },
                params: sig
                    .params
                    .iter()
                    .map(|p| (p.name.clone(), p.ty.subst_self(base_ty), p.has_default))
                    .collect(),
                ret: apply_pii(sig.return_ty.subst_self(base_ty), is_pii),
            })
        })
    }
}
