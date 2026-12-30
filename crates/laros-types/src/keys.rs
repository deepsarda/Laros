//! What the key of a `Map` and the item of a `Set` need: an `==` (Language specification → Types → Collections,
//! rule 4).

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::T011;
use laros_diagnostics::{Anchor, BodyNode, BodyRef, Diagnostic, Message};
use laros_hir::{Body, BodyResolution, Resolution, TypeRef};

use crate::decl::{DeclDb, FnSig, lower_body_type_ref, overlap_in_generic};
use crate::fits::no_equality;
use crate::ty::{Ty, TypeParamId, print_known};

/// The type parameters that a check of keys may meet: their names, and which of them may be a key.
pub(crate) struct KeyParams<'a> {
    names: &'a [Name],
    /// What stands for each while a key is checked. `never` has an `==`, since it has no value.
    stand_ins: Vec<Ty>,
}

impl<'a> KeyParams<'a> {
    /// In a signature, any may be a key: whether what a call gives for it may be one is checked at the call.
    pub(crate) fn in_signature(names: &'a [Name]) -> Self {
        let stand_ins = vec![Ty::Never; names.len()];
        Self { names, stand_ins }
    }

    /// In a body, only one that's part of a key in one of the signatures `around` it too may be. A call can't see
    /// any other.
    pub(crate) fn in_body(names: &'a [Name], around: &[&FnSig]) -> Self {
        let written = || {
            around.iter().flat_map(|sig| {
                let params = sig.params.iter().map(|param| &param.ty);
                params.chain([&sig.return_ty])
            })
        };
        let stand_in = |at| {
            let param = Ty::Param(TypeParamId(at));
            let is_it = |ty: &Ty| *ty == param;
            if written().any(|ty| has_in_a_key(ty, &is_it)) {
                Ty::Never
            } else {
                param
            }
        };
        let stand_ins = (0..names.len() as u32).map(stand_in).collect();
        Self { names, stand_ins }
    }

    /// The error for the map or the set `ty` where its key or its item can't be compared.
    fn error_of(&self, db: &dyn DeclDb, ty: &Ty) -> Option<Message> {
        let key = key_of(ty)?.subst_params(&self.stand_ins);
        let print = |ty: &Ty| {
            print_known(ty, |id| match self.names.get(id.0 as usize) {
                Some(name) => name.as_str().into(),
                None => format!("T{}", id.0 + 1).into(),
            })
        };
        let what = no_equality(db, &key)?.what(print);
        Some(if is_map(ty) {
            T011::MapKey { what }.into()
        } else {
            T011::SetItem { what }.into()
        })
    }

    /// The same for the first map or set anywhere in `ty`.
    pub(crate) fn error_inside(&self, db: &dyn DeclDb, ty: &Ty) -> Option<Message> {
        let found = std::cell::OnceCell::new();
        ty.any_node(&|part| {
            self.error_of(db, part)
                .is_some_and(|error| found.set(error).is_ok())
        });
        found.into_inner()
    }

    /// Checks every map and set that's written as a type in `body`, at its key or its item, and every generic union, whose
    /// type arguments mustn't make two members overlap.
    pub(crate) fn check_written(
        &self,
        db: &dyn DeclDb,
        body_ref: &BodyRef,
        body: &Body,
        resolution: &BodyResolution,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        for (id, ty) in body.types.iter() {
            let TypeRef::Named { args, .. } = ty else {
                continue;
            };
            let named = resolution.type_resolutions.get(id);
            let holds_keys =
                matches!(named, Some(Resolution::Std(id)) if ["Map", "Set"].contains(&id.name()));
            let key = args.first().filter(|_| holds_keys).copied();
            let is_union =
                matches!(named, Some(Resolution::Item(it)) if it.kind == ItemKind::Union);
            if key.is_none() && (!is_union || args.is_empty()) {
                continue;
            }
            // What else is wrong with it has its error where it's read.
            let mut others = Vec::new();
            let ty = lower_body_type_ref(
                db,
                body_ref.clone(),
                body,
                resolution,
                self.names,
                id,
                &mut others,
            );
            let error = match key {
                Some(key) => self.error_of(db, &ty).map(|error| (error, key)),
                None => overlap_in_generic(db, &ty).map(|error| (error, id)),
            };
            if let Some((error, at)) = error {
                let node = BodyNode::Type(at.into_raw());
                let body = body_ref.clone();
                diagnostics.push(Diagnostic::new(error, Anchor::Body { body, node }));
            }
        }
    }
}

/// Whether the type `returns` of a function makes a map or a set whose key or item its type parameters decide:
/// `Map<K, List<T>>`.
pub(crate) fn has_open_key(returns: &Ty) -> bool {
    has_in_a_key(returns, &|ty| matches!(ty, Ty::Param(_)))
}

/// Whether a key or an item of a map or a set anywhere in `ty` has a part that `is_it`.
fn has_in_a_key(ty: &Ty, is_it: &impl Fn(&Ty) -> bool) -> bool {
    ty.any_node(&|part| key_of(part).is_some_and(|key| key.any_node(is_it)))
}

fn is_map(ty: &Ty) -> bool {
    matches!(ty, Ty::Adt(adt) if adt.def.is_std_named("Map"))
}

/// The type of the keys of a map, or of the items of a set.
fn key_of(ty: &Ty) -> Option<&Ty> {
    let Ty::Adt(adt) = ty else { return None };
    let has_keys = is_map(ty) || adt.def.is_std_named("Set");
    adt.args.first().filter(|_| has_keys)
}
