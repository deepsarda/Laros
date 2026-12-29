//! Whether an `impl` has the functions of its interface, with the same types, and nothing else
//! (Language specification → Types → Where an impl block goes, rule 3).

use std::fmt::Write as _;

use laros_base::{ItemKey, Name};
use laros_diagnostics::{Anchor, Diagnostic, ItemPart, Message, messages::T009};
use laros_hir::Item;

use crate::ty::{Ty, TypeDefId, print_ty_with};

use super::DeclDb;
use super::signature::{FnSig, ItemSignature, ItemSignatureKind};
use super::type_decl::TypeDeclKind;

/// Compares the functions of `block`, an `impl` for the type `of`, with those of `interface`.
pub(super) fn check_functions(
    db: &dyn DeclDb,
    block: &Item,
    interface: &TypeDefId,
    of: &TypeDefId,
    out: &mut Vec<Diagnostic>,
) {
    // A function that isn't there may be the one that an error took out.
    if block.has_lost_part {
        return;
    }
    let Some(declared) = interface.key().and_then(|key| db.type_decl(key)) else {
        return;
    };
    let TypeDeclKind::Interface { methods: listed } = &declared.kind else {
        return;
    };
    let self_ty = Ty::adt(of.clone(), []);
    let interface = || interface.name().to_owned();
    let mut report = |function: &ItemKey, message: Message| {
        let anchor = Anchor::Item {
            item: function.clone(),
            part: ItemPart::Name,
        };
        out.push(Diagnostic::new(message, anchor));
    };

    for listed in listed.iter().filter(|it| !it.name.is_missing()) {
        let method = listed.name.clone();
        let Some(written) = block.inner.iter().find(|it| it.name == method) else {
            let missing = T009::Missing {
                interface: interface(),
                r#type: of.name().to_owned(),
                method,
            };
            report(&block.key, missing.into());
            continue;
        };
        let signatures = [&listed.key, &written.key].map(|key| db.signature(key));
        if let [Some(wanted), Some(found)] = signatures.each_ref().map(|it| function_of(it))
            && !has_same_types(wanted, found, &self_ty)
        {
            let other = T009::OtherSignature {
                interface: interface(),
                expected: line_of(&method, wanted, &self_ty),
                method,
            };
            report(&written.key, other.into());
        }
    }

    if declared.has_lost_part {
        return;
    }
    for written in block.inner.iter().filter(|it| !it.name.is_missing()) {
        if !listed.iter().any(|it| it.name == written.name) {
            let unlisted = T009::NotInInterface {
                interface: interface(),
                r#type: of.name().to_owned(),
                method: written.name.clone(),
            };
            report(&written.key, unlisted.into());
        }
    }
}

fn function_of(signature: &ItemSignature) -> Option<&FnSig> {
    if let ItemSignatureKind::Function(function) = &signature.kind {
        Some(function)
    } else {
        None
    }
}

/// Whether both take and return the same types, once `Self` is `self_ty`. What an error took out can be
/// the same.
fn has_same_types(wanted: &FnSig, found: &FnSig, self_ty: &Ty) -> bool {
    let is_same = |wanted: &Ty, found: &Ty| {
        wanted.contains_unknown()
            || found.contains_unknown()
            || wanted.subst_self(self_ty) == found.subst_self(self_ty)
    };
    let mut both = wanted.params.iter().zip(&found.params);
    wanted
        .params
        .iter()
        .chain(&found.params)
        .any(|it| it.is_lost)
        || (wanted.params.len() == found.params.len()
            && wanted.type_params.len() == found.type_params.len()
            && is_same(&wanted.return_ty, &found.return_ty)
            && both.all(|(wanted, found)| is_same(&wanted.ty, &found.ty)))
}

/// The first line of the function `name`, as an `impl` for `self_ty` writes it.
fn line_of(name: &Name, function: &FnSig, self_ty: &Ty) -> String {
    let print = |ty: &Ty| {
        print_ty_with(&ty.subst_self(self_ty), |param| {
            let mut names = function.type_params.iter();
            let declared = names.find(|it| it.id == param);
            declared.map_or("_", |it| it.name.as_str()).into()
        })
    };
    let mut line = format!("function {} {name}", print(&function.return_ty));
    if !function.type_params.is_empty() {
        let names: Vec<&str> = function
            .type_params
            .iter()
            .map(|it| it.name.as_str())
            .collect();
        let _ = write!(line, "<{}>", names.join(", "));
    }
    let params = function.params.iter();
    let params: Vec<String> = params
        .map(|it| format!("{} {}", print(&it.ty), it.name))
        .collect();
    let _ = write!(line, "({})", params.join(", "));
    line
}
