//! The label of personal data, `Pii<T>`: taken off, put back on, and found inside a type (Language
//! specification → Types → Labels).

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::ty::{FnTy, Prim, Ty, TypeDefId};

/// `ty` without its label, and whether it had one.
#[must_use]
pub fn peel_pii(ty: &Ty) -> (&Ty, bool) {
    if let Ty::Pii(inner) = ty {
        (inner, true)
    } else {
        (ty, false)
    }
}

/// `ty` with the label, if it's `labeled`.
#[must_use]
pub fn apply_pii(ty: Ty, labeled: bool) -> Ty {
    if labeled { Ty::pii(ty) } else { ty }
}

/// What has the label on each of its parts, where a labeled `ty` has it as a whole: `List<Pii<string>>` for a
/// `List<string>`.
pub(crate) fn with_labeled_parts(ty: &Ty) -> Ty {
    let Ty::Adt(adt) = ty else {
        return ty.clone();
    };
    let args = adt.args.iter().cloned().map(Ty::pii);
    Ty::adt(adt.def.clone(), args.collect::<Vec<Ty>>())
}

/// What may be given for a parameter of the library, which its file `declares` like this and which is a `ty` in this
/// call. The library branches by the answer of a test, like that of `filter`, and by an order, like that of
/// `sortedWith`. No label follows a branch, so what it gives may have one (Types → Labels, rule 6).
pub(crate) fn with_labeled_answer(declares: &Ty, ty: &Ty) -> Ty {
    match (declares, ty) {
        (Ty::Nullable(declares), Ty::Nullable(ty)) => {
            Ty::nullable(with_labeled_answer(declares, ty))
        }
        (Ty::Fn(declares), Ty::Fn(function)) if is_test(declares) || is_order(declares) => {
            Ty::func(function.params.clone(), Ty::pii(function.ret.clone()))
        }
        _ => ty.clone(),
    }
}

fn is_test(function: &FnTy) -> bool {
    function.ret == Ty::Prim(Prim::Boolean)
}

/// Whether `function` says which of two items comes first: `number compare(T a, T b)`.
fn is_order(function: &FnTy) -> bool {
    function.ret == Ty::Prim(Prim::Number)
        && matches!(&function.params[..], [first, second] if first == second)
}

/// What may be given for a parameter of a method that's called on a labeled value, which the method `declares` like
/// this and which is a `ty` in this call. The result has the label, so whatever stands for a part of the value may have
/// it too, as in `emails.has(email)`. A function gets the label on each of its parameters, and may give it back
/// (Types → Labels, rule 1).
pub(crate) fn for_a_labeled(declares: &Ty, ty: &Ty) -> Ty {
    match (declares, ty) {
        (Ty::Nullable(declares), Ty::Nullable(ty)) => Ty::nullable(for_a_labeled(declares, ty)),
        (Ty::Fn(_), Ty::Fn(function)) => {
            let params: Vec<Ty> = function.params.iter().cloned().map(Ty::pii).collect();
            Ty::func(params, Ty::pii(function.ret.clone()))
        }
        _ => apply_pii(ty.clone(), declares.contains_param()),
    }
}

/// The type of a method of a labeled value where it isn't called, like `email.toLowerCase`. It's a `method` of a plain
/// one.
pub(crate) fn method_of_a_labeled(method: &Ty) -> Ty {
    let Ty::Fn(method) = method else {
        return method.clone();
    };
    let params = method
        .params
        .iter()
        .map(|param| for_a_labeled(param, param));
    let params: Vec<Ty> = params.collect();
    Ty::func(params, Ty::pii(method.ret.clone()))
}

/// What a `found` has to be to fit `expected`. A value without a label needs none, so one in `expected` isn't what's
/// wrong with it (Types → Labels, rule 3).
pub(crate) fn needed_of(found: &Ty, expected: &Ty) -> Ty {
    match (found.behind_null(), expected) {
        (Ty::Pii(_), _) => expected.clone(),
        (_, Ty::Pii(plain)) => plain.as_ref().clone(),
        (Ty::Fn(found), Ty::Fn(function)) => {
            let ret = needed_of(&found.ret, &function.ret);
            Ty::func(function.params.clone(), ret)
        }
        _ => expected.clone(),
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
                TypeDeclKind::Interface { .. }
                | TypeDeclKind::Store { .. }
                | TypeDeclKind::Foreign { .. } => false,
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
        | Ty::CatchErr(_)
        | Ty::Fn(_) => false,
    })
}
