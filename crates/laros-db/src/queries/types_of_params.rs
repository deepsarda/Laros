//! What the error at a lambda's parameter with no type says of `users.map((u) => u.name)`: the parser finds it and
//! can't know that `u` is a `User`, but the checker does (Language specification → Expressions → Lambdas).

use std::collections::HashMap;

use laros_base::TextRange;
use laros_diagnostics::{
    Anchor, BodyNode, Change, Diagnostic, Edit, Locate, Place, messages::S103,
};
use laros_hir::{LocalId, TypeRef};
use laros_types::as_written;

use crate::Db;
use crate::inputs::ItemId;
use crate::laros_file::{self as laros, LarosFile};
use crate::locate::DbLocate;

use super::hir::bodies_of;
use super::types::infer;

/// Has each of the `errors` of `file` about a lambda's parameters that have no type say which ones they need, with the
/// edit that writes them. One stays as it is where the checker doesn't know all of them.
pub(super) fn give_types(db: &dyn Db, file: LarosFile, errors: &mut [Diagnostic]) {
    let locate = DbLocate::new(db);
    let rows = [S103::VariableOrParameter, S103::Several, S103::Lambda];
    let of_params = errors
        .iter_mut()
        .filter(|error| rows.iter().any(|row| error.message.is(row)));
    // Only looked up in, never gone through.
    let mut untyped: HashMap<TextRange, &mut Diagnostic> = of_params
        .filter_map(|error| Some((locate.range(&error.anchor)?, error)))
        .collect();
    if untyped.is_empty() {
        return;
    }
    let tree = laros::file_items(db, file);
    for part in tree.all_items().flat_map(|item| bodies_of(db, &item.key)) {
        let body = part.body();
        for (_, inner) in body.inner.iter() {
            let mut params = inner.params.clone();
            params.retain(|&(_, ty)| matches!(body.types[ty], TypeRef::Missing));
            let at = |&(local, _): &(LocalId, _)| Anchor::Body {
                body: part.at.clone(),
                node: BodyNode::Local(local.into_raw()),
            };
            let places = params.iter().map(|param| locate.range(&at(param)));
            let whole = places.reduce(|all, next| Some(all?.cover(next?)));
            let Some(error) = whole.flatten().and_then(|at| untyped.get_mut(&at)) else {
                continue;
            };
            let inferred = infer(db, ItemId::new(db, part.at.item.clone()));
            let types = &inferred.of(part.at.part).local_ty;
            let with_type = |param: &(LocalId, _)| {
                let local = param.0;
                let ty = as_written(types.get(local)?)?;
                Some((at(param), format!("{ty} {}", body.locals[local].name)))
            };
            if let Some(written) = params.iter().map(with_type).collect() {
                say_types(error, written);
            }
        }
    }
}

/// Has `error` say what has to be `written` at each place, like `User u`, and gives it the edit that writes it.
fn say_types(error: &mut Diagnostic, mut written: Vec<(Anchor, String)>) {
    let is_bare = error.message.is(&S103::Lambda);
    if let ([(_, param)], true) = (&mut written[..], is_bare) {
        *param = format!("({param})");
    }
    let params: Vec<&str> = written.iter().map(|(_, param)| param.as_str()).collect();
    let right = params.join(", ");
    let word = |name| error.message.word(name).cloned();
    error.message = match (word("names"), word("name")) {
        (Some(names), _) => S103::KnownTypes { names, right }.into(),
        (None, Some(name)) if is_bare => S103::KnownTypeInParentheses { name, right }.into(),
        (None, Some(name)) => S103::KnownType { name, right }.into(),
        (None, None) => return,
    };
    let place = Place::Replace;
    let changes = written.into_iter();
    let changes = changes.map(|(at, text)| Change::Text { at, place, text });
    error.edit = Some(Edit {
        changes: changes.collect(),
        safe: true,
    });
}
