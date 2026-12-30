//! What a new version of a package's saved file checks again (Compiler → 9. Incremental builds and the 50 ms target →
//! A package): "`infer` of each body that calls an export whose type changed", and "`package_exports` comes out equal
//! when no export's type changed".

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_db::{ItemId, LarosDb, file_items, infer, package_exports};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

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
    let file = db.laros_file(&fp(USING)).expect("a Laros file");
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
    let mut keys = Keys::files(&db, &[SAVED, USING]).items(&db, USING);
    for (kind, name, label) in [
        (ItemKind::Interface, "Chart", "Chart"),
        (ItemKind::Interface, "open", "typeof open"),
        (ItemKind::Interface, "count", "typeof count"),
        (ItemKind::Function, "open", "open()"),
        (ItemKind::Function, "count", "count()"),
    ] {
        keys = keys.item(ItemId::new(&db, of_the_package(kind, name)), label);
    }
    forget_executed_queries(&db);

    db.set_file(fp(SAVED), CHARTS.replace(old, new).as_str());
    check(&db);
    let ran = executed_queries(&db, &keys);
    (ran, package_exports(&db, saved) == before)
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
