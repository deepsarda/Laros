//! What a type has from one that it extends, where that isn't in its own file (API reference → 7.3 → Making a class
//! instance, and handles).

use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::sync::Arc;

use laros_base::{ItemKey, Name};
use laros_oxc::js::{JsField, JsType};

use crate::decl::{
    DeclDb, FieldDecl, FnSig, ItemSignature, ItemSignatureKind, ParamSig, TypeDecl, TypeDeclKind,
    TypeParamSig,
};
use crate::ty::{AdtTy, Ty, TypeParamId};

use super::translate::{Foreign, InScope, Translator};

/// A type of another file, with the signatures of its functions.
pub(super) struct Elsewhere {
    decl: TypeDecl,
    signatures: BTreeMap<ItemKey, Arc<ItemSignature>>,
}

impl Translator<'_> {
    /// Adds to `it`, which is the type `owner` with these type parameters, what it has from a `parent` that this file
    /// doesn't declare.
    pub(super) fn add_parent(
        &mut self,
        it: &mut Foreign,
        owner: (&str, &[TypeParamSig]),
        parent: &JsType,
        in_scope: &InScope<'_>,
    ) {
        if let JsType::Named { name, .. } = parent
            && name == "Error"
        {
            for field in fields_of_error() {
                if !it.names.contains(field.name.as_str()) {
                    it.names.insert(Name::new(&field.name));
                    it.fields.push(self.field(&field, &[]));
                }
            }
            return;
        }
        let ty = if let JsType::Imported { .. } = parent {
            self.ty(parent, in_scope)
        } else {
            Ty::Unknown
        };
        if let Ty::Adt(adt) = &ty
            && let Some(parent) = self.elsewhere(adt)
            && let TypeDeclKind::Foreign {
                extends,
                fields,
                functions,
                takes_any_name,
                items,
                ..
            } = &parent.decl.kind
        {
            let mut names = BTreeSet::new();
            for field in fields
                .iter()
                .filter(|field| !it.names.contains(&field.name))
            {
                names.insert(field.name.clone());
                it.fields.push(FieldDecl {
                    ty: field.ty.subst_params(&adt.args),
                    ..field.clone()
                });
            }
            for function in functions.iter().filter(|function| function.on_a_value) {
                let name = function.key.name.ident();
                let signature = parent.signatures.get(&function.key).map(|it| &it.kind);
                if let (Some(name), Some(ItemSignatureKind::Function(signature))) =
                    (name, signature)
                    && !it.names.contains(name)
                {
                    names.insert(name.clone());
                    let signature = handed_down(signature, &adt.args, owner.1);
                    let takes_many = function.takes_many;
                    let function =
                        self.add_function(owner, Some(name.as_str()), signature, takes_many);
                    it.functions.push(function);
                }
            }
            it.names.append(&mut names);
            it.extends.push(adt.def.clone());
            it.extends.extend(extends.iter().cloned());
            it.takes_any_name |= takes_any_name;
            it.has_lost_parent |= parent.decl.has_lost_part && !takes_any_name;
            let items = items.as_ref().filter(|_| it.items.is_none());
            it.items = it
                .items
                .take()
                .or(items.map(|ty| ty.subst_params(&adt.args)));
        } else {
            it.has_lost_parent = true;
        }
    }

    /// The type that `adt` is, which another file declares. One of a binding file is read out of what that writes, so
    /// that the types of two files can extend each other's. `None` for one that leads back to itself.
    fn elsewhere(&mut self, adt: &AdtTy) -> Option<Arc<Elsewhere>> {
        let db = self.imports?;
        let key = adt.def.key()?;
        if !self.elsewhere.contains_key(key) {
            self.elsewhere.insert(key.clone(), None);
            let found = self.read_elsewhere(db, key);
            self.elsewhere.insert(key.clone(), found.map(Arc::new));
        }
        self.elsewhere[key].clone()
    }

    fn read_elsewhere(&mut self, db: &dyn DeclDb, key: &ItemKey) -> Option<Elsewhere> {
        if let Some(read) = db.binding_exports(&key.file) {
            let (name, object) = read.types.get_key_value(key.name.ident()?.as_str())?;
            return Some(self.in_file(&key.file, &read, |there| Elsewhere {
                decl: there.object(name, object),
                signatures: mem::take(&mut there.signatures),
            }));
        }
        let decl = TypeDecl::clone(&*db.type_decl(key)?);
        let TypeDeclKind::Foreign { functions, .. } = &decl.kind else {
            return None;
        };
        let keys = functions.iter().map(|function| &function.key);
        let signatures = keys.map(|key| (key.clone(), db.signature(key))).collect();
        Some(Elsewhere { decl, signatures })
    }
}

/// The `signature` of a method as a type with these `type_params` has it from a parent, whose own ones are `args` there.
fn handed_down(signature: &FnSig, args: &[Ty], type_params: &[TypeParamSig]) -> FnSig {
    let mut type_params = type_params.to_vec();
    let mut given = args.to_vec();
    for param in signature.type_params.iter().skip(args.len()) {
        let id = TypeParamId(type_params.len() as u32);
        let left_open = param.left_open.as_ref().map(|ty| ty.subst_params(&given));
        let name = param.name.clone();
        given.push(Ty::Param(id));
        type_params.push(TypeParamSig {
            id,
            name,
            left_open,
        });
    }
    let params = signature.params.iter().skip(1).map(|param| ParamSig {
        ty: param.ty.subst_params(&given),
        ..param.clone()
    });
    FnSig {
        params: params.collect(),
        return_ty: signature.return_ty.subst_params(&given),
        type_params,
        ..signature.clone()
    }
}

/// What JavaScript's `Error` has.
fn fields_of_error() -> [JsField; 4] {
    let fields = [
        ("name", JsType::String, false),
        ("message", JsType::String, false),
        ("stack", JsType::String, true),
        ("cause", JsType::Unknown, true),
    ];
    fields.map(|(name, ty, optional)| JsField {
        name: name.to_owned(),
        ty,
        optional,
    })
}
