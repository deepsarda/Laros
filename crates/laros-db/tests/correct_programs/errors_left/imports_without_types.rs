//! The packages and the binding files that correct programs import and whose types the compiler doesn't
//! know, and the programs that use the browser's own types, `dom`, while it doesn't know those. What they
//! export is `Unknown`, so no mistake with it has an error, and the list of the errors left can't show that
//! something's missing. This one does: `imports_without_types.txt`.

use std::collections::BTreeSet;
use std::path::Path;

use laros_base::FilePath;
use laros_db::{
    ItemId, LarosDb, LarosFile, body_resolution, file_items, file_scope, package_exports,
    signature_resolution,
};
use laros_hir::{FileBinding, ImportTarget, Resolution, StdId};
use laros_test_support::programs;
use laros_types::{package_of, saved_file_of};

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

/// Whether the types of the package that an import's path is in are saved.
fn has_types(db: &LarosDb, path: &str) -> bool {
    let file = saved_file_of(path).and_then(|file| db.source_file(&file));
    file.is_some_and(|file| package_exports(db, file).is_some())
}

/// Whether every export of the binding file `file` is read. `import * as` has them all, and nothing where the file
/// hands on what another one exports, which isn't read yet.
fn is_read(db: &LarosDb, file: &FilePath) -> bool {
    let exports = db
        .source_file(file)
        .and_then(|text| package_exports(db, text));
    let path = format!("~/{}", file.as_str());
    exports.is_some_and(|exports| exports.get(&path, "*").is_some())
}

/// Whether something in `file` names `dom`.
fn uses_dom(db: &LarosDb, file: LarosFile) -> bool {
    let dom = Resolution::Std(StdId::DOM);
    file_items(db, file).all_items().any(|item| {
        let item = ItemId::new(db, item.key.clone());
        let names = [body_resolution(db, item), signature_resolution(db, item)];
        names.iter().any(|names| {
            let values = names.expr_resolutions.values();
            let mut all = values.chain(names.type_resolutions.values());
            all.any(|name| *name == dom)
        })
    })
}

/// Those that `file` imports: a package by its name, and a binding file by its path behind the name of
/// the `program`, since each program has files of its own. `dom` stands behind that name too, although
/// nobody imports it, so that the list says how many programs wait for its types.
pub(super) fn of_file(db: &LarosDb, file: LarosFile, program: &str) -> BTreeSet<String> {
    let scope = file_scope(db, file);
    let of_binding = |binding: &FileBinding| match binding {
        FileBinding::PackageImport { package: path, .. }
        | FileBinding::ImportedNamespace {
            target: ImportTarget::Package(path),
        } => (!has_types(db, path)).then(|| package_of(path).to_owned()),
        FileBinding::BindingFileExport { file, .. }
        | FileBinding::ImportedNamespace {
            target: ImportTarget::BindingFile(file),
        } => (!is_read(db, file)).then(|| format!("{program}: {}", file.as_str())),
        FileBinding::LocalItem(_)
        | FileBinding::ImportedItem(_)
        | FileBinding::ImportedNamespace { .. }
        | FileBinding::Asset { .. }
        | FileBinding::ImportError => None,
    };
    let mut found: BTreeSet<_> = scope.bindings.values().filter_map(of_binding).collect();
    if !has_types(db, "dom") && uses_dom(db, file) {
        found.insert(format!("{program}: dom"));
    }
    found
}
