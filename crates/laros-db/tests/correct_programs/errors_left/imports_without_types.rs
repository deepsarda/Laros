//! The packages and the binding files that correct programs import and whose types the compiler doesn't
//! know. What they export is `Unknown`, so no mistake with it has an error, and the list of the errors
//! left can't show that something's missing. This one does: `imports_without_types.txt`.

use std::collections::BTreeSet;
use std::path::Path;

use laros_db::{LarosDb, LarosFile, file_scope};
use laros_hir::{FileBinding, ImportTarget};
use laros_test_support::programs;

/// Asserts that `found` are just those on the list, which only gets shorter.
#[track_caller]
pub(super) fn assert_on_the_list(found: &BTreeSet<String>) {
    let list = "tests/correct_programs/imports_without_types.txt";
    let list = Path::new(env!("CARGO_MANIFEST_DIR")).join(list);
    programs::assert_on_the_list(&list, found, |listed, found| {
        let new = found.difference(listed);
        let new = new.map(|import| format!("{import}: the compiler doesn't know its types"));
        let gone = listed.difference(found);
        let gone =
            gone.map(|import| format!("{import}: isn't without types, so it leaves the list"));
        new.chain(gone).collect()
    });
}

/// Those that `file` imports: a package by its name, and a binding file by its path behind the name of
/// the `program`, since each program has files of its own.
pub(super) fn of_file(db: &LarosDb, file: LarosFile, program: &str) -> BTreeSet<String> {
    let scope = file_scope(db, file);
    let of_binding = |binding: &FileBinding| match binding {
        FileBinding::PackageImport { package: path, .. }
        | FileBinding::ImportedNamespace {
            target: ImportTarget::Package(path),
        } => Some(package_of(path).to_owned()),
        FileBinding::BindingFileExport { file, .. }
        | FileBinding::ImportedNamespace {
            target: ImportTarget::BindingFile(file),
        } => Some(format!("{program}: {}", file.as_str())),
        FileBinding::LocalItem(_)
        | FileBinding::ImportedItem(_)
        | FileBinding::ImportedNamespace { .. }
        | FileBinding::Asset { .. }
        | FileBinding::ImportError => None,
    };
    scope.bindings.values().filter_map(of_binding).collect()
}

/// The package that an import's path is in: `@scope/name` for `@scope/name/part`.
fn package_of(path: &str) -> &str {
    let names = if path.starts_with('@') { 2 } else { 1 };
    let end = path.match_indices('/').nth(names - 1);
    end.map_or(path, |(at, _)| &path[..at])
}
