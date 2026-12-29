//! What the check of the markup reads of a declaration. Three test programs include this file.

use laros_base::ArenaMap;
use laros_db::{
    ItemId, LarosDb, body, body_resolution, infer, signature_body, signature_resolution,
};
use laros_hir::{Body, ExprId};
use laros_parse_back::{Inserted, MarkupShape, ShapeOrigins, markup_shape};
use laros_types::{InferenceResult, Ty, is_std_named};

/// The shape of the body of `item`, and that of its signature, which can hold the markup of a prop's default.
pub(crate) fn shapes_of(db: &LarosDb, item: ItemId<'_>) -> [(MarkupShape, ShapeOrigins); 2] {
    let inferred = infer(db, item);
    let (own, signature) = (body(db, item), signature_body(db, item));
    [
        markup_shape(
            &own,
            &body_resolution(db, item),
            &what_values_insert(&own, &inferred),
        ),
        // `infer` doesn't look at the default of a prop yet, so no value there has a type.
        markup_shape(
            &signature,
            &signature_resolution(db, item),
            &ArenaMap::new(),
        ),
    ]
}

/// What each expression of `body` inserts where it stands in markup, by its type.
fn what_values_insert(body: &Body, inferred: &InferenceResult) -> ArenaMap<ExprId, Inserted> {
    let mut inserted = ArenaMap::new();
    for (id, _) in body.exprs.iter() {
        let Some(mut ty) = inferred.block.expr_ty.get(id) else {
            continue;
        };
        // A function counts as what it gives.
        loop {
            ty = if let Ty::Nullable(inner) = ty {
                inner
            } else if let Ty::Fn(function) = ty {
                &function.ret
            } else {
                break;
            };
        }
        if matches!(ty, Ty::Unknown | Ty::Void | Ty::Never) {
            continue;
        }
        let kind = if is_std_named(ty, "Markup") {
            Inserted::Markup
        } else if is_std_named(ty, "SafeHtml") {
            Inserted::SafeHtml
        } else {
            Inserted::Text
        };
        inserted.insert(id, kind);
    }
    inserted
}
