//! Calls into packages: who decides about a throw, and the objects that braces build for one (API reference →
//! 7.3 npm packages and JavaScript).

use std::collections::BTreeMap;

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::{T015, T018};
use laros_diagnostics::words::member_word;
use laros_diagnostics::{Arg, nearest_name};
use laros_hir::{
    AssetKind, BodyKind, CallArg, Expr, ExprId, FileBinding, FileKind, InnerBodyId, Literal,
    MapKey, classify_file_kind,
};

use crate::decl::{DeclDb, FieldDecl, TypeDeclKind, UnionMemberKind};
use crate::fits::{FitSite, as_result_ty, std_adt_named};
use crate::library::input_of_start;
use crate::packages::is_of_a_package;
use crate::ty::Ty;

use super::InferCtx;
use super::assign::Code;
use super::member::written_path;
use super::near_names::{left_of, name_in};

impl InferCtx<'_> {
    /// The type of the value that `binding` imports: of a file by its kind (API reference → 13.3 → Imported
    /// files, and their types). Nothing is known of a package's value whose types nobody has saved.
    pub(super) fn type_of_import(&self, binding: &FileBinding) -> Ty {
        let (package, export_name) = match binding {
            FileBinding::PackageImport {
                package,
                export_name,
            } => (package, export_name),
            FileBinding::Asset { kind, .. } => {
                return match kind {
                    AssetKind::Image => std_adt_named("ImageAsset", []),
                    AssetKind::MediaOrBinary => std_adt_named("FileAsset", []),
                    // A component, which has no type as a value.
                    AssetKind::Svg => Ty::Unknown,
                };
            }
            FileBinding::LocalItem(_)
            | FileBinding::ImportedItem(_)
            | FileBinding::ImportedNamespace { .. }
            | FileBinding::BindingFileExport { .. }
            | FileBinding::ImportError => return Ty::Unknown,
        };
        let exports = self.db.package_exports(package);
        let name = export_name.as_ref().map_or("default", Name::as_str);
        let export = exports.as_ref().and_then(|them| them.get(package, name));
        let value = export.and_then(|export| export.value.clone());
        value.unwrap_or(Ty::Unknown)
    }

    /// Notes that `args` are given to a package's call: a call into a package in one of them is a part of its chain
    /// (A package call returns a `Result`, rule 2).
    pub(super) fn join_args(&mut self, args: &[CallArg]) {
        for arg in args {
            self.join(arg.value);
        }
    }

    fn join(&mut self, value: ExprId) {
        laros_base::maybe_grow(|| {
            let body = self.body;
            if let Expr::List(items) = &body.exprs[value] {
                items.iter().for_each(|&item| self.join(item));
            } else if let Expr::Map(entries) = &body.exprs[value] {
                entries.iter().for_each(|&(_, value)| self.join(value));
            }
            self.joined.insert(value);
        });
    }

    /// Whether `value` is given to a database's package, which may read a `Pii` (Building a package's object).
    pub(super) fn goes_to_the_database(&self, value: ExprId) -> bool {
        self.joined.contains(&value) && self.is_in_db()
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
    /// about a throw, unless it couldn't do anything about it (rule 3).
    pub(super) fn type_given_by_package(&mut self, call: ExprId, value: Ty, waits: bool) -> Ty {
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
                let call_text = written_path(self.body, callee).unwrap_or_else(|| "load".into());
                self.emit_expr(call, T018::PromiseInHandler { call: call_text });
            }
            return Ty::Unknown;
        }
        if !nobody_decides {
            self.may_throw.insert(call);
        }
        value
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
    /// (rule 1). What it hasn't is a member of the `Result`, like `mapError`.
    pub(super) fn go_on_with_chain(
        &mut self,
        step: ExprId,
        base: ExprId,
        ty: Ty,
        has: impl FnOnce(&Self, &Ty) -> bool,
    ) -> Ty {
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
                let names = this.names_of_members(base, &result, None);
                member_word("Result", name.as_str()).is_some()
                    || nearest_name(name.as_str(), names.iter().map(Name::as_str)).is_some()
            };
            this.has_member(value, None, name)
                || !(this.has_member(&result, None, name) || is_of_result())
        })
    }

    /// What a step behind `?.` works on, where `base` in front of it is a `ty`. The `?` passes on the error of a
    /// `Result`, as in `load()?.name`, and `link` is the member behind it.
    ///
    /// In a chain of a package's calls it's about the `null` of a `T?`, which a member can't be read of otherwise, and
    /// the chain goes on with the `step`: `page.find("a")?.text`.
    pub(super) fn behind_question_dot(
        &mut self,
        link: ExprId,
        step: ExprId,
        base: ExprId,
        ty: Ty,
    ) -> Ty {
        let (value, null_skips_it) = self.start_of_step(base, ty.clone(), false);
        if self.ends_in_a_result(base)
            && let Some((inside @ Ty::Nullable(_), _)) = as_result_ty(&value)
        {
            self.may_throw.insert(step);
            return self.record_expr_ty(base, inside.clone());
        }
        let Some(ok) = self.pass_on_error(link, base, &value) else {
            return ty;
        };
        if null_skips_it { Ty::nullable(ok) } else { ok }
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

    /// The object that braces build where `expected` is: that of a package, itself or the one member of a union that is
    /// one, or what a form starts with. A `JsValue` is none, since nothing could check the braces.
    pub(super) fn object_of_braces(&self, expected: &Ty) -> Option<Ty> {
        let expected = expected.behind_null();
        let Ty::Adt(adt) = expected else {
            return None;
        };
        if input_of_start(expected).is_some() {
            return Some(expected.clone());
        }
        if !is_of_a_package(&adt.def) {
            return None;
        }
        let decl = self.db.type_decl(adt.def.key()?)?;
        let TypeDeclKind::Union { members, .. } = &decl.kind else {
            return Some(expected.clone());
        };
        let mut objects = members.iter().filter_map(|member| match &member.kind {
            UnionMemberKind::TypeCase { ty } => self.object_of_braces(ty),
            UnionMemberKind::NewCase { .. } => None,
        });
        objects.next().filter(|_| objects.next().is_none())
    }

    /// Builds the `object` of a package, or what a form starts with, from the braces `expr_id`, field by field: the
    /// name in front of a `:` is a field's, with or without quotes.
    pub(super) fn build_object(
        &mut self,
        expr_id: ExprId,
        entries: &[(MapKey, ExprId)],
        object: &Ty,
    ) -> Ty {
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

        let input = input_of_start(object);
        let of = input.unwrap_or(object);
        let def = if let Ty::Adt(adt) = of {
            adt.def.key()
        } else {
            None
        };
        let decl = def.and_then(|key| self.db.type_decl(key));
        if let Some(TypeDeclKind::Foreign { fields, .. } | TypeDeclKind::Record { fields, .. }) =
            decl.as_ref().map(|decl| &decl.kind)
        {
            let mut fields = fields.to_vec();
            for field in &mut fields {
                // A form's field that's left out starts empty.
                field.has_default |= input.is_some();
            }
            let has_lost_part = input.is_some_and(|input| self.has_lost_part(input));
            let read = BTreeMap::new();
            self.check_fields(expr_id, of, &fields, &written, &read, has_lost_part);
        } else {
            for (_, value) in written {
                let _ = self.type_expr(value, Some(&Ty::Unknown));
            }
        }
        object.clone()
    }

    /// Checks the fields that braces give an `object` which declares `declared`: that each is one of them and fits,
    /// and that none is missing. What `read` has is typed already, and a name of an object that `has_lost_part` may
    /// be the lost one.
    pub(super) fn check_fields(
        &mut self,
        expr_id: ExprId,
        object: &Ty,
        declared: &[FieldDecl],
        written: &[(Name, ExprId)],
        read: &BTreeMap<ExprId, Ty>,
        has_lost_part: bool,
    ) {
        let args: &[Ty] = if let Ty::Adt(adt) = object {
            &adt.args
        } else {
            &[]
        };
        let field_of = |name: &Name| declared.iter().find(|field| field.name == *name);
        let names = || written.iter().map(|(name, _)| name);
        let left = left_of(declared.iter().map(|field| &field.name), names());
        // The fields that the written names mean, also where one is misspelled.
        let mut meant = Vec::new();
        for (at, (name, value)) in written.iter().enumerate() {
            let mut name = name.clone();
            if field_of(&name).is_none() && !name.is_missing() && !has_lost_part {
                let near = self.emit_no_field(name_in(expr_id, at), object, &name, &left);
                name = near.unwrap_or(name);
            }
            if let Some(field) = field_of(&name) {
                self.check_value(*value, &field.ty.subst_params(args), read);
            } else {
                let _ = self.type_expr(*value, None);
            }
            meant.push(name);
        }
        if names().any(Name::is_missing) {
            return;
        }
        for field in declared {
            let is_written = meant.contains(&field.name);
            if !is_written && !field.has_default && !field.name.is_missing() {
                self.emit_expr(
                    expr_id,
                    T015::MissingField {
                        record: Arg::Ty(self.print_ty(object)),
                        field: field.name.clone(),
                    },
                );
            }
        }
    }
}
