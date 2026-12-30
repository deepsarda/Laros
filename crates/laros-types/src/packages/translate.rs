//! JavaScript's types, read as Laros's (API reference → 7.3 → How JavaScript's types cross). What has no counterpart
//! is a [`Ty::JsValue`], and never an error.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::mem;
use std::sync::Arc;

use laros_base::{Container, FilePath, ItemKey, ItemKind, ItemName, Name};
use laros_hir::LibraryFunction;
use laros_oxc::js::{JsExport, JsField, JsObject, JsSignature, JsType, JsTypeParam, SavedPackage};

use crate::decl::{
    CaseFieldDecl, DeclDb, FieldDecl, FnSig, ItemSignature, ItemSignatureKind, ParamSig, Runs,
    TypeDecl, TypeDeclKind, TypeParamSig, UnionMemberDecl, UnionMemberKind,
};
use crate::fits::std_adt_named;
use crate::ty::{FnOf, Prim, Ty, TypeDefId, TypeParamId, print_ty};

use super::{PackageExport, PackageTypes, binding_file_at, with_args};

/// What the names of the type parameters stand for at a place.
type InScope<'a> = [(&'a str, Ty)];

/// How many types one can extend. Each has the fields of all of them, so a long chain of types would have too many.
const MOST_PARENTS: usize = 100;

struct Translator<'a> {
    file: &'a FilePath,
    types: &'a BTreeMap<String, JsObject>,
    /// Where a binding file's imports are looked up. A saved file has none.
    imports: Option<&'a dyn DeclDb>,
    /// What the names are that other binding files export, as far as they were asked for.
    imported: BTreeMap<(FilePath, String), Ty>,
    signatures: BTreeMap<ItemKey, Arc<ItemSignature>>,
    /// Each union that has more than one type besides `null`. It has no name, so it goes by its text.
    unions: BTreeMap<Name, Arc<TypeDecl>>,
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
        signatures: BTreeMap::new(),
        unions: BTreeMap::new(),
    };
    let types = saved.types.iter();
    let mut decls: BTreeMap<Name, Arc<TypeDecl>> = types
        .map(|(name, object)| (Name::new(name), Arc::new(it.object(name, object))))
        .collect();
    let exports = saved.exports.iter().map(|(entry, names)| {
        let names = names.iter();
        let names = names.map(|(name, export)| (Name::new(name), it.export(export)));
        (entry.clone(), names.collect())
    });
    let exports = Arc::new(super::PackageExports(exports.collect()));
    decls.append(&mut it.unions);
    PackageTypes {
        exports,
        decls,
        signatures: it.signatures,
    }
}

impl<'a> Translator<'a> {
    fn export(&mut self, export: &JsExport) -> PackageExport {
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

    fn object(&mut self, name: &'a str, object: &'a JsObject) -> TypeDecl {
        let owner = (name, &object.type_params[..]);
        let mut it = Foreign::default();
        // Itself, and then what it extends. A name that it says anew is its own.
        let mut seen = BTreeSet::from([name]);
        let mut left = VecDeque::from([(object, own_params(&object.type_params))]);
        while let Some((object, in_scope)) = left.pop_front() {
            it.takes_any_name |= object.is_open;
            let mut names = BTreeSet::new();
            for field in &object.fields {
                if !it.names.contains(field.name.as_str()) {
                    names.insert(field.name.as_str());
                    it.fields.push(self.field(field, &in_scope));
                }
            }
            for function in &object.functions {
                let name = function.name.as_str();
                if !it.names.contains(name) {
                    names.insert(name);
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
                    it.has_lost_parent = true;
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
                .push(self.function(owner, &[], None, signature));
        }
        self.sign(name, ItemKind::Interface, ItemSignatureKind::Interface);
        TypeDecl {
            has_lost_part: it.takes_any_name || it.has_lost_parent,
            ..no_mistakes(TypeDeclKind::Foreign {
                fields: it.fields,
                functions: it.functions,
                is_class: !object.news.is_empty(),
                takes_any_name: it.takes_any_name && !it.has_lost_parent,
                items: it.items,
            })
        }
    }

    fn field(&mut self, field: &JsField, in_scope: &InScope<'_>) -> FieldDecl {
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
        (owner, of_type): (&str, &'a [JsTypeParam]),
        in_scope: &InScope<'a>,
        name: Option<&str>,
        signature: &'a JsSignature,
    ) -> LibraryFunction {
        let on_a_value = name.is_some();
        let of_type = if on_a_value { of_type } else { &[] };
        let own = own_params(of_type);
        let mut type_params = Vec::new();
        for (at, param) in of_type.iter().enumerate() {
            type_params.push(self.type_param(at, param, &own[..at]));
        }
        let mut in_scope = in_scope.to_vec();
        for param in &signature.type_params {
            let param_sig = self.type_param(type_params.len(), param, &in_scope);
            in_scope.push((&param.name, Ty::Param(param_sig.id)));
            type_params.push(param_sig);
        }

        let param = |name: &str, ty: Ty, has_default: bool| ParamSig {
            name: Name::new(name),
            ty,
            has_default,
            is_lost: false,
        };
        let mut params = Vec::new();
        if on_a_value {
            let args: Vec<Ty> = own.into_iter().map(|(_, ty)| ty).collect();
            params.push(param("self", Ty::adt(self.declared(owner), args), false));
        }
        for given in &signature.params {
            let ty = self.optional(&given.ty, given.optional, &in_scope);
            params.push(param(&given.name, ty, given.optional || given.rest));
        }
        let promised = promised_by(&signature.returns);
        let return_ty = self.ty(promised.unwrap_or(&signature.returns), &in_scope);

        let key = self.key_of(owner, name);
        let kind = ItemSignatureKind::Function(FnSig {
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
        });
        self.signatures.insert(key.clone(), signature_of(kind));
        LibraryFunction {
            key,
            on_a_value,
            updates: None,
            takes_many: signature.params.last().is_some_and(|param| param.rest),
            plain_params: Vec::new(),
            written_params: Vec::new(),
            required_options: Vec::new(),
            data: None,
            leaves: false,
            is_passed_on: false,
            is_for_tests: false,
            mocks: false,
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

    fn key_of_type(&self, kind: ItemKind, name: &str) -> ItemKey {
        ItemKey {
            file: self.file.clone(),
            kind,
            name: ItemName::Ident(Name::new(name)),
            nth: 0,
            container: None,
        }
    }

    fn declared(&self, name: &str) -> TypeDefId {
        TypeDefId::Item(self.key_of_type(ItemKind::Interface, name))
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

    fn ty(&mut self, ty: &JsType, in_scope: &InScope<'_>) -> Ty {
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
            JsType::Unread | JsType::WorkedOut(_) => Ty::Unknown,
        })
    }

    /// The type that the module `path` exports as `name`, with the type arguments `args`.
    fn imported(&mut self, path: &str, name: &str, args: Vec<Ty>) -> Ty {
        let Some(db) = self.imports else {
            return Ty::Unknown;
        };
        if let Some(file) = binding_file_at(self.file, path) {
            let ty = self.exported_by(db, file, name);
            ty.map_or(Ty::Unknown, |ty| with_args(&ty, args))
        } else {
            let exports = db.package_exports(path);
            exports.map_or(Ty::Unknown, |them| them.type_with(path, name, args))
        }
    }

    /// The type that the binding file `file` exports as `name`. It's read out of what the file writes and not out of
    /// its [`PackageTypes`], so that two files can import from each other.
    fn exported_by(&mut self, db: &dyn DeclDb, file: FilePath, name: &str) -> Option<Ty> {
        let place = (file, name.to_owned());
        if let Some(ty) = self.imported.get(&place) {
            return Some(ty.clone());
        }
        let read = db.binding_exports(&place.0)?;
        let export = read.exports.get(name)?;
        // One that leads back to itself is nothing.
        self.imported.insert(place.clone(), Ty::Unknown);
        let mut there = Translator {
            file: &place.0,
            types: &read.types,
            imports: Some(db),
            imported: mem::take(&mut self.imported),
            signatures: BTreeMap::new(),
            unions: BTreeMap::new(),
        };
        let ty = there.export(export).ty;
        self.imported = there.imported;
        let ty = ty?;
        self.imported.insert(place, ty.clone());
        Some(ty)
    }

    fn named(&mut self, name: &str, args: &[JsType], in_scope: &InScope<'_>) -> Ty {
        let mut args: Vec<Ty> = args.iter().map(|arg| self.ty(arg, in_scope)).collect();
        if let Some(object) = self.types.get(name) {
            args.resize(object.type_params.len(), Ty::JsValue);
            return Ty::adt(self.declared(name), args);
        }
        match (name, args.len()) {
            ("Array" | "ReadonlyArray", 1) => std_adt_named("List", args),
            ("Date", 0) => std_adt_named("Instant", []),
            ("Buffer" | "Uint8Array" | "ArrayBuffer", _) => std_adt_named("Bytes", []),
            ("Blob" | "File", 0) => std_adt_named("Upload", []),
            ("AsyncIterable" | "AsyncIterableIterator" | "AsyncGenerator", 1..) => {
                args.truncate(1);
                args.push(std_adt_named("JsError", []));
                std_adt_named("Stream", args)
            }
            _ => Ty::JsValue,
        }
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
        if returns == Ty::JsValue {
            returns = Ty::Unknown;
        }
        let waits = promised.is_some();
        Ty::function(params.into(), returns, FnOf::Package { waits })
    }

    fn union(&mut self, members: &[JsType], in_scope: &InScope<'_>) -> Ty {
        let is_null =
            |member: &JsType| matches!(member, JsType::Null | JsType::Undefined | JsType::Void);
        let mut tys: Vec<Ty> = Vec::new();
        let mut texts: Vec<&str> = Vec::new();
        for member in members.iter().filter(|member| !is_null(member)) {
            if let JsType::Text(text) = member {
                texts.push(text);
                continue;
            }
            let ty = self.ty(member, in_scope);
            if !tys.contains(&ty) {
                tys.push(ty);
            }
        }
        if tys.contains(&Ty::Unknown) {
            return Ty::Unknown;
        }
        // Any text may stand there.
        if tys.contains(&Ty::STRING) {
            texts.clear();
        }
        let has_no_shape = |ty: &Ty| *ty == Ty::JsValue || ty.contains_param();
        let value = match (&tys[..], &texts[..]) {
            ([one], []) => one.clone(),
            ([], []) => return Ty::JsValue,
            (many, _) if many.iter().any(has_no_shape) => Ty::JsValue,
            (many, texts) => self.cases(many, texts),
        };
        if members.iter().any(is_null) {
            Ty::nullable(value)
        } else {
            value
        }
    }

    /// The union of the `texts` and the types `tys`.
    fn cases(&mut self, tys: &[Ty], texts: &[&str]) -> Ty {
        let mut members = cases_of_texts(texts);
        let has_texts = !members.is_empty();
        members.extend(tys.iter().map(|ty| UnionMemberDecl {
            kind: UnionMemberKind::TypeCase { ty: ty.clone() },
            tag: print_ty(ty),
            attrs: Vec::new(),
        }));
        let printed = members.iter().map(|member| match member.kind {
            UnionMemberKind::NewCase { .. } => format!("{:?}", member.tag),
            UnionMemberKind::TypeCase { .. } => member.tag.to_string(),
        });
        let printed: Vec<String> = printed.collect();
        let name = Name::new(&printed.join(" | "));
        members.extend(has_texts.then(unlisted));
        let decl = no_mistakes(TypeDeclKind::Union {
            type_params: Vec::new(),
            members,
        });
        self.unions.insert(name.clone(), Arc::new(decl));
        let kind = ItemSignatureKind::Union {
            type_params: Vec::new(),
        };
        self.sign(name.as_str(), ItemKind::Union, kind);
        let key = self.key_of_type(ItemKind::Union, name.as_str());
        Ty::adt(TypeDefId::Item(key), [])
    }
}

/// What an object is made of, as far as it and its parents are read.
#[derive(Default)]
struct Foreign<'a> {
    fields: Vec<FieldDecl>,
    functions: Vec<LibraryFunction>,
    items: Option<Ty>,
    names: BTreeSet<&'a str>,
    /// Whether it says that it has other names too.
    takes_any_name: bool,
    /// Whether it extends something that can't be read here, which may have any names.
    has_lost_parent: bool,
}

/// The type parameters of a type, which stand for themselves in it.
fn own_params(params: &[JsTypeParam]) -> Vec<(&str, Ty)> {
    let names = params.iter().map(|param| param.name.as_str());
    let itself = |(name, id)| (name, Ty::Param(TypeParamId(id)));
    names.zip(0..).map(itself).collect()
}

/// The cases that the `texts` of a union are (API reference → 7.3 → Naming a package's union members). One that has no
/// name, or no name of its own, goes by itself: `"2d"`.
fn cases_of_texts(texts: &[&str]) -> Vec<UnionMemberDecl> {
    let mut seen = BTreeSet::new();
    let texts = texts.iter().filter(|text| seen.insert(**text));
    let texts: Vec<(&str, String)> = texts.map(|text| (*text, case_name(text))).collect();
    let mut with_name = BTreeMap::from([(UNLISTED, 1)]);
    for (_, name) in &texts {
        *with_name.entry(name.as_str()).or_default() += 1;
    }
    let cases = texts.iter().map(|(text, name)| {
        let is_name = name.starts_with(char::is_alphabetic) && with_name[name.as_str()] == 1;
        let name = if is_name {
            Name::new(name)
        } else {
            Name::new(&format!("{text:?}"))
        };
        let fields = Vec::new();
        UnionMemberDecl {
            kind: UnionMemberKind::NewCase { name, fields },
            tag: (*text).into(),
            attrs: Vec::new(),
        }
    });
    cases.collect()
}

/// `CheckoutSessionCompleted` for `checkout.session.completed`.
fn case_name(text: &str) -> String {
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words = words.flat_map(|word| {
        let mut rest = word.chars();
        let first = rest.next().into_iter().flat_map(char::to_uppercase);
        first.chain(rest)
    });
    words.collect()
}

const UNLISTED: &str = "Unlisted";

/// The case of a union of texts for a value that the package's types don't list.
fn unlisted() -> UnionMemberDecl {
    let field = |name: &str, ty: Ty| CaseFieldDecl {
        name: Name::new(name),
        ty,
        attrs: Vec::new(),
    };
    let fields = vec![field("tag", Ty::STRING), field("value", Ty::JsValue)];
    let name = Name::new(UNLISTED);
    UnionMemberDecl {
        kind: UnionMemberKind::NewCase { name, fields },
        tag: UNLISTED.into(),
        attrs: Vec::new(),
    }
}

/// What a promise gives. `None` where `ty` isn't one.
fn promised_by(ty: &JsType) -> Option<&JsType> {
    let JsType::Named { name, args } = ty else {
        return None;
    };
    let is_promise = matches!(name.as_str(), "Promise" | "PromiseLike");
    is_promise.then(|| args.first().unwrap_or(&JsType::Unknown))
}

fn signature_of(kind: ItemSignatureKind) -> Arc<ItemSignature> {
    Arc::new(ItemSignature {
        kind,
        has_code: false,
        diagnostics: Vec::new(),
    })
}

const fn no_mistakes(kind: TypeDeclKind) -> TypeDecl {
    TypeDecl {
        kind,
        has_lost_part: false,
        diagnostics: Vec::new(),
    }
}
