//! Method calls and static member calls (`xs.map(...)`, `record.with(...)`, `log.info(...)`,
//! `Shape.Circle(1)`, `number.parse(...)`).

use laros_base::{ItemKey, Name};
use laros_diagnostics::messages::T015;
use laros_hir::{
    CallArg, Expr, ExprId, LibraryFile, LibraryOwner, Literal, ProjectMember, Resolution, TypeRefId,
};

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::assign::UpdatingCall;
use super::super::member::Member;
use super::super::narrow::ChangedPlace;
use super::super::near_names::{left_of, name_in};
use super::super::result::MemberRef;
use super::args::AskedParam;
use super::function::{Called, Receiver};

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
        if let Some(&Resolution::Std(std_id)) = self.res.expr_resolutions.get(base)
            && std_id.name() == "log"
            && let [form, ..] = &LibraryFile::forms(LibraryOwner::Std(std_id), name, false)[..]
        {
            self.record_library_function(callee, form.key.clone());
            self.call_log(expr_id, name, args);
            return Ty::Void;
        }

        // `db.trips.add(trip)`, and `lib.parse(text)` of a file that's imported whole.
        let member = self.res.member_resolutions.get(callee).cloned();
        if let Some(ProjectMember::DbFunction(key) | ProjectMember::Shared(key)) = member {
            self.types.members.insert(callee, MemberRef::ProjectMember);
            return self.call_item(expr_id, callee, &key, type_args, args, expected);
        } else if let Some(ProjectMember::Unknown) = member {
            self.read_args(args);
            return Ty::Unknown;
        }

        // A case written with its union's name: `Shape.Circle(1)`, `Result.Ok(1)`.
        if let Some(union_def) = self.union_named(base) {
            let type_args = self.type_args_of_union(&union_def, type_args);
            if let Some(case) = self.case_named(&Ty::adt(union_def, type_args), name) {
                self.types.members.insert(callee, case.as_member());
                return self.call_named_case(expr_id, case, args, expected);
            }
        }

        // A function on a type's or a module's name: `List.range(0, 5)`, `number.parse(text)`.
        if let Some(&Resolution::Std(std_id)) = self.res.expr_resolutions.get(base) {
            if std_id.name() == "http" {
                // There it's never right, so the function needs no mark for it.
                if self.is_http_in_browser(base) {
                    self.read_args(args);
                    return Ty::Unknown;
                }
                self.check_marked(expr_id, &format!("http.{name}"));
            }
            let undeclared = self
                .call_together(expr_id, std_id, name, args, expected)
                .or_else(|| self.call_link_here(expr_id, std_id, name, args));
            if let Some(ty) = undeclared {
                let key = LibraryFile::key_of_undeclared(std_id, name);
                self.record_library_function(callee, key);
                return ty;
            }
            let forms = LibraryFile::forms(LibraryOwner::Std(std_id), name, false);
            if let Some(ret) = self.call_library(
                expr_id, callee, name, forms, None, type_args, args, expected,
            ) {
                return ret;
            }
        }
        self.report_on_library_name(callee, base, name);

        // Instance method call: `base.name(args)`.
        let base_ty = self.type_receiver(base, name);
        let base_resolved = self.unifier.resolve_deep(&base_ty);
        let base_resolved = if optional {
            self.behind_question_dot(callee, expr_id, base, base_resolved)
        } else {
            self.go_on_to_member(expr_id, base, base_resolved, name)
        };
        if base_resolved.contains_unknown() {
            self.read_args(args);
            return Ty::Unknown;
        }

        // What every `T?` has: `user.orBug("…")`.
        if matches!(base_resolved, Ty::Nullable(_)) && !optional {
            let forms = LibraryFile::forms(LibraryOwner::Nullable, name, true);
            let on = Receiver {
                expr: base,
                ty: base_resolved.clone(),
                is_labeled: false,
            };
            if let Some(ret) = self.call_library(
                expr_id,
                callee,
                name,
                forms,
                Some(on),
                type_args,
                args,
                expected,
            ) {
                return ret;
            }
        }

        let (effective_base, null_skips_it) = self.start_of_step(base, base_resolved, optional);
        let Some(member) = self.member_of_step(callee, base, &effective_base, name) else {
            self.read_args(args);
            return Ty::Unknown;
        };
        let ret = self.read_in_step(null_skips_it, |this| {
            let on = (base, &effective_base);
            this.call_member(expr_id, callee, on, name, member, type_args, args, expected)
        });
        self.end_of_step(expr_id, ret, null_skips_it)
    }

    /// Calls the `member` called `name` of `base`, whose type is given with it.
    #[allow(clippy::too_many_arguments)]
    fn call_member(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        (base, base_ty): (ExprId, &Ty),
        name: &Name,
        member: Member,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let updating = if let Member::Library { forms, .. } = &member {
            let mut forms = forms.iter();
            forms.find(|form| form.marks.updates.as_ref() == Some(name))
        } else {
            None
        };
        let updating = updating.map(|form| UpdatingCall {
            call: expr_id,
            name,
            twin: form.key.name.ident().cloned().unwrap_or_else(Name::missing),
        });
        self.check_receiver(callee, base, updating.as_ref());
        let updates = updating.is_some();

        let ret = match member {
            Member::Library { forms, on, is_pii } => {
                let on = Receiver {
                    expr: base,
                    ty: on,
                    is_labeled: is_pii,
                };
                let given = self.call_library(
                    expr_id,
                    callee,
                    name,
                    forms,
                    Some(on),
                    type_args,
                    args,
                    expected,
                );
                self.check_steering(base, name, args);
                if name.as_str() == "split" {
                    self.check_split(args);
                }
                given.unwrap_or(Ty::Unknown)
            }
            Member::With { member, ty, fields } => {
                self.types.members.insert(callee, member);
                self.check_with(expr_id, (base, base_ty), &fields, args);
                ty
            }
            Member::Method {
                member,
                key,
                on,
                is_pii,
            } => {
                self.types.members.insert(callee, member);
                let signature = self.db.signature(&key);
                if let ItemSignatureKind::Function(sig) = &signature.kind {
                    let called = Called {
                        self_ty: Some(&on),
                        on_a_labeled: is_pii,
                        ..Called::new(sig, name.as_str())
                    };
                    self.call_function(expr_id, &called, type_args, args, expected)
                } else {
                    Ty::Unknown
                }
            }
            Member::StoreFunction { member, function } => {
                self.types.members.insert(callee, member);
                let called = Called::of_inner(&function, name.as_str());
                self.call_function(expr_id, &called, type_args, args, expected)
            }
            // Only a field that holds a function can be called.
            Member::Value { member, ty } => {
                self.types.members.insert(callee, member);
                let ty = self.type_of_place(callee, ty);
                let name = name.as_str();
                self.call_value(expr_id, callee, name, &ty, type_args, args, expected)
            }
        };
        if updates {
            // Last, since what's given to it is read before the change.
            self.end_narrowing_of(ChangedPlace::of_call(self.body, self.res, callee));
        }
        ret
    }

    /// Hands on that `callee` means the library's function with the `key`.
    fn record_library_function(&mut self, callee: ExprId, key: ItemKey) {
        let updates = false;
        let member = MemberRef::StdMember { key, updates };
        self.types.members.insert(callee, member);
    }

    /// Reports the empty text right in a `split("")`, which gives the characters in JavaScript.
    fn check_split(&mut self, args: &[CallArg]) {
        if let [at, ..] = args
            && let Expr::Lit(Literal::String(text)) = &self.body.exprs[at.value]
            && text.is_empty()
        {
            self.emit_expr(at.value, T015::SplitAtNothing {});
        }
    }

    /// Checks the arguments of `call`, a `.with(…)` on `base`, a `record` or a union, which takes these `fields`. Each
    /// may be left out, so they're options.
    fn check_with(
        &mut self,
        call: ExprId,
        (base, record): (ExprId, &Ty),
        fields: &[(Name, Ty)],
        args: &[CallArg],
    ) {
        let written = args.iter().filter_map(|arg| arg.name.as_ref());
        let names: Vec<Name> = fields.iter().map(|(name, _)| name.clone()).collect();
        let left = left_of(names.iter(), written);
        let is_field = |name: &Name| fields.iter().any(|(field, _)| field == name);
        let mut given = Vec::with_capacity(args.len());
        for (at, arg) in args.iter().enumerate() {
            let Some(name) = arg.name.as_ref().filter(|name| !is_field(name)) else {
                given.push(arg.clone());
                continue;
            };
            let node = name_in(call, at);
            let in_cases = self.in_cases_left(base, record, name);
            let is_known = !in_cases.is_open && !self.has_lost_part(record);
            if is_known && in_cases.is_in_some() {
                self.report_in_cases(node, base, record, name, in_cases);
            } else if is_known {
                self.emit_no_field(node, record, name, &names, &left);
            }
            self.read_args(std::slice::from_ref(arg));
        }
        let options = fields.iter().cloned();
        let options = options.map(|(name, ty)| AskedParam::new(name, ty, true));
        let options: Vec<_> = options.collect();
        self.check_args_simple(call, "with", &options, &given);
    }
}
