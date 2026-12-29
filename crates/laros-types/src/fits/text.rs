//! The types whose values can be written as a text.

use laros_base::ItemKind;

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::ty::{Prim, Ty, TypeDefId};

/// The library's types that have one text each (API reference → 5.2 The text-form rule).
const WITH_A_TEXT_FORM: [&str; 12] = [
    "Currency",
    "Duration",
    "Instant",
    "Link",
    "Percent",
    "PlainDate",
    "PlainDateTime",
    "PlainTime",
    "Size",
    "TimeZone",
    "Url",
    "ZonedDateTime",
];

/// Returns `true` if `ty` is a **text value**: a `string`, a `number`, or a newtype of one
/// (Language specification → Types → Using one type where another is expected).
#[must_use]
pub fn is_text_value(db: &dyn DeclDb, ty: &Ty) -> bool {
    let mut visited = Vec::new();
    is_text_value_inner(db, ty, &mut visited)
}

fn is_text_value_inner(db: &dyn DeclDb, ty: &Ty, visited: &mut Vec<TypeDefId>) -> bool {
    match ty {
        Ty::Prim(Prim::String | Prim::Number) => true,
        Ty::Adt(adt) => {
            if let TypeDefId::Item(key) = &adt.def
                && key.kind == ItemKind::Newtype
                && !visited.contains(&adt.def)
                && let Some(decl) = db.type_decl(key)
                && let TypeDeclKind::Newtype { inner, .. } = &decl.kind
            {
                visited.push(adt.def.clone());
                let ok = is_text_value_inner(db, inner, visited);
                visited.pop();
                return ok;
            }
            false
        }
        Ty::Prim(Prim::Boolean)
        | Ty::Void
        | Ty::Never
        | Ty::Unknown
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Package(_)
        | Ty::CatchErr(_)
        | Ty::Nullable(_)
        | Ty::Fn(_)
        | Ty::Pii(_)
        | Ty::Owned(_) => false,
    }
}

/// Whether a value of `ty` can arrive as a text, and be written as one: what a text value can be, a `boolean`,
/// a date, a union whose cases hold nothing, a newtype of one and the nullable form of one (API reference →
/// 5.2 The text-form rule).
#[must_use]
pub fn has_text_form(db: &dyn DeclDb, ty: &Ty) -> bool {
    has_text_form_inner(db, ty, &mut Vec::new())
}

fn has_text_form_inner(db: &dyn DeclDb, ty: &Ty, visited: &mut Vec<TypeDefId>) -> bool {
    match ty {
        Ty::Prim(_) => true,
        Ty::Nullable(inner) | Ty::Owned(inner) => has_text_form_inner(db, inner, visited),
        Ty::Adt(adt) => {
            let is_listed = match &adt.def {
                TypeDefId::Currency(_) => true,
                TypeDefId::Std(id) => WITH_A_TEXT_FORM.contains(&id.name()),
                TypeDefId::Item(_) => false,
            };
            if is_listed || visited.contains(&adt.def) {
                return is_listed;
            }
            let Some(decl) = adt.def.key().and_then(|key| db.type_decl(key)) else {
                return false;
            };
            match &decl.kind {
                TypeDeclKind::Union { members, .. } => members.iter().all(|member| {
                    let kind = &member.kind;
                    matches!(kind, UnionMemberKind::NewCase { fields, .. } if fields.is_empty())
                }),
                TypeDeclKind::Newtype { inner, .. } => {
                    visited.push(adt.def.clone());
                    has_text_form_inner(db, inner, visited)
                }
                TypeDeclKind::Record { .. }
                | TypeDeclKind::Interface { .. }
                | TypeDeclKind::Collection { .. }
                | TypeDeclKind::Store { .. } => false,
            }
        }
        Ty::Void
        | Ty::Never
        | Ty::Unknown
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Package(_)
        | Ty::CatchErr(_)
        | Ty::Fn(_)
        | Ty::Pii(_) => false,
    }
}
