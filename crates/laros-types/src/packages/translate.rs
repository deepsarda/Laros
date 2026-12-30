//! JavaScript's types, read as Laros's (API reference → 7.3 → How JavaScript's types cross). What has no counterpart
//! is a [`Ty::JsValue`], and never an error.

use std::collections::BTreeMap;
use std::mem;
use std::sync::Arc;

use laros_base::{Container, FilePath, ItemKey, ItemKind, ItemName, Name};
use laros_hir::LibraryFunction;
use laros_oxc::js::{JsExport, JsField, JsObject, JsSignature, JsType, JsTypeParam, SavedPackage};

use crate::decl::{
    DeclDb, FieldDecl, FnSig, ItemSignature, ItemSignatureKind, ParamSig, Runs, TypeDecl,
    TypeDeclKind, TypeParamSig, UnionMemberDecl, UnionMemberKind,
};
use crate::fits::std_adt_named;
use crate::ty::{Prim, Ty, TypeDefId, TypeParamId, print_ty};

use super::{PackageExport, PackageTypes, binding_file_at, with_args};

/// The type parameters that a type may name, in the order of their numbers.
type InScope<'a> = [&'a JsTypeParam];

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

impl Translator<'_> {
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
        }
    }

    fn object(&mut self, name: &str, object: &JsObject) -> TypeDecl {
        let of_type: Vec<&JsTypeParam> = object.type_params.iter().collect();
        let fields = object.fields.iter();
        let fields = fields.map(|field| self.field(field, &of_type)).collect();

        let mut functions = Vec::new();
        for function in &object.functions {
            let signature = &function.signature;
            functions.push(self.function(name, &of_type, Some(&function.name), signature));
        }
        // A class is called by its name, which JavaScript does with `new`.
        let calls = match &object.news[..] {
            [] => &object.calls,
            news => news,
        };
        for signature in calls {
            functions.push(self.function(name, &of_type, None, signature));
        }
        self.sign(name, ItemKind::Interface, ItemSignatureKind::Interface);
        no_mistakes(TypeDeclKind::Foreign { fields, functions })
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

    /// A signature of the method `name` of the type `owner`, or without a name one that the type is called by.
    fn function(
        &mut self,
        owner: &str,
        of_type: &InScope<'_>,
        name: Option<&str>,
        signature: &JsSignature,
    ) -> LibraryFunction {
        let on_a_value = name.is_some();
        let mut in_scope: Vec<&JsTypeParam> = if on_a_value { of_type.to_vec() } else { vec![] };
        in_scope.extend(&signature.type_params);

        let param = |name: &str, ty: Ty, has_default: bool| ParamSig {
            name: Name::new(name),
            ty,
            has_default,
            is_lost: false,
        };
        let mut params = Vec::new();
        if on_a_value {
            let args = (0..of_type.len()).map(|at| Ty::Param(TypeParamId(at as u32)));
            let args: Vec<Ty> = args.collect();
            params.push(param("self", Ty::adt(self.declared(owner), args), false));
        }
        for given in &signature.params {
            let ty = self.optional(&given.ty, given.optional, &in_scope);
            params.push(param(&given.name, ty, given.optional || given.rest));
        }
        let promised = promised_by(&signature.returns);
        let return_ty = self.ty(promised.unwrap_or(&signature.returns), &in_scope);
        let numbers = (0..).map(TypeParamId);
        let type_params = numbers.zip(in_scope.iter().enumerate());
        let type_params = type_params.map(|(id, (at, param))| TypeParamSig {
            id,
            name: Name::new(&param.name),
            left_open: Some(self.left_open(param, &in_scope[..at])),
        });
        let type_params = type_params.collect();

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

    /// What the type parameter `param` is where nothing says it: its default, or its limit where it has none. Those
    /// `in_scope` are the ones in front of it, so that no type is in itself.
    fn left_open(&mut self, param: &JsTypeParam, in_scope: &InScope<'_>) -> Ty {
        let ty = param.default.as_ref().or(param.limit.as_ref());
        ty.map_or(Ty::JsValue, |ty| self.ty(ty, in_scope))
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
                let at = in_scope.iter().rposition(|param| param.name == *name);
                at.map_or(Ty::JsValue, |at| Ty::Param(TypeParamId(at as u32)))
            }
            JsType::Union(members) => self.union(members, in_scope),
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

    fn union(&mut self, members: &[JsType], in_scope: &InScope<'_>) -> Ty {
        let is_null =
            |member: &JsType| matches!(member, JsType::Null | JsType::Undefined | JsType::Void);
        let mut tys: Vec<Ty> = Vec::new();
        for member in members.iter().filter(|member| !is_null(member)) {
            let ty = self.ty(member, in_scope);
            if !tys.contains(&ty) {
                tys.push(ty);
            }
        }
        if tys.contains(&Ty::Unknown) {
            return Ty::Unknown;
        }
        let has_no_shape = |ty: &Ty| *ty == Ty::JsValue || ty.contains_param();
        let value = match &tys[..] {
            [one] => one.clone(),
            [] => return Ty::JsValue,
            many if many.iter().any(has_no_shape) => Ty::JsValue,
            many => {
                let text: Vec<Box<str>> = many.iter().map(print_ty).collect();
                let name = Name::new(&text.join(" | "));
                let members = many.iter().zip(text).map(|(ty, tag)| UnionMemberDecl {
                    kind: UnionMemberKind::TypeCase { ty: ty.clone() },
                    tag,
                    attrs: Vec::new(),
                });
                let kind = TypeDeclKind::Union {
                    type_params: Vec::new(),
                    members: members.collect(),
                };
                let decl = Arc::new(no_mistakes(kind));
                self.unions.insert(name.clone(), decl);
                let kind = ItemSignatureKind::Union {
                    type_params: Vec::new(),
                };
                self.sign(name.as_str(), ItemKind::Union, kind);
                let key = self.key_of_type(ItemKind::Union, name.as_str());
                Ty::adt(TypeDefId::Item(key), [])
            }
        };
        if members.iter().any(is_null) {
            Ty::nullable(value)
        } else {
            value
        }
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
