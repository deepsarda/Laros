//! What a new version of a package's saved file checks again (Compiler → 9. Incremental builds and the 50 ms target →
//! A package): "`infer` of each body that calls an export whose type changed", and "`package_exports` comes out equal
//! when no export's type changed".

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_db::{ItemId, LarosDb, file_items, front_end_diagnostics, infer, package_exports};
use laros_diagnostics::Code;

use crate::{Keys, SCOPE, executed_queries, forget_executed_queries, fp, queries, scope_errors};

const SAVED: &str = ".laros/npm/charts.json";
const USING: &str = "lib/use.lr";

/// A class with a field, a function that gives it, and another function that has nothing to do with either.
const CHARTS: &str = r#"{
  "exports": {
    ".": {
      "Chart": { "type": { "named": { "name": "Chart" } } },
      "open": { "value": { "named": { "name": "open" } } },
      "count": { "value": { "named": { "name": "count" } } }
    }
  },
  "types": {
    "Chart": { "fields": [{ "name": "title", "type": "string" }] },
    "open": { "calls": [{ "params": [], "returns": { "named": { "name": "Chart" } } }] },
    "count": { "calls": [{ "params": [], "returns": "number" }] }
  }
}"#;

/// One body for each thing that a new version can change, and one that uses no package.
const SRC: &str = "\
import { Chart, open, count } from \"charts\"
function string titled(Chart chart) { return chart.title }
function Result<Chart, JsError> opened() { return open() }
function Result<number, JsError> counted() { return count() }
function number plain() { return 1 }
";

fn check(db: &LarosDb) {
    check_file(db, USING);
}

fn check_file(db: &LarosDb, path: &str) {
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    for item in file_items(db, file).all_items() {
        let _ = infer(db, ItemId::new(db, item.key.clone()));
    }
}

/// The key of `name`, a type or a function of the package.
fn of_the_package(kind: ItemKind, name: &str) -> ItemKey {
    ItemKey {
        file: fp(SAVED),
        kind,
        name: ItemName::Ident(Name::new(name)),
        nth: 0,
        container: None,
    }
}

/// What runs again after `new` is written in place of `old` in the saved file, and whether the package's exports
/// come out equal.
fn after_saving(old: &str, new: &str) -> (Vec<(String, String)>, bool) {
    assert_eq!(CHARTS.matches(old).count(), 1, "{old}");
    let mut db = LarosDb::with_event_logging();
    let saved = db.set_file(fp(SAVED), CHARTS);
    db.set_file(fp(USING), SRC);
    check(&db);
    let before = package_exports(&db, saved);
    assert!(before.is_some());
    let keys = items_of_the_package(&db, Keys::files(&db, &[SAVED, USING]).items(&db, USING));
    forget_executed_queries(&db);

    db.set_file(fp(SAVED), CHARTS.replace(old, new).as_str());
    check(&db);
    let ran = executed_queries(&db, &keys);
    (ran, package_exports(&db, saved) == before)
}

/// `keys`, with a name for each type and function of the package.
fn items_of_the_package(db: &LarosDb, mut keys: Keys) -> Keys {
    for (kind, name, label) in [
        (ItemKind::Interface, "Chart", "Chart"),
        (ItemKind::Interface, "open", "typeof open"),
        (ItemKind::Interface, "count", "typeof count"),
        (ItemKind::Function, "open", "open()"),
        (ItemKind::Function, "count", "count()"),
    ] {
        keys = keys.item(ItemId::new(db, of_the_package(kind, name)), label);
    }
    keys
}

/// What reads a saved file that says something new, and then `infer` of each of `checked`.
fn read_again_and(checked: &str) -> Vec<(String, String)> {
    queries(&[
        (SAVED, &["package_types", "package_exports"]),
        ("Chart", &["type_decl"]),
        ("typeof open", &["type_decl"]),
        ("typeof count", &["type_decl"]),
        ("open()", &["signature"]),
        ("count()", &["signature"]),
        (checked, &["infer"]),
    ])
}

#[test]
fn a_new_field_in_a_type_of_a_package_checks_only_what_reads_its_fields() {
    let title = r#"{ "name": "title", "type": "string" }"#;
    let (ran, same_exports) = after_saving(
        title,
        &format!(r#"{title}, {{ "name": "width", "type": "number" }}"#),
    );
    assert!(same_exports);
    assert_eq!(ran, read_again_and("titled"));
}

#[test]
fn a_new_parameter_of_a_function_of_a_package_checks_only_what_calls_it() {
    let (ran, same_exports) = after_saving(
        r#""count": { "calls": [{ "params": [], "returns": "number" }] }"#,
        r#""count": { "calls": [{ "params": [{ "name": "from", "type": "number", "optional": true }], "returns": "number" }] }"#,
    );
    assert!(same_exports);
    assert_eq!(ran, read_again_and("counted"));
}

/// A saved file that means the same, like one that another version of `laros add` wrote.
#[test]
fn a_saved_file_with_other_spaces_checks_nothing_again() {
    let (ran, same_exports) = after_saving("\"types\": {", "\"types\":   {\n\n");
    assert!(same_exports);
    assert_eq!(ran, queries(&[(SAVED, &["package_types"])]));
}

#[test]
fn a_new_export_of_a_package_changes_its_exports() {
    let count = r#""count": { "value": { "named": { "name": "count" } } }"#;
    let (_, same_exports) = after_saving(
        count,
        &format!(r#"{count}, "Again": {{ "type": {{ "named": {{ "name": "Chart" }} }} }}"#),
    );
    assert!(!same_exports);
}

/// "A name that isn't in it is a compile error at its import" (API reference → 7.3 npm packages and JavaScript → `laros
/// add`'s translation, binding files and checks), until `laros add` saves it. "The scope of each file that imports the
/// package" runs again for the error, and of the bodies those that call an export of it, since a new one came. `titled`
/// and `plain` call none.
#[test]
fn a_name_added_to_a_saved_file_takes_its_errors_away_and_checks_what_uses_it() {
    const USE: &str = "\
import { Chart, count, total } from \"charts\"
import * as all from \"charts\"
function string titled(Chart chart) { return chart.title }
function Result<number, JsError> counted() { return count() }
function Result<number, JsError> summed() { return total() }
function Result<number, JsError> added() { return all.total() }
function number plain() { return 1 }
";
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(SAVED), CHARTS);
    db.set_file(fp(USING), USE);
    let codes = |db: &LarosDb| {
        check(db);
        let file = db.laros_file(&fp(USING)).expect("a Laros file");
        let errors = front_end_diagnostics(db, file);
        errors.iter().map(|e| e.code()).collect::<Vec<_>>()
    };
    // At the import, and behind the dot.
    assert_eq!(codes(&db), [Code::F028, Code::F028]);
    let mut keys = Keys::files(&db, &[SAVED, USING]).items(&db, USING);
    keys = items_of_the_package(&db, keys);
    for (kind, name, label) in [
        (ItemKind::Interface, "total", "typeof total"),
        (ItemKind::Function, "total", "total()"),
        (ItemKind::Interface, "npm:charts", "all"),
    ] {
        keys = keys.item(ItemId::new(&db, of_the_package(kind, name)), label);
    }
    forget_executed_queries(&db);

    let count = r#""count": { "value": { "named": { "name": "count" } } }"#;
    let calls = r#""count": { "calls": [{ "params": [], "returns": "number" }] }"#;
    let with_total = |it: &str| format!("{it}, {}", it.replace("count", "total"));
    let saved = CHARTS
        .replace(count, &with_total(count))
        .replace(calls, &with_total(calls));
    db.set_file(fp(SAVED), saved.as_str());
    assert_eq!(codes(&db), []);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (SAVED, &["package_types", "package_exports"]),
            (USING, SCOPE),
            (USING, &["front_end_diagnostics"]),
            ("Chart", &["type_decl"]),
            ("typeof count", &["type_decl"]),
            ("typeof total", &["type_decl"]),
            ("all", &["type_decl"]),
            ("count()", &["signature"]),
            ("total()", &["signature"]),
            // It names a type of the package, which comes out equal.
            ("titled", &["signature"]),
            ("counted", &["infer"]),
            ("summed", &["infer"]),
            // What `all.total` means has changed too.
            ("added", &["body_kinds", "body_resolution", "infer"]),
        ])
    );
}

/// "The scope of each file that imports the package", whose error is gone, and "`infer` of each body that calls an
/// export whose type changed", since nothing was known of them before.
#[test]
fn mending_a_saved_file_checks_only_what_uses_its_package() {
    const OTHER: &str = ".laros/npm/maps.json";
    const USING_OTHER: &str = "lib/other.lr";
    let broken = CHARTS.replace("\"types\": {", "<<<<<<< HEAD\n  \"types\": {");
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(SAVED), broken.as_str());
    db.set_file(fp(USING), SRC);
    db.set_file(fp(OTHER), CHARTS);
    db.set_file(fp(USING_OTHER), SRC.replace("charts", "maps").as_str());
    let codes = |db: &LarosDb| {
        [USING, USING_OTHER].map(|path| {
            check_file(db, path);
            let file = db.laros_file(&fp(path)).expect("a Laros file");
            let errors = scope_errors(db, file);
            errors.iter().map(|e| e.code()).collect::<Vec<_>>()
        })
    };
    assert_eq!(codes(&db), [vec![Code::F062], vec![]]);
    let keys = Keys::files(&db, &[SAVED, USING, OTHER, USING_OTHER]).items(&db, USING);
    let keys = items_of_the_package(&db, keys);
    forget_executed_queries(&db);

    db.set_file(fp(SAVED), CHARTS);
    assert_eq!(codes(&db), [vec![], vec![]]);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (SAVED, &["package_types", "package_exports"]),
            (USING, SCOPE),
            ("Chart", &["type_decl"]),
            ("typeof open", &["type_decl"]),
            ("typeof count", &["type_decl"]),
            ("open()", &["signature"]),
            ("count()", &["signature"]),
            ("titled", &["signature", "infer"]),
            ("opened", &["signature", "infer"]),
            ("counted", &["infer"]),
        ])
    );
}
