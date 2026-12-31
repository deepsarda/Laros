//! The label of personal data, `Pii<T>`: taken off, put back on, and found inside a type, as a `Password` is
//! (Language specification → Types → Labels).

use laros_base::{ItemKind, Name};
use laros_hir::StdId;

use crate::decl::{ConstraintSig, DeclDb, FnSig, ParamSig, TypeDeclKind, UnionMemberKind};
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

/// `ty` without its label, which stands inside of its `?` (Types → Labels, rule 8), and whether it had one:
/// a `Shape?` for a `Pii<Shape>?`. [`apply_pii`] puts it back.
pub(crate) fn without_label(ty: &Ty) -> (Ty, bool) {
    let (value, is_labeled) = peel_pii(ty.behind_null());
    let value = value.clone();
    let may_be_null = matches!(ty, Ty::Nullable(_));
    let plain = if may_be_null {
        Ty::nullable(value)
    } else {
        value
    };
    (plain, is_labeled)
}

/// `ty` without its `?`, its label and the newtypes around it.
pub(crate) fn without_wrappers(db: &dyn DeclDb, ty: &Ty) -> Ty {
    let mut plain = ty.clone();
    let mut opened = Vec::new();
    loop {
        if let Ty::Nullable(inner) | Ty::Pii(inner) | Ty::Owned(inner) = plain {
            plain = inner.as_ref().clone();
            continue;
        }
        // A newtype that's made of itself has its error where it's declared.
        if let Ty::Adt(adt) = &plain
            && !opened.contains(&adt.def)
            && let Some(key) = adt.def.key().filter(|key| key.kind == ItemKind::Newtype)
            && let Some(decl) = db.type_decl(key)
            && let TypeDeclKind::Newtype { inner, .. } = &decl.kind
        {
            opened.push(adt.def.clone());
            plain = inner.clone();
            continue;
        }
        return plain;
    }
}

/// `ty` with the label, if it's `labeled`.
#[must_use]
pub fn apply_pii(ty: Ty, labeled: bool) -> Ty {
    if labeled { Ty::pii(ty) } else { ty }
}

/// What a property or a function that's declared to give a `declares` gives here: a `ty`, with the label if it's worked
/// out from a `labeled` value. An answer of yes or no has none (Types → Labels, rule 6). One that the value holds isn't
/// worked out, like an item of a `Pii<List<boolean>>`, which `List` declares as a `T`.
pub(crate) fn worked_out(declares: &Ty, ty: Ty, labeled: bool) -> Ty {
    apply_pii(ty, labeled && *declares != Ty::BOOLEAN)
}

/// What has the label on each of its parts, where a labeled `ty` has it as a whole: `List<Pii<string>>` for a
/// `List<string>`.
pub(crate) fn with_labeled_parts(ty: &Ty) -> Ty {
    if !matches!(ty, Ty::Adt(_)) {
        return ty.clone();
    }
    ty.map_parts(|part| Ty::pii(part.clone()))
}

/// What may be given for a parameter of the library, which its file `declares` like this and which is a `ty` in this
/// call. The library branches by the answer of a test, like that of `filter`, and by an order, like that of
/// `sortedWith`. No label follows a branch, so a stored yes or no may have one there, and so may the number of an order
/// (Types → Labels, rule 6).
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

/// Whether the library function with the signature `called` only asks the function that it's given for `param` about a
/// value: a test like that of `filter`, an order like that of `sortedWith`, and a key that it compares, like that of
/// `sortedBy` (Language specification → Effects and contexts → Functions as values, rule 1).
#[must_use]
pub fn is_question(called: &FnSig, param: &ParamSig) -> bool {
    let Ty::Fn(function) = param.ty.behind_null() else {
        return false;
    };
    let is_compared = |it: &ConstraintSig| {
        let interface = it.interface.as_ref();
        function.ret == Ty::Param(it.param)
            && interface.is_some_and(|it| it.is_std(StdId::COMPARABLE))
    };
    is_test(function) || is_order(function) || called.constraints.iter().any(is_compared)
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
    let ret = worked_out(&method.ret, method.ret.clone(), true);
    Ty::func(params, ret)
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

/// Whether a value of the type `ty` has the label, or holds one that has it.
pub(crate) fn holds_label(db: &dyn DeclDb, ty: &Ty) -> bool {
    label_in(db, ty).is_some()
}

/// The first labeled value in a value of the type `ty`: its type, and the fields that lead to it, `address.street`.
/// None lead to one that's the value itself, or an item of it.
#[must_use]
pub fn label_in(db: &dyn DeclDb, ty: &Ty) -> Option<(Vec<Name>, Ty)> {
    let is_label = |ty: &Ty| matches!(ty, Ty::Pii(_)).then_some(true);
    find(db, ty, &is_label, &mut Vec::new())
}

/// The fields that lead to the first `Password` that a value of the type `ty` keeps. A function that gives one keeps
/// none, and neither does what isn't data: a `Form` drops the one it has.
pub(crate) fn password_in(db: &dyn DeclDb, ty: &Ty) -> Option<Vec<Name>> {
    let is_password = |ty: &Ty| {
        let Ty::Adt(adt) = ty else {
            return matches!(ty, Ty::Fn(_)).then_some(false);
        };
        let TypeDefId::Std(id) = adt.def else {
            return None;
        };
        let is_it = id == StdId::PASSWORD;
        (is_it || !id.has_json_form()).then_some(is_it)
    };
    Some(find(db, ty, &is_password, &mut Vec::new())?.0)
}

/// The first part of a value of the type `ty` that `is_it` says yes to, and the fields that lead to it. Where it
/// says no, nothing inside is one, and `None` stands for "maybe inside". The declarations in `read` are answered
/// already.
fn find(
    db: &dyn DeclDb,
    ty: &Ty,
    is_it: &dyn Fn(&Ty) -> Option<bool>,
    read: &mut Vec<TypeDefId>,
) -> Option<(Vec<Name>, Ty)> {
    if let Some(answer) = is_it(ty) {
        return answer.then(|| (Vec::new(), ty.clone()));
    }
    laros_base::maybe_grow(|| match ty {
        Ty::Nullable(inner) | Ty::Owned(inner) | Ty::Pii(inner) => find(db, inner, is_it, read),
        Ty::Fn(function) => find(db, &function.ret, is_it, read),
        Ty::Adt(adt) => {
            let in_args = adt.args.iter().find_map(|arg| find(db, arg, is_it, read));
            if in_args.is_some() || read.contains(&adt.def) {
                return in_args;
            }
            read.push(adt.def.clone());
            let declared = db.type_decl(adt.def.key()?)?;
            let in_field = |name: &Name, (mut path, part): (Vec<Name>, Ty)| {
                path.insert(0, name.clone());
                (path, part)
            };
            match &declared.kind {
                TypeDeclKind::Record { fields, .. } | TypeDeclKind::Collection { fields } => {
                    fields.iter().find_map(|it| {
                        let found = find(db, &it.ty, is_it, read)?;
                        Some(in_field(&it.name, found))
                    })
                }
                TypeDeclKind::Union { members, .. } => {
                    members.iter().find_map(|member| match &member.kind {
                        UnionMemberKind::NewCase { fields, .. } => fields.iter().find_map(|it| {
                            let found = find(db, &it.ty, is_it, read)?;
                            Some(in_field(&it.name, found))
                        }),
                        UnionMemberKind::TypeCase { ty }
                        | UnionMemberKind::TaggedObject { ty, .. } => find(db, ty, is_it, read),
                    })
                }
                TypeDeclKind::Newtype { inner, .. } => find(db, inner, is_it, read),
                TypeDeclKind::Interface { .. }
                | TypeDeclKind::Store { .. }
                | TypeDeclKind::Foreign { .. } => None,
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
        | Ty::CatchErr(_) => None,
    })
}
