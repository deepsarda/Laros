//! JavaScript's types, read as Laros's (API reference → 7.3 → How JavaScript's types cross). What has no counterpart
//! is a [`Ty::JsValue`], and never an error.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::mem;
use std::sync::Arc;

use laros_base::{Container, FilePath, ItemKey, ItemKind, ItemName, Name};
use laros_hir::{LibraryFunction, LibraryMarks};
use laros_oxc::TsFile;
use laros_oxc::js::{JsExport, JsField, JsObject, JsSignature, JsType, JsTypeParam, SavedPackage};

use crate::decl::{
    DeclDb, FieldDecl, FnSig, ItemSignature, ItemSignatureKind, ParamSig, Runs, TypeDecl,
    TypeDeclKind, TypeParamSig,
};
use crate::fits::std_adt_named;
use crate::ty::{FnOf, Prim, Ty, TypeDefId, TypeParamId};

use super::dom::{self, type_declared_in};
use super::parents::Elsewhere;
use super::{PackageExport, PackageTypes, binding_file_at, with_args};

/// What the names of the type parameters stand for at a place.
pub(super) type InScope<'a> = [(&'a str, Ty)];

/// How many types one can extend. Each has the fields of all of them, so a long chain of types would have too many.
const MOST_PARENTS: usize = 100;

pub(super) struct Translator<'a> {
    pub(super) file: &'a FilePath,
    pub(super) types: &'a BTreeMap<String, JsObject>,
    /// Where a binding file's imports are looked up. A saved file has none.
    pub(super) imports: Option<&'a dyn DeclDb>,
    /// What other binding files export, as far as it was asked for.
    imported: BTreeMap<(FilePath, String), PackageExport>,
    /// The types of other files that one of this file extends, as far as they were asked for.
    pub(super) elsewhere: BTreeMap<ItemKey, Option<Arc<Elsewhere>>>,
    pub(super) signatures: BTreeMap<ItemKey, Arc<ItemSignature>>,
    /// Each union that has more than one type besides `null`, and those of what's `imported`.
    pub(super) unions: BTreeMap<ItemKey, Arc<TypeDecl>>,
}

/// Reads the package `saved`, whose types are declared in `file`, or a binding file with its `imports`.
pub(super) fn translate(
    file: &FilePath,
    saved: &SavedPackage,
    imports: Option<&dyn DeclDb>,
) -> PackageTypes {
    let mut it = Translator {
        file,
        types: &saved.types,
        imports,
        imported: BTreeMap::new(),
        elsewhere: BTreeMap::new(),
        signatures: BTreeMap::new(),
        unions: BTreeMap::new(),
    };
    // A type of the browser is read alone. The others are there for what it extends.
    let alone = type_declared_in(file);
    let types = saved.types.iter();
    let types = types.filter(|(name, _)| alone.is_none_or(|alone| alone == name.as_str()));
    let mut decls: BTreeMap<ItemKey, Arc<TypeDecl>> = types
        .map(|(name, object)| {
            let key = it.key_of_type(ItemKind::Interface, name);
            (key, Arc::new(it.object(name, object)))
        })
        .collect();
    let exports = saved.exports.iter().map(|(entry, names)| {
        let names = names.iter();
        let names = names.map(|(name, export)| (Name::new(name), it.export(export)));
        (entry.clone(), names.collect())
    });
    let exports = Arc::new(super::PackageExports(exports.collect()));
    let unions = it.unions.into_iter();
    decls.extend(unions.filter(|(key, _)| key.file == *file));
    PackageTypes {
        exports,
        decls,
        signatures: it.signatures,
    }
}

impl<'a> Translator<'a> {
    fn export(&mut self, export: &JsExport) -> PackageExport {
        if let Some(JsType::ValueOf { path, name }) = &export.value {
            return self.exported_by(path, name);
        }
        // `interface Database` and `var Database: { new(): Database }` are a class too, but only a value has the name
        // where the interface goes by another.
        let made = || {
            let Some(JsType::Named { name, .. }) = &export.value else {
                return None;
            };
            Some(&self.types.get(name)?.news.first()?.returns)
        };
        let ty = export.ty.as_ref().or_else(made);
        PackageExport {
            ty: ty.map(|ty| self.ty(ty, &[])),
            value: export.value.as_ref().map(|value| self.ty(value, &[])),
            can_change: export.can_change,
        }
    }

    pub(super) fn object(&mut self, name: &'a str, object: &'a JsObject) -> TypeDecl {
        let own = own_params(&object.type_params);
        let params = object.type_params.iter().enumerate();
        let params = params.map(|(at, param)| self.type_param(at, param, &own[..at]));
        let owner = (name, &*params.collect::<Vec<_>>());
        let mut it = Foreign::default();
        // Itself, and then what it extends. A name that it says anew is its own.
        let mut seen = BTreeSet::from([name]);
        let mut left = VecDeque::from([(object, own)]);
        while let Some((object, in_scope)) = left.pop_front() {
            it.takes_any_name |= object.is_open;
            let mut names = BTreeSet::new();
            for field in &object.fields {
                if !it.names.contains(field.name.as_str()) {
                    names.insert(Name::new(&field.name));
                    it.fields.push(self.field(field, &in_scope));
                }
            }
            for function in &object.functions {
                let name = function.name.as_str();
                if !it.names.contains(name) {
                    names.insert(Name::new(name));
                    let function = self.function(owner, &in_scope, Some(name), &function.signature);
                    it.functions.push(function);
                }
            }
            it.names.append(&mut names);
            if let (None, Some(items)) = (&it.items, &object.items) {
                it.items = Some(self.ty(items, &in_scope));
            }
            for parent in &object.parents {
                if let JsType::Named { name, args } = parent
                    && let Some((name, object)) = self.types.get_key_value(name)
                    && seen.len() < MOST_PARENTS
                {
                    if seen.insert(name) {
                        let args = args.iter().map(|arg| self.ty(arg, &in_scope));
                        let params = object.type_params.iter().map(|it| it.name.as_str());
                        left.push_back((object, params.zip(args).collect()));
                    }
                } else {
                    self.add_parent(&mut it, owner, parent, &in_scope);
                }
            }
        }
        // A class is called by its name, which JavaScript does with `new`.
        let calls = match &object.news[..] {
            [] => &object.calls,
            news => news,
        };
        for signature in calls {
            it.functions
                .push(self.function((name, &[]), &[], None, signature));
        }
        let type_params = owner.1.to_vec();
        let signature = ItemSignatureKind::Interface { type_params };
        self.sign(name, ItemKind::Interface, signature);
        seen.remove(name);
        let extends = seen.into_iter().map(|parent| self.declared(parent));
        it.extends.extend(extends);
        TypeDecl {
            has_lost_part: it.takes_any_name || it.has_lost_parent,
            ..no_mistakes(TypeDeclKind::Foreign {
                extends: it.extends,
                fields: it.fields,
                functions: it.functions,
                is_class: !object.news.is_empty(),
                takes_any_name: it.takes_any_name && !it.has_lost_parent,
                items: it.items,
            })
        }
    }

    pub(super) fn field(&mut self, field: &JsField, in_scope: &InScope<'_>) -> FieldDecl {
        FieldDecl {
            name: Name::new(&field.name),
            ty: self.optional(&field.ty, field.optional, in_scope),
            has_default: field.optional,
            attrs: Vec::new(),
        }
    }

    /// `undefined` and an optional property are `null` (Modules → How JavaScript values cross over, rule 2).
    fn optional(&mut self, ty: &JsType, is_optional: bool, in_scope: &InScope<'_>) -> Ty {
        let ty = self.ty(ty, in_scope);
        if is_optional { Ty::nullable(ty) } else { ty }
    }

    /// A signature of the method `name` of the type `owner`, which has these type parameters, or without a name one
    /// that the type is called by.
    fn function(
        &mut self,
        (owner, of_type): (&str, &[TypeParamSig]),
        in_scope: &InScope<'a>,
        name: Option<&str>,
        signature: &'a JsSignature,
    ) -> LibraryFunction {
        let mut type_params = of_type.to_vec();
        let mut in_scope = in_scope.to_vec();
        for param in &signature.type_params {
            let param_sig = self.type_param(type_params.len(), param, &in_scope);
            in_scope.push((&param.name, Ty::Param(param_sig.id)));
            type_params.push(param_sig);
        }

        let mut params = Vec::new();
        for given in &signature.params {
            let ty = self.optional(&given.ty, given.optional, &in_scope);
            params.push(param(&given.name, ty, given.optional || given.rest));
        }
        let promised = promised_by(&signature.returns);
        let return_ty = self.ty(promised.unwrap_or(&signature.returns), &in_scope);

        let takes_many = signature.params.last().is_some_and(|param| param.rest);
        let signature = FnSig {
            runs: Runs::Foreign {
                waits: promised.is_some(),
                throws: !signature.nothrow,
            },
            type_params,
            params,
            return_ty,
            constraints: Vec::new(),
            requires: Vec::new(),
            uses: Vec::new(),
            reports: Vec::new(),
        };
        self.add_function((owner, of_type), name, signature, takes_many)
    }

    /// Declares a function of `owner` with this `signature`, whose parameters are those that a call writes.
    pub(super) fn add_function(
        &mut self,
        (owner, of_type): (&str, &[TypeParamSig]),
        name: Option<&str>,
        mut signature: FnSig,
        takes_many: bool,
    ) -> LibraryFunction {
        if name.is_some() {
            let args: Vec<Ty> = of_type.iter().map(|param| Ty::Param(param.id)).collect();
            let itself = Ty::adt(self.declared(owner), args);
            signature.params.insert(0, param("self", itself, false));
        }
        let key = self.key_of(owner, name);
        let kind = ItemSignatureKind::Function(signature);
        self.signatures.insert(key.clone(), signature_of(kind));
        LibraryFunction {
            key,
            on_a_value: name.is_some(),
            takes_many,
            marks: LibraryMarks::default(),
        }
    }

    /// The next free key of a function of `owner`. One that the type is called by goes by the type's own name.
    fn key_of(&self, owner: &str, name: Option<&str>) -> ItemKey {
        let container = name.map(|_| Container::Interface(Name::new(owner)));
        let mut key = ItemKey {
            file: self.file.clone(),
            kind: ItemKind::Function,
            name: ItemName::Ident(Name::new(name.unwrap_or(owner))),
            nth: 0,
            container,
        };
        while self.signatures.contains_key(&key) {
            key.nth += 1;
        }
        key
    }

    fn sign(&mut self, name: &str, kind: ItemKind, signature: ItemSignatureKind) {
        let key = self.key_of_type(kind, name);
        self.signatures.insert(key, signature_of(signature));
    }

    pub(super) fn key_of_type(&self, kind: ItemKind, name: &str) -> ItemKey {
        ItemKey {
            file: self.file.clone(),
            kind,
            name: ItemName::Ident(Name::new(name)),
            nth: 0,
            container: None,
        }
    }

    fn declared(&self, name: &str) -> TypeDefId {
        let mut key = self.key_of_type(ItemKind::Interface, name);
        if type_declared_in(self.file).is_some()
            && let Some(file) = dom::file_of(name)
        {
            key.file = file;
        }
        TypeDefId::Item(key)
    }

    /// The type parameter `param`, the one at `at` of its function. Those `in_scope` are the ones in front of it, so that
    /// no type is in itself.
    fn type_param(
        &mut self,
        at: usize,
        param: &JsTypeParam,
        in_scope: &InScope<'_>,
    ) -> TypeParamSig {
        // Where nothing says what it is, it's its default, or its limit where it has none.
        let ty = param.default.as_ref().or(param.limit.as_ref());
        TypeParamSig {
            id: TypeParamId(at as u32),
            name: Name::new(&param.name),
            left_open: Some(ty.map_or(Ty::JsValue, |ty| self.ty(ty, in_scope))),
        }
    }

    pub(super) fn ty(&mut self, ty: &JsType, in_scope: &InScope<'_>) -> Ty {
        laros_base::maybe_grow(|| match ty {
            JsType::String => Ty::Prim(Prim::String),
            JsType::Number => Ty::Prim(Prim::Number),
            JsType::Boolean => Ty::Prim(Prim::Boolean),
            JsType::Void => Ty::Void,
            JsType::This => Ty::SelfTy,
            JsType::Null | JsType::Undefined | JsType::Unknown => Ty::JsValue,
            JsType::Param(name) => {
                let found = in_scope.iter().rfind(|(param, _)| param == name);
                found.map_or(Ty::JsValue, |(_, ty)| ty.clone())
            }
            JsType::AnyNames(value) => {
                let value = self.ty(value, in_scope);
                std_adt_named("Map", [Ty::STRING, value])
            }
            JsType::Union(members) => self.union(members, in_scope),
            JsType::Text(_) => self.union(std::slice::from_ref(ty), in_scope),
            JsType::Function(it) => self.callback(it, in_scope),
            JsType::Named { name, args } => self.named(name, args, in_scope),
            JsType::Imported { path, name, args } => {
                let args = args.iter().map(|arg| self.ty(arg, in_scope)).collect();
                self.imported(path, name, args)
            }
            JsType::ValueOf { path, name } => {
                let export = self.exported_by(path, name);
                export.value.unwrap_or(Ty::Unknown)
            }
            JsType::Unread | JsType::WorkedOut(_) => Ty::Unknown,
        })
    }

    /// The type that the module `path` exports as `name`, with the type arguments `args`.
    fn imported(&mut self, path: &str, name: &str, args: Vec<Ty>) -> Ty {
        let ty = self.exported_by(path, name).ty;
        ty.map_or(Ty::Unknown, |ty| with_args(&ty, args))
    }

    /// What the module `path` exports as `name`, a package or another binding file. Nothing is known of one that isn't
    /// found.
    fn exported_by(&mut self, path: &str, name: &str) -> PackageExport {
        let found = self.imports.and_then(|db| {
            if let Some(file) = binding_file_at(self.file, path) {
                self.exported_by_file(db, file, name)
            } else {
                db.package_exports(path)?.get(path, name).cloned()
            }
        });
        found.unwrap_or_else(unknown_export)
    }

    /// What the binding file `file` exports as `name`. It's read out of what the file writes and not out of its
    /// [`PackageTypes`], so that two files can import from each other.
    fn exported_by_file(
        &mut self,
        db: &dyn DeclDb,
        file: FilePath,
        name: &str,
    ) -> Option<PackageExport> {
        let place = (file, name.to_owned());
        if let Some(export) = self.imported.get(&place) {
            return Some(export.clone());
        }
        let read = db.binding_exports(&place.0)?;
        let export = read.exports.get(name)?;
        // One that leads back to itself is nothing.
        self.imported.insert(place.clone(), unknown_export());
        let export = self.in_file(&place.0, &read, |there| there.export(export));
        self.imported.insert(place, export.clone());
        Some(export)
    }

    /// Asks for something in the binding file `file`, of which `read` was read.
    pub(super) fn in_file<'f, T>(
        &mut self,
        file: &'f FilePath,
        read: &'f TsFile,
        ask: impl FnOnce(&mut Translator<'f>) -> T,
    ) -> T
    where
        'a: 'f,
    {
        let mut there = Translator {
            file,
            types: &read.types,
            imports: self.imports,
            imported: mem::take(&mut self.imported),
            elsewhere: mem::take(&mut self.elsewhere),
            signatures: BTreeMap::new(),
            unions: mem::take(&mut self.unions),
        };
        let answer = laros_base::maybe_grow(|| ask(&mut there));
        self.imported = there.imported;
        self.elsewhere = there.elsewhere;
        self.unions = there.unions;
        answer
    }

    fn named(&mut self, name: &str, args: &[JsType], in_scope: &InScope<'_>) -> Ty {
        let mut args: Vec<Ty> = args.iter().map(|arg| self.ty(arg, in_scope)).collect();
        if let Some(object) = self.types.get(name) {
            args.resize(object.type_params.len(), Ty::JsValue);
            return Ty::adt(self.declared(name), args);
        }
        if type_declared_in(self.file).is_some() && dom::has(name) {
            return Ty::adt(self.declared(name), args);
        }
        of_javascript(name, args).unwrap_or(Ty::JsValue)
    }

    /// The type of a function, like a callback. One that takes any number of arguments isn't read, and one that may
    /// give anything says nothing about what it gives.
    fn callback(&mut self, it: &JsSignature, in_scope: &InScope<'_>) -> Ty {
        if !it.type_params.is_empty() || it.params.iter().any(|param| param.rest) {
            return Ty::Unknown;
        }
        let mut params = Vec::new();
        for param in &it.params {
            params.push(self.optional(&param.ty, param.optional, in_scope));
        }
        let promised = promised_by(&it.returns);
        let mut returns = self.ty(promised.unwrap_or(&it.returns), in_scope);
        if *returns.behind_null() == Ty::JsValue {
            returns = Ty::Unknown;
        }
        let waits = promised.is_some();
        let throws = !it.nothrow;
        Ty::function(params.into(), returns, FnOf::Package { waits, throws })
    }
}

const fn unknown_export() -> PackageExport {
    PackageExport {
        ty: Some(Ty::Unknown),
        value: Some(Ty::Unknown),
        can_change: false,
    }
}

/// What Laros has for the type `name<args>` of JavaScript.
pub(super) fn of_javascript(name: &str, mut args: Vec<Ty>) -> Option<Ty> {
    Some(match (name, args.len()) {
        ("Array" | "ReadonlyArray", 1) => std_adt_named("List", args),
        ("Date", 0) => std_adt_named("Instant", []),
        ("Buffer" | "Uint8Array" | "ArrayBuffer", _) => std_adt_named("Bytes", []),
        ("Blob" | "File", 0) => std_adt_named("Upload", []),
        ("FileList", 0) => std_adt_named("List", [std_adt_named("Upload", [])]),
        ("AsyncIterable" | "AsyncIterableIterator" | "AsyncGenerator", 1..) => {
            args.truncate(1);
            args.push(std_adt_named("JsError", []));
            std_adt_named("Stream", args)
        }
        _ => return None,
    })
}

/// What an object is made of, as far as it and its parents are read.
#[derive(Default)]
pub(super) struct Foreign {
    pub(super) extends: Vec<TypeDefId>,
    pub(super) fields: Vec<FieldDecl>,
    pub(super) functions: Vec<LibraryFunction>,
    pub(super) items: Option<Ty>,
    pub(super) names: BTreeSet<Name>,
    /// Whether it says that it has other names too.
    pub(super) takes_any_name: bool,
    /// Whether it extends something that can't be read here, which may have any names.
    pub(super) has_lost_parent: bool,
}

fn param(name: &str, ty: Ty, has_default: bool) -> ParamSig {
    ParamSig {
        name: Name::new(name),
        ty,
        has_default,
        is_lost: false,
    }
}

/// The type parameters of a type, which stand for themselves in it.
fn own_params(params: &[JsTypeParam]) -> Vec<(&str, Ty)> {
    let names = params.iter().map(|param| param.name.as_str());
    let itself = |(name, id)| (name, Ty::Param(TypeParamId(id)));
    names.zip(0..).map(itself).collect()
}

/// What a promise gives. `None` where `ty` isn't one.
fn promised_by(ty: &JsType) -> Option<&JsType> {
    let JsType::Named { name, args } = ty else {
        return None;
    };
    let is_promise = matches!(name.as_str(), "Promise" | "PromiseLike");
    is_promise.then(|| args.first().unwrap_or(&JsType::Unknown))
}

pub(super) fn signature_of(kind: ItemSignatureKind) -> Arc<ItemSignature> {
    Arc::new(ItemSignature {
        kind,
        has_code: false,
        owner_slots: Vec::new(),
        diagnostics: Vec::new(),
    })
}

pub(super) const fn no_mistakes(kind: TypeDeclKind) -> TypeDecl {
    TypeDecl {
        kind,
        has_lost_part: false,
        diagnostics: Vec::new(),
    }
}
