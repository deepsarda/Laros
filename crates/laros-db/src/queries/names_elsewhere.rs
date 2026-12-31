//! The files that declare a name which another file doesn't know, for the error there.
//!
//! **Only what shows errors asks,** and only about such a name. So a project where every import is
//! there never runs these queries, and what a file's own errors are ([`laros::front_end_diagnostics`])
//! depends on no file that it doesn't import.

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use laros_base::Name;
use laros_diagnostics::{Anchor, Code, Diagnostic};
use laros_hir::{
    BodyResolution, DeclaredName, DeclaredNames, FileOfUse, ImportingFile, told_of_other_files,
};

use crate::Db;
use crate::inputs::NameId;
use crate::laros_file::{self as laros, LarosFile, laros_files};

use super::graph::facts::graph_diagnostics_for;
use super::hir::bodies_of;

/// Every name that a Laros file of the project declares at its top level, with the files that do.
#[salsa::tracked(returns(clone))]
pub fn declared_names(db: &dyn Db) -> Arc<DeclaredNames> {
    let files = laros_files(db).map(|file| {
        let path = file.source().path(db).clone();
        (path, laros::file_exports(db, file))
    });
    Arc::new(DeclaredNames::new(files.collect()))
}

/// The declarations called `name`, in any letter case, in the order of their files' paths. Comes out
/// equal when other names come or go.
#[salsa::tracked(returns(clone))]
pub fn files_with_name<'db>(db: &'db dyn Db, name: NameId<'db>) -> Arc<[DeclaredName]> {
    declared_names(db).called(name.name(db)).collect()
}

/// Every diagnostic of `file`: [`laros::file_diagnostics`], then those of its graphs. The ones about a name that's
/// found nowhere say here which files of the project have it, and how it's reached there. Where that takes an
/// import from the only one, their edit writes it.
///
/// It's no query: only what shows errors asks for it, and what it reads is stored.
#[must_use]
pub fn diagnostics_in_project(db: &dyn Db, file: LarosFile) -> Vec<Diagnostic> {
    let mut found = laros::file_diagnostics(db, file).to_vec();
    found.extend(graph_diagnostics_for(db, file.source()).iter().cloned());
    if found.is_empty() {
        return found;
    }
    let tree = laros::file_items(db, file);
    let resolutions: Vec<Arc<BodyResolution>> = tree
        .all_items()
        .flat_map(|item| bodies_of(db, &item.key))
        .map(|body| body.resolution())
        .filter(|resolution| !resolution.missing.is_empty())
        .collect();
    if resolutions.is_empty() {
        return found;
    }

    // Only looked up in, never gone through.
    let mut by_place: HashMap<(Code, Anchor), usize> = HashMap::new();
    for (nth, error) in found.iter().enumerate() {
        let place = (error.code(), error.anchor.clone());
        by_place.entry(place).or_insert(nth);
    }
    let (places, text) = (
        laros::file_item_source_map(db, file),
        file.source().text(db),
    );
    let importing = ImportingFile {
        path: file.source().path(db),
        tree: &tree,
        places: &places,
        text: &text,
    };
    let is_broken = found.iter().any(|error| error.code().is_syntax());
    let names_in_bodies = OnceCell::new();
    for missing in resolutions
        .iter()
        .flat_map(|resolution| &resolution.missing)
    {
        let Some(&nth) = by_place.get(&missing.reported) else {
            continue;
        };
        let declare = files_with_name(db, NameId::new(db, missing.name.clone()));
        if declare.is_empty() {
            continue;
        }
        let user = FileOfUse {
            importing,
            is_broken,
            names_in_bodies: names_in_bodies.get_or_init(|| names_in_bodies_of(db, file)),
        };
        if let Some(error) = told_of_other_files(&found[nth], missing, &user, &declare) {
            found[nth] = error;
        }
    }
    found
}

/// The names that the bodies and the signatures in `file` declare for themselves.
fn names_in_bodies_of(db: &dyn Db, file: LarosFile) -> BTreeSet<Name> {
    let mut names = BTreeSet::new();
    let tree = laros::file_items(db, file);
    for body in tree.all_items().flat_map(|item| bodies_of(db, &item.key)) {
        names.extend(body.body().names_in_scopes().cloned());
    }
    names
}
