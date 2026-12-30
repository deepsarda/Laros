//! Method calls and static member calls (`xs.map(...)`, `record.with(...)`, `log.info(...)`,
//! `Shape.Circle(1)`, `number.parse(...)`).

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T014, T015};
use laros_hir::{
    CallArg, Expr, ExprId, LibraryFile, LibraryOwner, Literal, ProjectMember, Resolution, TypeRefId,
};

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::fits::{KeptAs, apply_pii};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::assign::UpdatingCall;
use super::super::member::Member;
use super::super::narrow::NarrowEnv;
use super::super::near_names::{left_of, name_in};
use super::super::result::MemberRef;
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
        // Check `log.info` / `log.warn` / `log.error` / `log.debug` unnamed args after message.
        if let Some(&Resolution::Std(std_id)) = self.res.expr_resolutions.get(base)
            && std_id.name() == "log"
            && !LibraryFile::forms(LibraryOwner::Std(std_id), name, false).is_empty()
        {
            for (idx, a) in args.iter().enumerate() {
                let is_wrong = idx > 0 && a.name.is_none();
                if is_wrong {
                    self.emit_expr(a.value, T015::LogUnnamedArg {});
                }
                let ty = self.type_expr(a.value, is_wrong.then_some(&Ty::Unknown));
                self.check_logged(a.value, &ty);
                self.check_kept(a.value, &ty, KeptAs::Log);
            }
            self.members.insert(expr_id, MemberRef::ProjectMember);
            return Ty::Void;
        }

        // `db.trips.add(trip)`, and `lib.parse(text)` of a file that's imported whole.
        let member = self.res.member_resolutions.get(callee).cloned();
        if let Some(ProjectMember::DbFunction(key) | ProjectMember::Shared(key)) = member {
            self.members.insert(callee, MemberRef::ProjectMember);
            return self.call_item(expr_id, &key, type_args, args, expected);
        }

        // A case written with its union's name: `Shape.Circle(1)`, `Result.Ok(1)`.
        if let Some(union_def) = self.union_named(base) {
            let type_args = self.type_args_of_union(&union_def, type_args);
            if let Some(case) = self.case_named(&Ty::adt(union_def, type_args), name) {
                self.members.insert(callee, case.as_member());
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
            if let Some(ty) = self.call_together(expr_id, std_id, name, args, expected) {
                return ty;
            }
            if let Some(ty) = self.call_link_here(expr_id, std_id, name, args) {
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
        if let Ty::Nullable(inner) = &effective_base {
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
            self.read_args(args);
            return Ty::Unknown;
        }

        let narrowed_case = NarrowEnv::expr_place(self.body, self.res, base)
            .and_then(|p| self.narrow.get(&p))
            .and_then(|n| n.case);

        let Some(member) =
            self.resolve_instance_member(callee, base, &effective_base, narrowed_case, name)
        else {
            self.read_args(args);
            return Ty::Unknown;
        };

        let updating = if let Member::Library { forms, .. } = &member {
            let mut forms = forms.iter();
            forms.find(|form| form.updates.as_ref() == Some(name))
        } else {
            None
        };
        let updating = updating.map(|form| UpdatingCall {
            call: expr_id,
            name,
            twin: form.key.name.ident().cloned().unwrap_or_else(Name::missing),
        });
        self.check_receiver(callee, base, updating.as_ref());

        let ret = match member {
            Member::Library { forms, on, is_pii } => {
                let on = Receiver {
                    expr: base,
                    ty: on,
                    is_labeled: is_pii,
                };
                let ret = self.call_library(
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
                apply_pii(ret.unwrap_or(Ty::Unknown), is_pii)
            }
            Member::With { member, ty, fields } => {
                self.members.insert(callee, member);
                self.check_with(expr_id, &effective_base, &fields, args);
                ty
            }
            Member::Method {
                member,
                key,
                on,
                is_pii,
            } => {
                self.members.insert(callee, member);
                let signature = self.db.signature(&key);
                let ret = if let ItemSignatureKind::Function(sig) = &signature.kind {
                    let called = Called {
                        self_ty: Some(&on),
                        on_a_labeled: is_pii,
                        ..Called::new(sig, name.as_str())
                    };
                    self.call_function(expr_id, &called, type_args, args, expected)
                } else {
                    Ty::Unknown
                };
                apply_pii(ret, is_pii)
            }
            Member::StoreFunction { member, function } => {
                self.members.insert(callee, member);
                let called = Called::of_inner(&function, name.as_str());
                self.call_function(expr_id, &called, type_args, args, expected)
            }
            // Only a field that holds a function can be called.
            Member::Value { member, ty } => {
                self.members.insert(callee, member);
                let name = name.as_str();
                self.call_value(expr_id, callee, name, &ty, type_args, args, expected)
            }
        };

        self.end_of_step(expr_id, ret, null_skips_it)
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

    /// Checks the arguments of `call`, a `.with(…)` on the record `record`, which has these `fields`. Each may be left
    /// out, so they're options.
    fn check_with(&mut self, call: ExprId, record: &Ty, fields: &[(Name, Ty)], args: &[CallArg]) {
        let written = args.iter().filter_map(|arg| arg.name.as_ref());
        let left = left_of(fields.iter().map(|(name, _)| name), written);
        let is_field = |name: &Name| fields.iter().any(|(field, _)| field == name);
        let mut given = Vec::with_capacity(args.len());
        for (at, arg) in args.iter().enumerate() {
            let name = arg.name.as_ref().filter(|_| !arg.is_lost());
            let Some(name) = name.filter(|name| !is_field(name)) else {
                given.push(arg.clone());
                continue;
            };
            if !self.has_lost_part(record) {
                self.emit_no_field(name_in(call, at), record, name, &left);
            }
            self.read_args(std::slice::from_ref(arg));
        }
        let options = fields.iter().cloned();
        let options: Vec<(Name, Ty, bool)> = options.map(|(name, ty)| (name, ty, true)).collect();
        self.check_args_simple(call, "with", &options, &given);
    }
}
