//! Calls into packages: who decides about a throw, and the objects that braces build for one (API reference →
//! 7.3 npm packages and JavaScript).

use std::collections::BTreeMap;

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::{T015, T018, T019};
use laros_diagnostics::words::member_word;
use laros_diagnostics::{Arg, BodyNode, Message, nearest_name};
use laros_hir::{
    AssetKind, BodyKind, CallArg, Expr, ExprId, FileBinding, FileKind, InnerBodyId, Literal,
    MapKey, Path, Resolution, TypeRef, TypeRefId, classify_file_kind,
};

use crate::cases::Union;
use crate::decl::{DeclDb, FieldDecl, TypeDeclKind};
use crate::fits::{FitSite, as_result_ty, methods_as_fields, std_adt_named};
use crate::library::input_of_start;
use crate::packages::{is_class, is_of_a_package, place_of_import, type_named};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::assign::Code;
use super::cases_left::CasesLeft;
use super::fit::written_parts;
use super::member::written_path;

impl InferCtx<'_> {
    /// The type of the value that `binding` imports: of a file by its kind (API reference → 13.3 → Imported
    /// files, and their types). Nothing is known of a package's value whose types nobody has saved. `None` for a name that's
    /// only a type, like that of an interface.
    pub(super) fn type_of_import(&self, binding: &FileBinding) -> Option<Ty> {
        if let FileBinding::Asset { kind, .. } = binding {
            return Some(match kind {
                AssetKind::Image => std_adt_named("ImageAsset", []),
                AssetKind::MediaOrBinary => std_adt_named("FileAsset", []),
                // A component, which has no type as a value.
                AssetKind::Svg => Ty::Unknown,
            });
        }
        let found = place_of_import(binding).and_then(|(path, name)| {
            let exports = self.db.package_exports(&path)?;
            exports.get(&path, name).cloned()
        });
        let Some(export) = found else {
            return Some(Ty::Unknown);
        };
        export.value.or(export.ty.is_none().then_some(Ty::Unknown))
    }

    /// The type in front of the last name of `path`, whose first name `means` this: `Shape` in `Shape.Circle`.
    pub(super) fn type_in_front(
        &self,
        means: Option<&Resolution>,
        path: &Path,
    ) -> Option<TypeDefId> {
        let [_, between @ .., _] = &*path.segments else {
            return None;
        };
        type_named(self.db, means?, between)
    }

    /// Notes that `args` are given to a package's call: a call into a package in one of them is a part of its chain
    /// (A package call returns a `Result`, rule 2).
    pub(super) fn join_args(&mut self, args: &[CallArg]) {
        let values = args.iter().map(|arg| arg.value);
        let values = self.with_written_parts(values.collect());
        self.joined.extend(values);
    }

    /// Notes that a function gives `values` back to a package that calls it. They leave the app like the arguments of a
    /// package's call do.
    pub(super) fn give_back(&mut self, values: &[ExprId]) {
        let of_choices = values.iter().flat_map(|&it| self.body.values_of(it));
        let values: Vec<ExprId> = values.iter().copied().chain(of_choices).collect();
        self.pass_on(values.iter().copied());
        let values = self.with_written_parts(values);
        self.given_back.extend(values);
    }

    /// The `values` with all that's written right there in them, but not what's in a record of yours.
    fn with_written_parts(&self, mut values: Vec<ExprId>) -> Vec<ExprId> {
        let mut at = 0;
        while let Some(&value) = values.get(at) {
            at += 1;
            let is_yours = if let Expr::Record { ty, .. } = self.body.exprs[value] {
                let named = self.res.type_resolutions.get(ty);
                matches!(named, Some(Resolution::Item(_) | Resolution::Std(_)))
            } else {
                false
            };
            if !is_yours {
                values.extend(written_parts(self.body, value));
            }
        }
        values
    }

    /// Whether `value` is given to a package's call, or is in an object that's built for a package.
    pub(super) fn is_for_package(&self, value: ExprId) -> bool {
        self.joined.contains(&value) || self.in_objects.contains(&value)
    }

    /// Whether `value` is given to a database's package, which may read a `Pii` (Building a package's object).
    pub(super) fn goes_to_the_database(&self, value: ExprId) -> bool {
        (self.joined.contains(&value) || self.given_back.contains(&value)) && self.is_in_db()
    }

    pub(super) fn is_in_db(&self) -> bool {
        classify_file_kind(&self.item.file).kind == FileKind::Database
    }

    /// Whether the code here makes a constant at the top of its file.
    fn makes_a_constant(&self) -> bool {
        self.scope.running.code == Code::Item && self.item.kind == ItemKind::Constant
    }

    /// Whether the code here makes a constant of a worker, which waits for all of them before its first call.
    fn starts_a_worker(&self) -> bool {
        self.makes_a_constant() && classify_file_kind(&self.item.file).kind == FileKind::Worker
    }

    /// What `call` into a package gives, which returns a `value`, or with `waits` a promise of one. The code decides
    /// about what it `throws`, unless it couldn't do anything about it (rule 3).
    pub(super) fn type_given_by_package(
        &mut self,
        call: ExprId,
        value: Ty,
        waits: bool,
        throws: bool,
    ) -> Ty {
        let is_at_the_top = self.scope.running.code == Code::Item;
        let has_a_lifetime = self.scope.kind == BodyKind::Lifetime;
        let is_setup = is_at_the_top && self.item.kind == ItemKind::Setup;
        let nobody_decides = self.scope.throws_are_bugs
            || is_setup
            || (self.makes_a_constant() && !(waits && self.starts_a_worker()));
        if waits && (nobody_decides || has_a_lifetime) {
            if self.scope.mount_value == Some(call) {
                let error = std_adt_named("JsError", []);
                return std_adt_named("Async", [value, error, Ty::Void]);
            }
            if is_at_the_top {
                self.emit_expr(call, T018::PromiseWhereNothingWaits {});
            } else {
                let Expr::Call { callee, .. } = self.body.exprs[call] else {
                    return Ty::Unknown;
                };
                let error = self.promise_in_handler(callee, self.quote(call), &[], value, throws);
                self.emit_expr(call, error);
            }
            return Ty::Unknown;
        }
        if throws && !nobody_decides {
            self.may_throw.insert(call);
        }
        value
    }

    /// The error for the function `callee` of a package, which gives a promise of a `gives` where nothing can wait for
    /// it. The action that's shown runs `code`, which needs what it `takes`.
    pub(super) fn promise_in_handler(
        &self,
        callee: ExprId,
        code: Arg,
        takes: &[(Ty, String)],
        gives: Ty,
        throws: bool,
    ) -> Message {
        let input = takes.first().map_or(Ty::Void, |(ty, _)| ty.clone());
        let js_error = std_adt_named("JsError", []);
        let error = if throws { js_error } else { Ty::Never };
        let action = std_adt_named("Action", [input, gives, error, Ty::Void]);
        let action = Arg::Ty(self.print_ty(&action));
        let params = self.print_params(takes);
        let call = written_path(self.body, callee).unwrap_or_else(|| "load".into());
        T018::PromiseInHandler {
            call,
            action,
            params,
            code,
        }
        .into()
    }

    /// The type of `expr`, which holds a `value`: a `Result` of it at the end of a chain with a call into a package.
    pub(super) fn with_throw(&self, expr: ExprId, value: Ty) -> Ty {
        if !self.ends_in_a_result(expr) || value.is_unknown() {
            return value;
        }
        std_adt_named("Result", [value, std_adt_named("JsError", [])])
    }

    pub(super) fn ends_in_a_result(&self, expr: ExprId) -> bool {
        self.may_throw.contains(&expr) && !self.joined.contains(&expr)
    }

    /// What's expected of the value that `call` holds, where `expected` is expected of the call.
    pub(super) fn expected_inside<'t>(&self, call: ExprId, expected: &'t Ty) -> Option<&'t Ty> {
        if self.ends_in_a_result(call) {
            as_result_ty(expected).map(|(value, _)| value)
        } else {
            Some(expected)
        }
    }

    /// The type that `step` works on, behind a `base` of the type `ty`. A chain of calls into a package has one
    /// `Result`, so a step that the value itself `has` goes on with the value, and the `Result` is around the step
    /// (rule 1). What it hasn't is a member of the `Result`, like `mapError`. Behind a `?` nothing goes on, as in
    /// `load()?[0]`: that ends its chain (Errors → The ? operator, rule 9).
    pub(super) fn go_on_with_chain(
        &mut self,
        step: ExprId,
        base: ExprId,
        ty: Ty,
        has: impl FnOnce(&Self, &Ty) -> bool,
    ) -> Ty {
        if matches!(self.body.exprs[base], Expr::Try(_)) && !ty.contains_unknown() {
            self.emit_expr(base, T019::GoesOnBehind {});
            return Ty::Unknown;
        }
        if !self.ends_in_a_result(base) {
            return ty;
        }
        let value = as_result_ty(&ty).map(|(value, _)| value.clone());
        let Some(value) = value.filter(|value| has(self, value)) else {
            return ty;
        };
        self.may_throw.insert(step);
        self.record_expr_ty(base, value)
    }

    /// What the member `name` behind `base`, of the type `ty`, is looked up in. A name that the value of a chain
    /// doesn't have is a mistake about the value, unless it looks like one about the `Result`: `.mapEror(…)`, or
    /// Rust's `.unwrap()`.
    pub(super) fn go_on_to_member(
        &mut self,
        step: ExprId,
        base: ExprId,
        ty: Ty,
        name: &Name,
    ) -> Ty {
        let result = ty.clone();
        self.go_on_with_chain(step, base, ty, |this, value| {
            let is_of_result = || {
                let names = this.names_of_members(base, &result, &CasesLeft::All);
                member_word("Result", name.as_str()).is_some()
                    || nearest_name(name.as_str(), names.iter().map(Name::as_str)).is_some()
            };
            this.has_member(value, &CasesLeft::All, name)
                || !(this.has_member(&result, &CasesLeft::All, name) || is_of_result())
        })
    }

    /// Whether the `?` behind `operand` hands a package's error to the runtime, so that nothing around it needs a
    /// `Result`: that of a database's package (rule 4), and one in a worker's constant, without which the worker
    /// doesn't start (Errors → The ? operator).
    pub(super) fn runtime_takes_error_of(&self, operand: ExprId) -> bool {
        self.ends_in_a_result(operand) && (self.is_in_db() || self.starts_a_worker())
    }

    /// Checks what a `mount` keeps, a `declared`. Only there a promise gives an `Async`.
    pub(super) fn check_mount_value(&mut self, value: ExprId, declared: &Ty) {
        let outer = self.scope.clone();
        self.scope.throws_are_bugs = true;
        self.scope.mount_value = Some(value);
        let _ = self.check_expr(value, declared, FitSite::Normal);
        self.scope.throws_are_bugs = outer.throws_are_bugs;
        self.scope.mount_value = outer.mount_value;
    }

    /// Whether code that `code` starts, or the function `inner` in a component, gives nothing back to what runs it.
    /// Nobody could decide about a throw there: in an `effect`, a `cleanup`, a timer and a handler.
    pub(super) fn is_run_for_what_it_does(&self, inner: InnerBodyId) -> bool {
        self.handlers.contains(&inner) || self.scope.expected_ret == Some(Ty::Void)
    }

    /// What a `for` over `ty`, an object of a package, gives, and what's at a number in it. It's `Unknown` where that
    /// isn't read, and `None` for one that holds nothing that way.
    pub(super) fn items_of_package(&self, ty: &Ty) -> Option<Ty> {
        let Ty::Adt(adt) = ty else {
            return None;
        };
        let decl = self.db.type_decl(adt.def.key()?)?;
        let TypeDeclKind::Foreign { items, .. } = &decl.kind else {
            return None;
        };
        let items = items.as_ref().map(|items| items.subst_params(&adt.args));
        items.or_else(|| decl.has_lost_part.then_some(Ty::Unknown))
    }

    /// The object that the braces with these `entries` build where `expected` is: that of a package, itself or one of a
    /// union, or what a form starts with. A `JsValue` is none, since nothing could check the braces.
    pub(super) fn object_of_braces(
        &self,
        expected: &Ty,
        entries: &[(MapKey, ExprId)],
    ) -> Option<Ty> {
        let mut objects = self.objects_in(expected);
        // Of several, it's the first one that these fields say most about. Braces can't make a class.
        objects.reverse();
        objects.into_iter().max_by_key(|object| {
            let fields = self.fields_of_object(object).unwrap_or_default();
            let mut fits = 0_i32;
            for field in &fields {
                let same = entries
                    .iter()
                    .find(|(key, _)| self.is_key(key, &field.name));
                fits += match same {
                    Some(&(_, value)) if self.is_other_text(value, &field.ty) => -1,
                    Some(_) => 1,
                    None if field.has_default => 0,
                    None => -1,
                };
            }
            (!is_class(self.db, object), fits)
        })
    }

    fn objects_in(&self, expected: &Ty) -> Vec<Ty> {
        let expected = expected.behind_null();
        let Ty::Adt(adt) = expected else {
            return Vec::new();
        };
        let is_input = input_of_start(expected).is_some();
        if !is_input && !is_of_a_package(&adt.def) {
            return Vec::new();
        }
        let decl = adt.def.key().and_then(|key| self.db.type_decl(key));
        if !is_input
            && let Some(TypeDeclKind::Union { members, .. }) = decl.as_ref().map(|it| &it.kind)
        {
            let types = members.iter().filter_map(|member| member.kind.ty());
            return types.flat_map(|ty| self.objects_in(ty)).collect();
        }
        vec![expected.clone()]
    }

    /// What braces can write for an `object`, if it has a declaration with fields. A method of a package's is one of
    /// them, which holds a function.
    pub(super) fn fields_of_object(&self, object: &Ty) -> Option<Vec<FieldDecl>> {
        let Ty::Adt(adt) = object else {
            return None;
        };
        let decl = adt.def.key().and_then(|key| self.db.type_decl(key))?;
        if let TypeDeclKind::Foreign {
            fields, functions, ..
        } = &decl.kind
        {
            let methods = methods_as_fields(self.db, functions);
            Some(fields.iter().cloned().chain(methods).collect())
        } else if let TypeDeclKind::Record { fields, .. } = &decl.kind {
            Some(fields.to_vec())
        } else {
            None
        }
    }

    fn is_key(&self, key: &MapKey, name: &Name) -> bool {
        match key {
            MapKey::Name(key) => key == name,
            MapKey::Value(key) => {
                matches!(&self.body.exprs[*key], Expr::Lit(Literal::String(text)) if **text == *name.as_str())
            }
        }
    }

    /// Whether `value` is a text that a field of the type `ty` doesn't take: `"card"` for a `"bank"`.
    fn is_other_text(&self, value: ExprId, ty: &Ty) -> bool {
        if let Expr::Lit(Literal::String(text)) = &self.body.exprs[value]
            && let Some(union) = Union::of(self.db, ty.behind_null())
        {
            union.texts().next().is_some() && union.case_of_text(text).is_none()
        } else {
            false
        }
    }

    /// Builds the object of a package, or what a form starts with, from the braces `expr_id` where `expected` is, field
    /// by field: the name in front of a `:` is a field's, with or without quotes. A field that can only be one text may
    /// be left out, and the compiler writes it. Among the objects of a union, it says which one is meant.
    pub(super) fn build_object(
        &mut self,
        expr_id: ExprId,
        entries: &[(MapKey, ExprId)],
        expected: &Ty,
    ) -> Option<Ty> {
        let object = self.object_of_braces(expected, entries)?;
        let mut written = Vec::new();
        for (key, value) in entries {
            let name = match key {
                MapKey::Name(name) => name.clone(),
                MapKey::Value(key) => {
                    let _ = self.type_expr(*key, Some(&Ty::STRING));
                    if let Expr::Lit(Literal::String(text)) = &self.body.exprs[*key] {
                        Name::new(text)
                    } else {
                        // Which field it is isn't known before it runs.
                        Name::missing()
                    }
                }
            };
            written.push((name, *value));
        }

        let input = input_of_start(&object);
        if input.is_none() {
            let values = entries.iter().map(|&(_, value)| value);
            self.in_objects.extend(values);
        }
        let db = self.db;
        let mut others = self.objects_in(expected);
        others.retain(|it| *it != object && !is_class(db, it));
        let is_one_text =
            |ty: &Ty| Union::of(db, ty).is_some_and(|union| union.only_text().is_some());
        // A form's field that's left out starts empty.
        let may_be_left_out =
            |field: &FieldDecl| input.is_some() || others.is_empty() && is_one_text(&field.ty);
        self.build_fields(expr_id, input.unwrap_or(&object), &written, may_be_left_out);
        Some(object)
    }

    /// Builds the case of a package's union that's written with braces, if `written` is one: `Message.System { … }`, or
    /// `System { … }` where the union is `expected`. The compiler writes the field that tells which one it is.
    pub(super) fn build_case(
        &mut self,
        expr_id: ExprId,
        written: TypeRefId,
        fields: &[(Name, ExprId)],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let TypeRef::Named { path, .. } = &self.body.types[written] else {
            return None;
        };
        let means = self.res.type_resolutions.get(written)?;
        let union = match self.type_in_front(Some(means), path) {
            Some(union) => Ty::adt(union, []),
            None if path.segments.len() == 1 => self.expected_of_written(expected)?,
            None => return None,
        };
        let of = Union::of(self.db, &union)?;
        let (index, case) = of.case_named(path.segments.last()?.as_str())?;
        let (object, told_by) = case.member.zip(case.told_by)?;
        if let Some(message) = self.names_two_things(path, Some(means), &union) {
            self.emit_expr(expr_id, message);
        } else if path.segments.len() == 1 && *means != Resolution::Unknown {
            return None;
        }
        self.in_objects
            .extend(fields.iter().map(|&(_, value)| value));
        self.build_fields(expr_id, &object, fields, |field| field.name == told_by);
        self.types.cases.insert(expr_id, (of.def().clone(), index));
        if *means == Resolution::Unknown {
            let (ty, segment) = (written.into_raw(), 0);
            let name = self.anchor_at(BodyNode::TypeSegment { ty, segment });
            self.types.settled.push(name);
        }
        Some(union)
    }

    /// Builds the object of a package whose type `ty` is written in front of its braces, as without that name:
    /// `Mail { to: "asha@example.com" }`.
    pub(super) fn build_named(
        &mut self,
        expr_id: ExprId,
        ty: &Ty,
        fields: &[(Name, ExprId)],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let expected = expected.map(|ty| self.unifier.resolve_deep(ty).behind_null().clone());
        // `Page { … }` of a generic type is the one that's expected.
        let is_same = |it: &Ty| matches!((it, ty), (Ty::Adt(it), Ty::Adt(ty)) if it.def == ty.def);
        let ty = &expected.filter(is_same).unwrap_or_else(|| ty.clone());

        let entries = fields.iter();
        let entries = entries.map(|(name, value)| (MapKey::Name(name.clone()), *value));
        self.build_object(expr_id, &entries.collect::<Vec<_>>(), ty)
    }

    /// Checks the fields that are `written` for an `object`, of which some `may_be_left_out`.
    fn build_fields(
        &mut self,
        expr_id: ExprId,
        object: &Ty,
        written: &[(Name, ExprId)],
        may_be_left_out: impl Fn(&FieldDecl) -> bool,
    ) {
        if let Ty::Adt(adt) = object
            && is_class(self.db, object)
        {
            let class = Ty::adt(adt.def.clone(), []);
            let name = Arg::Ty(self.print_ty(&class));
            self.emit_expr(expr_id, T015::BracesForCall { name });
        } else if let Some(mut fields) = self.fields_of_object(object) {
            for field in &mut fields {
                field.has_default |= may_be_left_out(field);
            }
            let has_lost_part = self.has_lost_part(object);
            let read = BTreeMap::new();
            self.check_fields(expr_id, object, &fields, written, &read, has_lost_part);
            return;
        }
        for &(_, value) in written {
            let _ = self.type_expr(value, Some(&Ty::Unknown));
        }
    }
}
