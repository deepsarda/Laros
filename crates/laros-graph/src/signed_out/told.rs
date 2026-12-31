//! The error of a function that gives everyone personal data.

use laros_base::{ItemKey, Name};
use laros_diagnostics::messages::L002;
use laros_diagnostics::{Anchor, Arg, BodyNode, BodyPart, BodyRef, Diagnostic, Message};
use laros_types::print_ty;

use super::gives::GivenPii;

/// The error of `item`, which is `@public` and gives `given` to a visitor who isn't signed in.
#[must_use]
pub fn given_to_everyone(item: &ItemKey, given: &GivenPii) -> Diagnostic {
    let function = item.name.ident().map_or("", Name::as_str);
    let ty = Arg::Ty(print_ty(&given.pii.ty));
    let path: Vec<&str> = given.pii.path.iter().map(Name::as_str).collect();
    let message: Message = match path.last() {
        Some(&field) => L002::InAField {
            function,
            path: path.join("."),
            ty,
            field,
        }
        .into(),
        None => L002::Itself { function, ty }.into(),
    };
    let body = BodyRef {
        item: item.clone(),
        part: BodyPart::Block,
    };
    let node = BodyNode::Expr(given.at.into_raw());
    Diagnostic::new(message, Anchor::Body { body, node })
}
