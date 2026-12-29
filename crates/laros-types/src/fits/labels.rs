//! The label of personal data, `Pii<T>`: taken off, put back on, and found inside a type (Language
//! specification → Types → Labels).

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::ty::{Ty, TypeDefId};

/// Strips outer `Pii` wrappers while reporting whether any `Pii` layer was present.
#[must_use]
pub fn peel_pii(ty: &Ty) -> (&Ty, bool) {
    let mut cur = ty;
    let mut was_pii = false;
    while let Ty::Pii(inner) = cur {
        was_pii = true;
        cur = inner;
    }
    (cur, was_pii)
}

/// Re-wraps `ty` in `Pii` if `labeled` is `true` (and `ty` is not `Unknown`/`Never`/`Void`).
#[must_use]
pub fn apply_pii(ty: Ty, labeled: bool) -> Ty {
    if labeled && !matches!(ty, Ty::Unknown | Ty::Never | Ty::Void | Ty::Pii(_)) {
        Ty::pii(ty)
    } else {
        ty
    }
}

/// Whether a value of the type `ty` has the label, or holds one that has it. A comparison gives a labeled boolean
/// then (Language specification → Expressions → Comparison and equality).
pub(crate) fn holds_label(db: &dyn DeclDb, ty: &Ty) -> bool {
    has_label(db, ty, &mut Vec::new())
}

/// The same, where the declarations in `read` are answered already.
fn has_label(db: &dyn DeclDb, ty: &Ty, read: &mut Vec<TypeDefId>) -> bool {
    laros_base::maybe_grow(|| match ty {
        Ty::Pii(_) => true,
        Ty::Nullable(inner) | Ty::Owned(inner) => has_label(db, inner, read),
        Ty::Adt(adt) => {
            if adt.args.iter().any(|arg| has_label(db, arg, read)) {
                return true;
            }
            if read.contains(&adt.def) {
                return false;
            }
            read.push(adt.def.clone());
            let Some(declared) = adt.def.key().and_then(|key| db.type_decl(key)) else {
                return false;
            };
            match &declared.kind {
                TypeDeclKind::Record { fields, .. } | TypeDeclKind::Collection { fields } => {
                    fields.iter().any(|it| has_label(db, &it.ty, read))
                }
                TypeDeclKind::Union { members, .. } => {
                    members.iter().any(|member| match &member.kind {
                        UnionMemberKind::NewCase { fields, .. } => {
                            fields.iter().any(|it| has_label(db, &it.ty, read))
                        }
                        UnionMemberKind::TypeCase { ty } => has_label(db, ty, read),
                    })
                }
                TypeDeclKind::Newtype { inner, .. } => has_label(db, inner, read),
                TypeDeclKind::Interface { .. } | TypeDeclKind::Store { .. } => false,
            }
        }
        Ty::Prim(_)
        | Ty::Void
        | Ty::Never
        | Ty::Unknown
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Package(_)
        | Ty::CatchErr(_)
        | Ty::Fn(_) => false,
    })
}
