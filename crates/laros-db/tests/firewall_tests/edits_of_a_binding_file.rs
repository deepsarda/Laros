//! What an edit of a binding file checks again (Compiler → 9. Incremental builds and the 50 ms target → A package, the
//! row "A binding file is edited"): `binding_exports`, and "`infer` of each body that calls an export whose written type
//! changed". `binding_exports` comes out equal "when no export or written type changed. A change inside a function's body
//! never reaches Laros".

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_db::{ItemId, LarosDb, file_items, infer};
use laros_diagnostics::Code;

use crate::{Keys, SCOPE, executed_queries, forget_executed_queries, fp, queries, scope_errors};

const STORE: &str = "bindings/store.ts";
const ROWS: &str = "bindings/rows.ts";
const USING: &str = "lib/use.lr";
/// What the calls here give. A `return` of one reads the declaration only when its type is wrong, since only then is it
/// compared with each case of the union.
const RESULT: &str = ".laros/std/Result.lr";

/// A function that gives a row, one that has nothing to do with it, and a helper that isn't exported.
const STORE_TEXT: &str = "\
import type { Row } from \"./rows\";

const pad = (text: string) => text.padStart(3);

export function rowOf(id: string): Row {
  return { id: pad(id), title: \"\" };
}

export function count(): number {
  return 1;
}

export const limit: string | null = null;
";

const ROWS_TEXT: &str = "export type Row = { id: string; title: string };\n";

/// One body for each thing that an edit can change, and one that uses no binding file.
const SRC: &str = "\
import { rowOf, count } from \"~/bindings/store.ts\"
import { Row } from \"~/bindings/rows.ts\"
function string titled(Row row) { return row.title }
function Result<Row, JsError> loaded() { return rowOf(\"1\") }
function Result<number, JsError> counted() { return count() }
function number plain() { return 1 }
";

/// The same file imported whole, with a body that uses one of its functions.
const THROUGH_THE_DOT: &str = "\
import * as store from \"~/bindings/store.ts\"
function Result<number, JsError> counted() { return store.count() }
function number plain() { return 1 }
";

/// A body that tests the file's constant, and one that doesn't use it.
const AFTER_A_TEST: &str = "\
import { limit } from \"~/bindings/store.ts\"
function string shown() { return if (limit != null) limit else \"\" }
function number plain() { return 1 }
";

/// A body that calls the one function of the file, and one that doesn't.
const SRC_OF_ONE: &str = "\
import { count } from \"~/bindings/store.ts\"
function Result<number, JsError> counted() { return count() }
function number plain() { return 1 }
";

fn check(db: &LarosDb) -> Vec<Code> {
    let file = db.laros_file(&fp(USING)).expect("a Laros file");
    for item in file_items(db, file).all_items() {
        let _ = infer(db, ItemId::new(db, item.key.clone()));
    }
    scope_errors(db, file).iter().map(|e| e.code()).collect()
}

fn key(file: &str, kind: ItemKind, name: &str) -> ItemKey {
    ItemKey {
        file: fp(file),
        kind,
        name: ItemName::Ident(Name::new(name)),
        nth: 0,
        container: None,
    }
}

/// `keys`, with a name for each type and function of the two binding files, and for the `Result` that their calls give.
fn items_of_the_bindings(db: &LarosDb, mut keys: Keys) -> Keys {
    for (file, kind, name, label) in [
        (ROWS, ItemKind::Interface, "Row", "Row"),
        (STORE, ItemKind::Interface, "rowOf", "typeof rowOf"),
        (STORE, ItemKind::Interface, "count", "typeof count"),
        // All of its exports, as `import * as store` has them: a type with the name of the file.
        (STORE, ItemKind::Interface, STORE, "typeof store"),
        (STORE, ItemKind::Function, "rowOf", "rowOf()"),
        (STORE, ItemKind::Function, "count", "count()"),
        (RESULT, ItemKind::Union, "Result", "Result"),
    ] {
        keys = keys.item(ItemId::new(db, key(file, kind, name)), label);
    }
    keys
}

/// [`after_writing_beside`] the file [`SRC`].
fn after_writing(path: &str, old: &str, new: &str) -> (Vec<Code>, Vec<(String, String)>) {
    after_writing_beside(SRC, path, old, new)
}

/// The errors of the imports of `src`, and what runs again, after `new` is written in place of `old` in the binding file
/// `path`.
fn after_writing_beside(
    src: &str,
    path: &str,
    old: &str,
    new: &str,
) -> (Vec<Code>, Vec<(String, String)>) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(STORE), STORE_TEXT);
    db.set_file(fp(ROWS), ROWS_TEXT);
    db.set_file(fp(USING), src);
    assert_eq!(check(&db), []);
    let keys = Keys::files(&db, &[STORE, ROWS, USING]).items(&db, USING);
    let keys = items_of_the_bindings(&db, keys);
    forget_executed_queries(&db);

    let text = if path == STORE { STORE_TEXT } else { ROWS_TEXT };
    assert_eq!(text.matches(old).count(), 1, "{old}");
    db.set_file(fp(path), text.replace(old, new).as_str());
    let errors = check(&db);
    (errors, executed_queries(&db, &keys))
}

#[test]
fn an_edit_inside_a_function_types_no_laros_code_again() {
    let only_read_again = (vec![], queries(&[(STORE, &["binding_exports"])]));
    for (old, new) in [
        ("return 1;", "return Math.max(1, 2);"),
        // A comment, an empty line, and what isn't exported.
        (
            "export function count",
            "// How many.\n\nexport function count",
        ),
        ("text.padStart(3)", "text.padStart(4).trim()"),
        (
            "const pad = (text: string) =>",
            "const pad = (text: string): string =>",
        ),
    ] {
        assert_eq!(after_writing(STORE, old, new), only_read_again, "{new}");
    }
}

#[test]
fn another_type_of_an_export_checks_only_the_bodies_that_use_it() {
    let still_right: &[&str] = &[];
    for (new, of_result) in [
        ("count(from?: number): number", still_right),
        ("count(): string", &["type_decl"]),
    ] {
        let (errors, ran) = after_writing(STORE, "count(): number", new);
        assert_eq!(errors, [], "{new}");
        assert_eq!(
            ran,
            queries(&[
                (
                    STORE,
                    &["binding_exports", "package_types", "package_exports"]
                ),
                (USING, &["file_scope_with_errors"]),
                ("typeof rowOf", &["type_decl"]),
                ("typeof count", &["type_decl"]),
                ("rowOf()", &["signature"]),
                ("count()", &["signature"]),
                ("counted", &["infer"]),
                ("Result", of_result),
            ]),
            "{new}"
        );
    }
}

/// `rowOf` gives the same type as before, and only that type has another field.
#[test]
fn a_new_field_of_a_row_checks_only_the_bodies_that_read_its_fields() {
    let (errors, ran) = after_writing(ROWS, "title: string", "title: string; left: number");
    assert_eq!(errors, []);
    assert_eq!(
        ran,
        queries(&[
            (
                ROWS,
                &["binding_exports", "package_types", "package_exports"]
            ),
            (STORE, &["package_types"]),
            (USING, &["file_scope_with_errors"]),
            ("Row", &["type_decl"]),
            ("titled", &["infer"]),
        ])
    );
}

/// "The errors are a query of their own", so no name is resolved again.
#[test]
fn an_export_whose_type_is_taken_away_has_its_error_and_resolves_no_body_again() {
    let (errors, ran) = after_writing(STORE, "count(): number", "count()");
    assert_eq!(errors, [Code::F063]);
    assert_eq!(
        ran,
        queries(&[
            (
                STORE,
                &["binding_exports", "package_types", "package_exports"]
            ),
            (USING, SCOPE),
            ("typeof rowOf", &["type_decl"]),
            ("typeof count", &["type_decl"]),
            ("rowOf()", &["signature"]),
            ("count()", &["signature"]),
            ("counted", &["infer"]),
        ])
    );
}

/// What's behind the dot of `import * as store` is looked up as the body's names are, so a body that has one is resolved
/// again after another export's type changed too. It resolves to what it did, so its types stay as they were.
#[test]
fn a_body_that_uses_a_file_imported_whole_is_resolved_again_after_any_other_type() {
    let after = |old, new| after_writing_beside(THROUGH_THE_DOT, STORE, old, new);
    assert_eq!(
        after("return 1;", "return Math.max(1, 2);"),
        (vec![], queries(&[(STORE, &["binding_exports"])]))
    );
    let read_again: (&str, &[&str]) = (
        STORE,
        &["binding_exports", "package_types", "package_exports"],
    );
    // Of a function that the body doesn't use.
    assert_eq!(
        after("rowOf(id: string)", "rowOf(id: string | null)"),
        (
            vec![],
            queries(&[
                read_again,
                (USING, &["file_scope_with_errors"]),
                ("typeof store", &["type_decl"]),
                ("typeof count", &["type_decl"]),
                ("count()", &["signature"]),
                ("counted", &["body_resolution"]),
            ])
        )
    );
    assert_eq!(
        after("count(): number", "count(): string"),
        (
            vec![],
            queries(&[
                read_again,
                (USING, &["file_scope_with_errors"]),
                ("typeof store", &["type_decl"]),
                ("typeof count", &["type_decl"]),
                ("count()", &["signature"]),
                ("counted", &["body_resolution", "infer"]),
                ("Result", &["type_decl"]),
            ])
        )
    );
}

/// The file can assign an `export let` at any time, so a test says nothing about it (Language specification →
/// Expressions → How long a narrowing lasts, rule 1). Its type is the same.
#[test]
fn a_constant_that_becomes_an_export_let_checks_the_bodies_that_test_it() {
    let after = |old, new| after_writing_beside(AFTER_A_TEST, STORE, old, new);
    assert_eq!(
        after("| null = null;", "| null = \"a\";"),
        (vec![], queries(&[(STORE, &["binding_exports"])]))
    );
    let read_again: (&str, &[&str]) = (
        STORE,
        &["binding_exports", "package_types", "package_exports"],
    );
    let scope: (&str, &[&str]) = (USING, &["file_scope_with_errors"]);
    // The type of an export that the body doesn't use.
    assert_eq!(
        after("count(): number", "count(): string"),
        (vec![], queries(&[read_again, scope]))
    );
    assert_eq!(
        after("export const limit", "export let limit"),
        (vec![], queries(&[read_again, scope, ("shown", &["infer"])]))
    );
}

/// `lib/use.lr` imports from a file that only has `export { … } from` another one. That one's edit reaches the body, and
/// not one inside of a function.
#[test]
fn an_edit_of_a_file_whose_exports_another_one_hands_on() {
    let after = |old, new| {
        let mut db = LarosDb::with_event_logging();
        let handed_on = "export { count } from \"./rows\";\n";
        let counts = "export function count(): number {\n  return 1;\n}\n";
        db.set_file(fp(STORE), handed_on);
        db.set_file(fp(ROWS), counts);
        db.set_file(fp(USING), SRC_OF_ONE);
        assert_eq!(check(&db), []);
        let keys = Keys::files(&db, &[STORE, ROWS, USING]).items(&db, USING);
        let item = |file, kind, name| ItemId::new(&db, key(file, kind, name));
        let keys = keys
            .item(item(ROWS, ItemKind::Interface, "count"), "typeof count")
            .item(item(ROWS, ItemKind::Function, "count"), "count()")
            .item(item(RESULT, ItemKind::Union, "Result"), "Result");
        forget_executed_queries(&db);
        assert_eq!(counts.matches(old).count(), 1, "{old}");
        db.set_file(fp(ROWS), counts.replace(old, new).as_str());
        (check(&db), executed_queries(&db, &keys))
    };
    assert_eq!(
        after("return 1;", "return Math.max(1, 2);"),
        (vec![], queries(&[(ROWS, &["binding_exports"])]))
    );
    assert_eq!(
        after("number", "string"),
        (
            vec![],
            queries(&[
                (ROWS, &["binding_exports", "package_types"]),
                (STORE, &["package_types"]),
                (USING, &["file_scope_with_errors"]),
                ("typeof count", &["type_decl"]),
                ("count()", &["signature"]),
                ("counted", &["infer"]),
                ("Result", &["type_decl"]),
            ])
        )
    );
}
