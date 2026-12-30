//! The types of what a declaration writes down: a cookie and the session as JSON, and a tag's parameters as texts
//! (Language specification → Declarations → Other declarations, rules 1 to 3).

use laros_base::ItemKey;
use laros_diagnostics::{Anchor, BodyNode, Diagnostic, Message};
use laros_hir::TypeRefId;

use crate::fits::{KeptAs, WrittenIn, without_json_form, without_text_form};
use crate::ty::{Ty, print_ty};

use super::DeclDb;
use super::lower_ty::signature_body_ref;
use super::signature::ParamSig;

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

fn at_type(key: &ItemKey, error: Message, written: TypeRefId) -> Diagnostic {
    let at = Anchor::Body {
        body: signature_body_ref(key),
        node: BodyNode::Type(written.into_raw()),
    };
    Diagnostic::new(error, at)
}
