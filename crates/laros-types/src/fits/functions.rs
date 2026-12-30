//! The functions of a package as values: one that's handed on, what Laros code gets for it, and a method as the field
//! that it is in JavaScript (API reference → 7.3 → Calling package values, tagged strings and callbacks).

use laros_hir::LibraryFunction;

use super::std_adt_named;
use crate::decl::{DeclDb, FieldDecl, ItemSignatureKind, Runs, TypeDeclKind};
use crate::packages::is_of_a_package;
use crate::ty::{FnOf, FnTy, Ty};

/// The type of the function that a package exports, where `ty` is one: that of its first form.
pub(crate) fn as_function(db: &dyn DeclDb, ty: &Ty) -> Option<Ty> {
    let function = as_value(db, &first_form(db, ty)?, usize::MAX);
    (!function.contains_unknown()).then_some(function)
}

/// The names of the parameters of the function that a package exports, where `ty` is one.
pub(crate) fn names_of_params(db: &dyn DeclDb, ty: &Ty) -> Vec<String> {
    let signature = first_form(db, ty).map(|form| db.signature(&form.key));
    let kind = signature.as_ref().map(|signature| &signature.kind);
    let Some(ItemSignatureKind::Function(function)) = kind else {
        return Vec::new();
    };
    let names = function.params.iter().map(|param| param.name.to_string());
    names.collect()
}

fn first_form(db: &dyn DeclDb, ty: &Ty) -> Option<LibraryFunction> {
    let Ty::Adt(adt) = ty else {
        return None;
    };
    let key = adt.def.key().filter(|_| is_of_a_package(&adt.def));
    let decl = key.and_then(|key| db.type_decl(key))?;
    let TypeDeclKind::Foreign {
        fields,
        functions,
        is_class: false,
        ..
    } = &decl.kind
    else {
        return None;
    };
    let first = functions.first()?;
    (fields.is_empty() && !first.on_a_value).then(|| first.clone())
}

/// The type of the function `form` as a value that's called with `given` arguments, without the parameters that it can
/// do without there. It's `Unknown` for one that takes any number of them. That of a method leaves out the value in front
/// of the dot, and keeps the type parameters of that one's type.
pub(super) fn as_value(db: &dyn DeclDb, form: &LibraryFunction, given: usize) -> Ty {
    let signature = db.signature(&form.key);
    let ItemSignatureKind::Function(it) = &signature.kind else {
        return Ty::Unknown;
    };
    if form.takes_many {
        return Ty::Unknown;
    }
    // What stands for a type parameter is found where the function is called.
    let mut open = Vec::new();
    if form.on_a_value
        && let Some(Ty::Adt(on)) = it.params.first().map(|on| &on.ty)
    {
        open.extend(on.args.iter().cloned());
    }
    open.resize(it.type_params.len(), Ty::Unknown);
    let params = it.params.iter().skip(usize::from(form.on_a_value));
    let params = params.enumerate();
    let params = params.filter(|(at, param)| *at < given || !param.has_default);
    let params = params.map(|(_, param)| param.ty.subst_params(&open));
    let returns = it.return_ty.subst_params(&open);
    Ty::function(params.collect(), returns, of_a_package(it.runs))
}

/// The methods among the `functions` of a package's type, each as the field that it is in JavaScript: one that holds a
/// function. One with several forms is `Unknown`, and so is what one gives that may give anything.
pub(crate) fn methods_as_fields(db: &dyn DeclDb, functions: &[LibraryFunction]) -> Vec<FieldDecl> {
    let mut fields: Vec<FieldDecl> = Vec::new();
    for form in functions.iter().filter(|it| it.on_a_value) {
        let Some(name) = form.key.name.ident() else {
            continue;
        };
        if let Some(same) = fields.iter_mut().find(|field| field.name == *name) {
            same.ty = Ty::Unknown;
            continue;
        }
        let mut ty = as_value(db, form, usize::MAX);
        if let Ty::Fn(it) = &ty
            && it.ret == Ty::JsValue
        {
            ty = Ty::function(it.params.clone(), Ty::Unknown, it.of);
        }
        fields.push(FieldDecl {
            name: name.clone(),
            ty,
            has_default: false,
            attrs: Vec::new(),
        });
    }
    fields
}

/// Whose function it is that runs at `runs`, as a value.
pub(crate) const fn of_a_package(runs: Runs) -> FnOf {
    match runs {
        Runs::Foreign { waits, throws } => FnOf::Package { waits, throws },
        Runs::Exposed | Runs::Server | Runs::Worker | Runs::Caller | Runs::Library => FnOf::Laros,
    }
}

/// The function `from` as Laros code holds it where a `to`, one of Laros, is expected. One that a package hands out gives
/// a `Result`, so that there's always an `Err` to decide about (API reference → 7.3 → Calling package values, tagged
/// strings and callbacks). `None` for any other.
pub(crate) fn as_held(db: &dyn DeclDb, from: &Ty, to: &Ty) -> Option<Ty> {
    let Ty::Fn(called) = to.behind_null() else {
        return None;
    };
    let exported = as_function(db, from);
    let Ty::Fn(given) = exported.as_ref().unwrap_or(from).behind_null() else {
        return None;
    };
    let is_held = given.throws() && !given.waits() && !called.is_foreign();
    is_held.then(|| as_given(&Ty::Fn(given.clone())))
}

/// What Laros code gets as a `ty`, a type of a package: each function in it gives a `Result`.
pub(crate) fn as_given(ty: &Ty) -> Ty {
    if let Ty::Fn(given) = ty
        && given.throws()
        && !given.waits()
    {
        return Ty::func(given.params.clone(), given_by(given));
    }
    ty.map_parts(as_given)
}

/// What Laros code gets from the function `given` of a package.
pub(super) fn given_by(given: &FnTy) -> Ty {
    if given.throws() {
        std_adt_named("Result", [given.ret.clone(), std_adt_named("JsError", [])])
    } else {
        given.ret.clone()
    }
}
