//! Imports of files that aren't Laros: every asset an import can name, by its ending (API
//! reference → 13.3 Files, folders and routes → Imported files, and their types), and imports with
//! no names, which only a package's stylesheet can have (Modules → Imports, rule 12).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{
    Diagnostic, ImportPart,
    messages::{F024, F033},
};
use laros_hir::{AssetKind, FileBinding, FileKind, FileScope, ItemTree, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::resolve_scope_among;
use crate::{fp, import_at, render_diag_fix, render_diag_message, said_at};

const IMPORTER: &str = "ui/card.component.lr";

/// The scope of a component's file that holds `imports`, beside the files `others`, and its errors.
#[track_caller]
fn scope_of(imports: &str, others: &[&str]) -> (ItemTree, FileScope, Vec<Diagnostic>) {
    let importer = fp(IMPORTER);
    let parsed = parse_file(&importer, imports);
    assert_eq!(parsed.errors(), &[], "{imports}");
    let (tree, _) = lower_item_tree(&importer, &parsed.syntax());
    let mut files: Vec<_> = others.iter().copied().map(fp).collect();
    files.push(importer.clone());
    let (scope, errors) =
        resolve_scope_among(&importer, FileKind::Component, &tree, &files, |_| None);
    (tree, scope, errors)
}

/// The spec's three rows that give something, each ending with the kind of its row. Cameras write theirs in
/// capitals.
#[test]
fn an_asset_of_every_ending_is_imported_as_its_kind() {
    let rows: [(AssetKind, &[&str]); 3] = [
        (
            AssetKind::Image,
            &["png", "jpg", "jpeg", "webp", "gif", "JPG"],
        ),
        (AssetKind::Svg, &["svg"]),
        (
            AssetKind::MediaOrBinary,
            &["mp4", "webm", "mp3", "ogg", "pdf", "wasm"],
        ),
    ];
    for (kind, endings) in rows {
        for ending in endings {
            for (written, path) in [
                (format!("./hero.{ending}"), format!("ui/hero.{ending}")),
                (format!("~/art/hero.{ending}"), format!("art/hero.{ending}")),
            ] {
                let import = format!("import hero from \"{written}\"\n");
                let (_, scope, errors) = scope_of(&import, &[&path]);
                assert_eq!(errors, [], "{written}");
                let file = fp(&path);
                let hero = FileBinding::Asset { file, kind };
                let bindings = BTreeMap::from([(Name::new("hero"), hero)]);
                assert_eq!(scope.bindings, bindings, "{written}");
                assert_eq!(scope.stylesheets, Vec::<String>::new());
            }
        }
    }
}

#[test]
fn an_import_with_no_names_is_an_error_unless_it_is_of_a_packages_stylesheet() {
    for path in [
        "leaflet",
        "leaflet/dist/leaflet",
        "@scope/pkg",
        "leaflet/dist/leaflet.js",
        "./other",
    ] {
        let import = format!("import \"{path}\"\n");
        let (tree, scope, errors) = scope_of(&import, &["ui/hero.png", "ui/other.lr"]);
        let errors: Vec<_> = errors
            .iter()
            .map(|d| {
                let message = render_diag_message(&d.message);
                let fix = render_diag_fix(&d.message);
                (d.code(), d.anchor.clone(), message, fix)
            })
            .collect();
        let expected = said_at(
            import_at(&tree, &fp(IMPORTER), 0, ImportPart::Whole),
            F024::NoNames {},
        );
        assert_eq!(errors, [expected]);
        assert_eq!(scope.bindings, BTreeMap::new(), "{path}");
        assert_eq!(scope.stylesheets, Vec::<String>::new(), "{path}");
    }

    // For a picture, the error says how to give it a name.
    let (tree, scope, errors) = scope_of("import \"./hero.png\"\n", &["ui/hero.png"]);
    let path = import_at(&tree, &fp(IMPORTER), 0, ImportPart::Path);
    let one_name = F033::OneName { what: "picture" };
    assert_eq!(errors, [Diagnostic::new(one_name, path)]);
    assert_eq!(scope.bindings, BTreeMap::new());

    let (_, scope, errors) = scope_of("import \"leaflet/dist/leaflet.css\"\n", &[]);
    assert_eq!(errors, []);
    assert_eq!(scope.bindings, BTreeMap::new());
    assert_eq!(scope.stylesheets, ["leaflet/dist/leaflet.css"]);
}
