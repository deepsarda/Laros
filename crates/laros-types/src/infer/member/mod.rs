//! Member access resolution & typing: fields, those of a narrowed case and of every case of a union, `impl` methods,
//! the library's functions, names of other languages, and nullable receiver diagnostics.

mod every_case;
mod project;
mod unknown;

pub(in crate::infer) use unknown::written_path;

use laros_base::{ItemKey, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T014;
use laros_hir::{
    ExprId, Item, LibraryFile, LibraryFunction, LibraryOwner, Resolution, StdId, StdKind,
};

use crate::decl::{DeclDb, ItemSignatureKind, TypeDeclKind, UnionMemberKind};
use crate::fits::{
    FitResult, FitSite, apply_pii, as_field_ty, fits, method_of_a_labeled, peel_pii, worked_out,
};
use crate::library::{forms_of, is_written_with_braces, members_of};
use crate::ty::{Ty, TypeDefId, TypeParamId};

use super::InferCtx;
use super::call::{Called, InnerFunction};
use super::cases_left::{CasesLeft, Narrowed};
use super::owned::is_owned;
use super::result::MemberRef;

/// What a name behind a `.` is.
pub(super) enum Member {
    /// A field, a fact of the library, or the `value` of a newtype.
    Value { member: MemberRef, ty: Ty },
    /// `.with(…)` of a record, which takes its fields, or of a union, which takes those that every case has.
    With {
        member: MemberRef,
        ty: Ty,
        fields: Vec<(Name, Ty)>,
    },
    /// A function of an `impl`, or of the interface that a `where` names, on the value `on`.
    Method {
        member: MemberRef,
        key: ItemKey,
        on: Ty,
        /// Whether it stands behind a `Pii`, which the result then has too, unless it's a yes or no.
        is_pii: bool,
    },
    /// A function of a store.
    StoreFunction {
        member: MemberRef,
        function: InnerFunction,
    },
    /// A function of the library or of a package, on the value `on`.
    Library {
        forms: Vec<LibraryFunction>,
        on: Ty,
        /// Whether it stands behind a `Pii`, which the result then has too, unless it's a yes or no.
        is_pii: bool,
    },
}

impl InferCtx<'_> {
    /// Types `base.name` or `base?.name`, recording `self.types.members[expr_id]` and returning the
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
            self.types.members.insert(expr_id, MemberRef::ProjectMember);
            let ty = self.type_project_member(expr_id, proj);
            let ty = self.type_of_place(expr_id, ty);
            return self.record_expr_ty(expr_id, ty);
        }

        // A case written with its union's name: `Shape.Circle`, `Weekday.Monday`.
        if let Some(union_def) = self.union_named(base) {
            let type_args = self.type_args_of_union(&union_def, &[]);
            let union = Ty::adt(union_def, type_args);
            if let Some(case) = self.case_named(&union, name) {
                self.types.members.insert(expr_id, case.as_member());
                let ty = self.type_named_case(expr_id, case);
                return self.record_expr_ty(expr_id, ty);
            }
        }

        // A function or a fact on a type's or a module's name: `List.range`, `math.pi`.
        if let Some(&Resolution::Std(std_id)) = self.res.expr_resolutions.get(base) {
            let forms = LibraryFile::forms(LibraryOwner::Std(std_id), name, false);
            if let Some((member, ty)) = self.type_of_library_function(expr_id, forms, None) {
                self.types.members.insert(expr_id, member);
                return self.record_expr_ty(expr_id, ty);
            }
            if let Some(constant) = constant_of(std_id, name)
                && let ItemSignatureKind::Constant { ty } = &self.db.signature(&constant.key).kind
            {
                let ty = ty.clone();
                let member = MemberRef::StdMember {
                    key: constant.key.clone(),
                    updates: false,
                };
                self.types.members.insert(expr_id, member);
                return self.record_expr_ty(expr_id, ty);
            }
        }

        if let Some(union_def) = self.union_without_value(base) {
            let union = Ty::adt(union_def, []);
            if !self.has_lost_part(&union) {
                let all = &CasesLeft::All;
                self.report_no_member(expr_id, base, (&union, false), all, name);
            }
            self.types.members.insert(expr_id, MemberRef::Unknown);
            return self.record_expr_ty(expr_id, Ty::Unknown);
        }
        self.report_on_library_name(expr_id, base, name);

        // Instance member lookup.
        let base_ty = self.type_base(expr_id, base, name);
        let base_resolved = self.unifier.resolve_deep(&base_ty);
        let base_resolved = if optional {
            self.behind_question_dot(expr_id, expr_id, base, base_resolved)
        } else {
            self.go_on_to_member(expr_id, base, base_resolved, name)
        };
        if base_resolved.contains_unknown() {
            self.types.members.insert(expr_id, MemberRef::Unknown);
            return self.record_expr_ty(expr_id, Ty::Unknown);
        }

        let (effective_base, null_skips_it) = self.start_of_step(base, base_resolved, optional);
        let Some(member) = self.member_of_step(expr_id, base, &effective_base, name) else {
            self.types.members.insert(expr_id, MemberRef::Unknown);
            return self.record_expr_ty(expr_id, Ty::Unknown);
        };

        let (member, ty) = match member {
            Member::Value { member, ty } => (member, ty),
            // Each field is an option, so without its call it's a function that takes nothing.
            Member::With { member, ty, .. } => (member, Ty::func([], ty)),
            Member::Method {
                member,
                key,
                on,
                is_pii,
            } => {
                let ty = self.type_of_function(expr_id, &key, Some(&on));
                (member, if is_pii { method_of_a_labeled(&ty) } else { ty })
            }
            Member::StoreFunction { member, function } => {
                let called = Called::of_inner(&function, "");
                (member, self.type_as_value(expr_id, &called))
            }
            Member::Library { forms, on, is_pii } => {
                let function = self.type_of_library_function(expr_id, forms, Some(&on));
                let (member, ty) = function.unwrap_or((MemberRef::Unknown, Ty::Unknown));
                (member, if is_pii { method_of_a_labeled(&ty) } else { ty })
            }
        };

        // Record the concrete member reference even when this exact field place is narrowed.
        self.types.members.insert(expr_id, member);

        let ty = self.end_of_step(expr_id, ty, null_skips_it);
        let ty = self.type_of_place(expr_id, ty);
        self.record_expr_ty(expr_id, ty)
    }

    /// What a step behind `base` works on, and whether a `null` skips the step. One does behind `?.`, at an index
    /// that's read, and in the rest of a chain: `a?.b.c` is `null` as a whole where `a` is, so `.c` works on the `b`
    /// of an `a` that's there (Language specification → Expressions → Member access and indexing, rules 2 and 3).
    pub(super) fn start_of_step(&self, base: ExprId, ty: Ty, optional: bool) -> (Ty, bool) {
        if let Ty::Nullable(inner) = &ty
            && (optional || self.nulls_of_chain.contains(&base))
        {
            return (inner.as_ref().clone(), true);
        }
        (ty, false)
    }

    /// Reads what stands in a step, like an argument, which doesn't run where a `null` skips it.
    pub(super) fn read_in_step(
        &mut self,
        null_skips_it: bool,
        read: impl FnOnce(&mut Self) -> Ty,
    ) -> Ty {
        if null_skips_it {
            self.read_maybe(&[], read)
        } else {
            read(self)
        }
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

    /// The type of `expr_id` where code reads or calls it: the `declared` one, or what a test made of the name or the
    /// field path that it is. Where that's a member of the declared union, it notes the cases that the value is read
    /// out of. What a test says of a `Field` is about its value, so [`read_field`](Self::read_field) asks for it.
    pub(super) fn type_of_place(&mut self, expr_id: ExprId, declared: Ty) -> Ty {
        // It may have been read before, by another type.
        self.types.read_out_of.remove(&expr_id);
        let had_none = |_: &Self, before: &Narrowed| !matches!(before.ty, Ty::Nullable(_));
        if let Some(message) = self.mistake_of_ended_test(expr_id, had_none) {
            self.null_is_back.insert(expr_id, message);
        }
        let tested = self.tested(expr_id, &declared);
        let is_there = |it: &Narrowed| !matches!(it.ty, Ty::Nullable(_));
        let has_value = tested.as_ref().is_some_and(is_there);
        if has_value && matches!(declared, Ty::Nullable(_)) {
            self.tested_for_null.insert(expr_id);
        }
        if as_field_ty(declared.behind_null()).is_some() {
            // Where there's a value, there's a field that has it.
            return if has_value {
                declared.behind_null().clone()
            } else {
                declared
            };
        }
        let Some(tested) = tested else {
            return declared;
        };
        let ty = self.unifier.resolve_deep(&tested.ty);
        let declared = self.unifier.resolve_deep(&declared);
        // That a test finds it to be the caller's own counts only where that's asked for.
        let ty = if is_owned(&declared) {
            ty
        } else {
            ty.without_owner()
        };
        if let FitResult::IntoUnion(cases) = fits(self.db, &ty, &declared, FitSite::Normal) {
            self.types.read_out_of.insert(expr_id, cases);
        }
        ty
    }

    /// The member `name` that the `step` behind `base` reads or calls, or an error at that step. `on` is what
    /// [`start_of_step`](Self::start_of_step) gives for the base.
    pub(super) fn member_of_step(
        &mut self,
        step: ExprId,
        base: ExprId,
        on: &Ty,
        name: &Name,
    ) -> Option<Member> {
        if let Ty::Nullable(inner) = on {
            if self.target_steps.contains_key(&step) {
                self.emit_null_in_target(step);
            } else if inner.is_live() && !self.has_member(inner, &CasesLeft::All, name) {
                // `save.status.value`: with a `?.` it would have no such member either.
                self.report_no_member(step, base, (inner, false), &CasesLeft::All, name);
            } else {
                self.emit_expr(
                    step,
                    T014::NullableReceiver {
                        inner: Arg::Ty(self.print_ty(inner)),
                        name: name.clone(),
                    },
                );
            }
            return None;
        }
        let left = self.left_of(base, on);
        self.resolve_instance_member(step, base, on, &left, name)
    }

    /// Finds the member `name` of a value of type `receiver`, of which these cases are `left`, or gives an error at
    /// `expr_id`.
    fn resolve_instance_member(
        &mut self,
        expr_id: ExprId,
        base_expr: ExprId,
        receiver: &Ty,
        left: &CasesLeft,
        name: &Name,
    ) -> Option<Member> {
        let (base_ty, is_pii) = holder_of(receiver);
        if is_pii {
            // The label has a function of its own, which takes it off: `email.reveal("…")`.
            let forms = LibraryFile::forms(LibraryOwner::Std(StdId::PII), name, true);
            if !forms.is_empty() {
                let (on, is_pii) = (receiver.clone(), false);
                return Some(Member::Library { forms, on, is_pii });
            }
        }
        let members_of = members_of(base_ty);

        if let Some((def, args)) = &members_of {
            if let Some(member) = self.declared_member(def, args, left, name, is_pii) {
                return Some(member);
            }
            if let Some(member) = self.impl_method(def, base_ty, name, is_pii) {
                return Some(member);
            }
        }
        let forms = members_of.as_ref();
        let mut forms = forms.map_or_else(Vec::new, |(def, _)| forms_of(self.db, def, name, true));
        if forms.is_empty() {
            forms = LibraryFile::forms(LibraryOwner::AnyValue, name, true);
        }
        if !forms.is_empty() {
            let (on, is_pii) = self.receiver_for(&forms, base_ty, is_pii);
            return Some(Member::Library { forms, on, is_pii });
        }
        let in_cases = self.in_every_case(base_ty, left, name, is_pii);
        let of_union = (base_ty, left);
        let member = self.member_of_every_case(expr_id, of_union, (name, is_pii), &in_cases);
        if member.is_some() {
            return member;
        }
        if *base_ty == Ty::JsValue {
            let name = name.clone();
            self.emit_expr(expr_id, T014::InsideJsValue { name });
            return None;
        }
        if self.report_member_word(expr_id, base_expr, base_ty, name) {
            return None;
        }

        if let Ty::Param(param) = base_ty
            && let Some(member) = self.promised_method(*param, name, is_pii)
        {
            return Some(member);
        }

        if self.takes_any_name(base_ty) {
            let (member, ty) = (MemberRef::UnnamedField, Ty::JsValue);
            return Some(Member::Value { member, ty });
        }
        if self.has_lost_part(base_ty) || in_cases.is_open {
            return None;
        }

        // `format.date(day)`, where `format` is a local `string`.
        if let Some(module) = self.hidden_module_with(base_expr, name) {
            self.emit_expr(expr_id, T014::ShadowedStdModule { name: module });
            return None;
        }

        let had_it =
            |this: &Self, before: &Narrowed| this.has_member(&before.ty, &before.left, name);
        if let Some(message) = self.mistake_of_ended_test(base_expr, had_it) {
            self.emit_expr(expr_id, message);
            return None;
        }
        let has_it = |this: &Self, value: &Ty| this.has_member(value, &CasesLeft::All, name);
        if let Some(message) = self.still_closed(base_ty, has_it) {
            self.emit_expr(base_expr, message);
            return None;
        }

        self.report_no_member(expr_id, base_expr, (base_ty, is_pii), left, name);
        None
    }

    /// Whether a `ty` is an object of a package that says that it has other names too: `{ [name: string]: number }`.
    fn takes_any_name(&self, ty: &Ty) -> bool {
        let Ty::Adt(adt) = ty else {
            return false;
        };
        let decl = adt.def.key().and_then(|key| self.db.type_decl(key));
        let kind = decl.as_ref().map(|decl| &decl.kind);
        matches!(
            kind,
            Some(TypeDeclKind::Foreign {
                takes_any_name: true,
                ..
            })
        )
    }

    /// The module of the library that the local variable `base` hides, if it has a member `name`.
    fn hidden_module_with(&self, base: ExprId, name: &Name) -> Option<Name> {
        let Resolution::Local(local) = self.res.expr_resolutions.get(base)? else {
            return None;
        };
        let module = self.res.shadowed_std_modules.get(*local)?;
        let id = StdId::of(module.as_str(), StdKind::Module)?;
        let owner = LibraryOwner::Std(id);
        let has_member =
            !LibraryFile::forms(owner, name, false).is_empty() || constant_of(id, name).is_some();
        has_member.then(|| module.clone())
    }

    /// Whether a value of the type `ty`, of which these cases are `left`, or what a `T?` holds, has a member `name`.
    pub(super) fn has_member(&self, ty: &Ty, left: &CasesLeft, name: &Name) -> bool {
        let (ty, left) = (ty.behind_null(), &left.behind_null(ty));
        let in_cases = || self.in_every_case(ty, left, name, false);
        self.has_own_member(ty, left, name) || in_cases().member(false).is_some()
    }

    /// Whether a `ty` has a member `name` that isn't only a field of every case of the union that it is.
    fn has_own_member(&self, ty: &Ty, left: &CasesLeft, name: &Name) -> bool {
        members_of(ty).is_some_and(|(def, args)| {
            self.declared_member(&def, args, left, name, false)
                .is_some()
                || self.impl_method(&def, ty, name, false).is_some()
                || !forms_of(self.db, &def, name, true).is_empty()
        })
    }

    /// The member `name` that the declaration of the type `def` gives it: a field, a fact, `.with(…)`,
    /// `.value`, or a function of a store.
    pub(in crate::infer) fn declared_member(
        &self,
        def: &TypeDefId,
        args: &[Ty],
        left: &CasesLeft,
        name: &Name,
        is_pii: bool,
    ) -> Option<Member> {
        let decl = self.db.type_decl(def.key()?)?;
        let value = |member: MemberRef, ty: Ty| {
            let ty = apply_pii(ty, is_pii);
            Some(Member::Value { member, ty })
        };
        match &decl.kind {
            TypeDeclKind::Record { fields, .. }
            | TypeDeclKind::Collection { fields }
            | TypeDeclKind::Foreign { fields, .. } => {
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
                let Some(index) = fields.iter().position(|field| field.name == *name) else {
                    return self.field_of_form(def, args, name);
                };
                let ty = fields[index].ty_in(&Ty::adt(def.clone(), args.to_vec()));
                // A read whose function reports nothing has no `p.partial`.
                if ty == Ty::Void {
                    return None;
                }
                let owner = def.clone();
                let member = MemberRef::Field { owner, index };
                // What the library tells of a value is worked out. A field of the app is stored.
                if matches!(def, TypeDefId::Std(_)) {
                    let ty = worked_out(&fields[index].ty, ty, is_pii);
                    return Some(Member::Value { member, ty });
                }
                value(member, ty)
            }
            TypeDeclKind::Store { values, functions } => {
                if let Some(index) = values.iter().position(|value| value.name == *name) {
                    let owner = def.clone();
                    return value(MemberRef::Field { owner, index }, values[index].ty.clone());
                }
                let function = functions.iter().find(|function| function.name == *name)?;
                Some(Member::StoreFunction {
                    member: MemberRef::StoreFunction {
                        owner: def.clone(),
                        name: name.clone(),
                    },
                    function: InnerFunction {
                        sig: function.sig.clone(),
                        outer: 0,
                    },
                })
            }
            TypeDeclKind::Newtype { inner, .. } if name.as_str() == "value" => value(
                MemberRef::NewtypeValue { owner: def.clone() },
                inner.clone(),
            ),
            TypeDeclKind::Union { members, .. } => {
                let case_index = left.only()?;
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
        let method = methods.find(|method| method.name == *name)?;
        Some(Member::Method {
            member: MemberRef::ImplMethod {
                owner: def.clone(),
                method_key: method.key.clone(),
                name: name.clone(),
            },
            key: method.key.clone(),
            on: base_ty.clone(),
            is_pii,
        })
    }

    /// The function `name` that the `where` of the function around it promises for its type parameter
    /// `param`: `a.compare(b)`, where `T is Comparable`.
    fn promised_method(&self, param: TypeParamId, name: &Name, is_pii: bool) -> Option<Member> {
        let constraints = self.around.constraints.iter().enumerate();
        let mut of_param = constraints.filter(|(_, it)| it.param == param);
        of_param.find_map(|(constraint, it)| {
            let decl = self.db.type_decl(it.interface.as_ref()?.key()?)?;
            let TypeDeclKind::Interface { methods } = &decl.kind else {
                return None;
            };
            let method = methods.iter().find(|method| method.name == *name)?;
            Some(Member::Method {
                member: MemberRef::ConstraintMethod {
                    constraint,
                    method_key: method.key.clone(),
                    name: name.clone(),
                },
                key: method.key.clone(),
                on: Ty::Param(param),
                is_pii,
            })
        })
    }
}

/// What has the members of a `ty`, and whether it stands behind a `Pii`. An `Owned<T>` has those of its `T`.
fn holder_of(ty: &Ty) -> (&Ty, bool) {
    let (value, is_pii) = peel_pii(ty);
    if let Ty::Owned(inner) = value {
        (inner, is_pii)
    } else {
        (value, is_pii)
    }
}

/// The constant that code reads as `name` on the name of the library's type or module `id`.
fn constant_of(id: StdId, name: &Name) -> Option<&'static Item> {
    LibraryFile::constants(LibraryOwner::Std(id)).find(|constant| constant.name == *name)
}
