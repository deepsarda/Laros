//! The errors of a file but those that its types have, for tests of which names are found and what's said of
//! them: their texts put a name in every place, whatever type it has there. Two test programs include this
//! file.

use laros_db::{
    ItemId, LarosDb, LarosFile, as_shown, diagnostics_in_project, file_items, infer, match_report,
};
use laros_diagnostics::Diagnostic;

/// Each error of `file` that the types of its bodies don't have.
pub(crate) fn found_but_the_types(db: &LarosDb, file: LarosFile) -> Vec<Diagnostic> {
    let of_the_types: Vec<Diagnostic> = file_items(db, file)
        .all_items()
        .flat_map(|item| {
            let item = ItemId::new(db, item.key.clone());
            let (inferred, matches) = (infer(db, item), match_report(db, item));
            [&inferred.diagnostics[..], &matches.diagnostics[..]].concat()
        })
        .collect();
    let mut found = diagnostics_in_project(db, file);
    found.retain(|error| !of_the_types.contains(error));
    found
}

/// What people would see of [`found_but_the_types`], one for a line.
pub(crate) fn shown_but_the_types(db: &LarosDb, file: LarosFile) -> Vec<Diagnostic> {
    as_shown(db, file, found_but_the_types(db, file))
}
