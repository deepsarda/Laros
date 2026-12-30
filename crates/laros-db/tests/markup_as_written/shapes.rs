//! What the check of the markup reads of a declaration. Three test programs include this file.

use laros_db::{ItemId, LarosDb, written_markup};
use laros_parse_back::{MarkupShape, ShapeOrigins};

/// The shape of the body of `item`, and that of its signature, which can hold the markup of a prop's default.
pub(crate) fn shapes_of(db: &LarosDb, item: ItemId<'_>) -> [(MarkupShape, ShapeOrigins); 2] {
    let written = written_markup(db, item);
    [&written.block, &written.signature]
        .map(|(shape, origins)| ((**shape).clone(), origins.clone()))
}
