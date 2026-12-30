//! Calls into packages: who decides about a throw, and the objects that braces build for one (API reference →
//! 7.3 npm packages and JavaScript).

use std::collections::BTreeMap;

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::{T018, T019};
use laros_diagnostics::nearest_name;
use laros_diagnostics::words::member_word;
use laros_hir::{
    AssetKind, BodyKind, CallArg, Expr, ExprId, FileBinding, FileKind, ImportTarget, InnerBodyId,
    Literal, MapKey, Path, Resolution, classify_file_kind,
};

use crate::cases::Union;
use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::fits::{FitSite, as_result_ty, std_adt_named};
use crate::library::input_of_start;
use crate::packages::{WHOLE, is_of_a_package, path_of_binding_file};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::assign::Code;
use super::member::written_path;

impl InferCtx<'_> {
    /// The type of the value that `binding` imports: of a file by its kind (API reference → 13.3 → Imported
    /// files, and their types). Nothing is known of a package's value whose types nobody has saved.
    pub(super) fn type_of_import(&self, binding: &FileBinding) -> Ty {
        if let FileBinding::Asset { kind, .. } = binding {
            return match kind {
                AssetKind::Image => std_adt_named("ImageAsset", []),
                AssetKind::MediaOrBinary => std_adt_named("FileAsset", []),
                // A component, which has no type as a value.
                AssetKind::Svg => Ty::Unknown,
            };
        }
        let value = place_of_import(binding).and_then(|(path, name)| {
            let exports = self.db.package_exports(&path)?;
            exports.get(&path, name)?.value.clone()
        });
        value.unwrap_or(Ty::Unknown)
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
        self.type_named(means?, between)
    }

    /// The type of the project or of the library that a name `means`, or the union of a package that it means with the
    /// names `behind` it: `shop.Shape`.
    pub(super) fn type_named(&self, means: &Resolution, behind: &[Name]) -> Option<TypeDefId> {
        let Resolution::External(binding) = means else {
            return TypeDefId::named_by(means);
        };
        let (path, first) = place_of_import(binding)?;
        let first = Some(first).filter(|first| *first != WHOLE);
        let names = first.into_iter().chain(behind.iter().map(Name::as_str));
        let name = names.collect::<Vec<_>>().join(".");
        let ty = (self.db.package_exports(&path)?).type_with(&path, &name, Vec::new());
        Some(Union::of(self.db, &ty)?.def().clone())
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

    /// Whether `value` is given to a package's call, or is in an object that's built for a package.
    pub(super) fn is_for_package(&self, value: ExprId) -> bool {
        self.joined.contains(&value) || self.in_objects.contains(&value)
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
                let call_text = written_path(self.body, callee).unwrap_or_else(|| "load".into());
                self.emit_expr(call, T018::PromiseInHandler { call: call_text });
            }
            return Ty::Unknown;
        }
        if throws && !nobody_decides {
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
                let names = this.names_of_members(base, &result, None);
                member_word("Result", name.as_str()).is_some()
                    || nearest_name(name.as_str(), names.iter().map(Name::as_str)).is_some()
            };
            this.has_member(value, None, name)
                || !(this.has_member(&result, None, name) || is_of_result())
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
        if input.is_none() {
            let values = entries.iter().map(|&(_, value)| value);
            self.in_objects.extend(values);
        }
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
            let has_lost_part = self.has_lost_part(of);
            let read = BTreeMap::new();
            self.check_fields(expr_id, of, &fields, &written, &read, has_lost_part);
        } else {
            for (_, value) in written {
                let _ = self.type_expr(value, Some(&Ty::Unknown));
            }
        }
        object.clone()
    }
}

/// Where what `binding` brings in from a package is looked up: the path of the import, and the name there.
fn place_of_import(binding: &FileBinding) -> Option<(String, &str)> {
    match binding {
        FileBinding::PackageImport {
            package,
            export_name,
        } => {
            let name = export_name.as_ref().map_or("default", Name::as_str);
            Some((package.clone(), name))
        }
        FileBinding::BindingFileExport { file, export_name } => {
            Some((path_of_binding_file(file), export_name.as_str()))
        }
        FileBinding::ImportedNamespace {
            target: ImportTarget::BindingFile(file),
        } => Some((path_of_binding_file(file), WHOLE)),
        FileBinding::ImportedNamespace {
            target: ImportTarget::Package(package),
        } => Some((package.clone(), WHOLE)),
        FileBinding::LocalItem(_)
        | FileBinding::ImportedItem(_)
        | FileBinding::ImportedNamespace { .. }
        | FileBinding::Asset { .. }
        | FileBinding::ImportError => None,
    }
}
