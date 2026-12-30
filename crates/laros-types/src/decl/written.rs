//! The types of what a declaration writes down: a cookie, the session and what an exposed function takes and gives as
//! JSON, and a tag's parameters as texts (Language specification → Declarations → Other declarations, rules 1 to 3;
//! Runtime → The wire format → Which types can travel as a value).

use laros_base::ItemKey;
use laros_diagnostics::{Anchor, BodyNode, Diagnostic, Message, messages::T031};
use laros_hir::{Body, ClauseTypes, TypeRefId};

use crate::fits::{
    KeptAs, WrittenIn, as_stream_ty, is_std_named, without_json_form, without_text_form,
};
use crate::ty::{Ty, print_ty};

use super::DeclDb;
use super::lower_ty::signature_body_ref;
use super::runs::Runs;
use super::signature::{FnSig, ParamSig};

/// Checks the type `ty` of the cookie or the session `key`, which `place` says.
pub(super) fn check_kept(
    db: &dyn DeclDb,
    key: &ItemKey,
    ty: &Ty,
    place: KeptAs,
    out: &mut Vec<Diagnostic>,
) {
    let written = db.signature_body(key).signature_types.declared;
    let error = without_json_form(db, ty, place, print_ty);
    out.extend(error.zip(written).map(|(it, at)| at_type(key, it, at)));
}

/// Checks the parameters of the tag `key`.
pub(super) fn check_tag_params(
    db: &dyn DeclDb,
    key: &ItemKey,
    params: &[ParamSig],
    out: &mut Vec<Diagnostic>,
) {
    let body = db.signature_body(key);
    for (param, &written) in params.iter().zip(&body.signature_types.params) {
        let error = without_text_form(db, &param.ty, WrittenIn::TagParam, print_ty);
        out.extend(error.map(|it| at_type(key, it, written)));
    }
}

/// Checks what the exposed function `key` takes from the browser, and what it gives back.
pub(super) fn check_sent(
    db: &dyn DeclDb,
    key: &ItemKey,
    sig: &FnSig,
    body: &Body,
    out: &mut Vec<Diagnostic>,
) {
    if sig.runs != Runs::Exposed {
        return;
    }
    let types = &body.signature_types;
    for (param, &written) in sig.params.iter().zip(&types.params) {
        let error = match key.name.ident() {
            Some(name) if is_std_named(&param.ty, "Request") => {
                let function = name.as_str();
                Some(T031::TakesRequest { function }.into())
            }
            _ => without_json_form(db, &param.ty, KeptAs::Input, print_ty),
        };
        out.extend(error.map(|it| at_type(key, it, written)));
    }
    let mut check = |ty: &Ty, written: &TypeRefId| {
        let error = without_json_form(db, ty, KeptAs::Answer, print_ty);
        let is_wrong = error.is_some();
        out.extend(error.map(|it| at_type(key, it, *written)));
        is_wrong
    };
    let reported = types.clauses.iter().find_map(|clause| match clause {
        ClauseTypes::Reports(types) => types.first(),
        ClauseTypes::Requires(_) | ClauseTypes::Uses(_) | ClauseTypes::Where(_) => None,
    });
    let progress = sig.reports.iter().zip(reported);
    for (ty, written) in progress.chain(std::iter::once(&sig.return_ty).zip(&types.returns)) {
        if let Some((chunk, error)) = as_stream_ty(ty) {
            // A stream stays where it is, and each chunk travels.
            let _ = check(chunk, written) || check(error, written);
        } else {
            check(ty, written);
        }
    }
}

/// The error `error` at the type `written` in the first line of `key`.
pub(super) fn at_type(key: &ItemKey, error: Message, written: TypeRefId) -> Diagnostic {
    let at = Anchor::Body {
        body: signature_body_ref(key),
        node: BodyNode::Type(written.into_raw()),
    };
    Diagnostic::new(error, at)
}
