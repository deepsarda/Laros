//! "With `import * as store`, the error is at the name behind the dot, as in `store.draftOf`, so an export that nothing
//! uses needs no type" (Language specification → Modules → Binding files, rule 1). It's the error that the name has
//! between braces too, which `imports_from_a_binding_file.rs` goes through.

use laros_diagnostics::messages::{F028, F063, S181};

use crate::common_errors::near_in_file;
use crate::{Expected, assert_errors, assert_no_errors, error};

const STORE: &str = "bindings/store.ts";

/// Exports with their types and without, and a function that isn't exported.
const STORE_TEXT: &str = "\
import { sqliteTable, text } from \"drizzle-orm/sqlite-core\";
export type Row = { id: string };
export type Draft = Partial<Row>;
export const limit: number = 5;
export const table = sqliteTable(\"rows\", { id: text().primaryKey() });
export function slug(title: string): string { return title; }
export function untyped(title) { return title; }
export function draftOf(id: string): Partial<Row> { return { id }; }
export function rowOf(id: string): Row | null { return null; }
function hidden(): string { return \"\"; }
";

const IMPORT: &str = "import * as store from \"~/bindings/store.ts\"\n";

fn no_type(name: &str) -> Expected {
    error(F063::NoType { file: STORE, name })
}

fn worked_out(name: &str) -> Expected {
    let found = "Partial<Row>";
    let file = STORE;
    error(F063::WorkedOut { file, name, found })
}

fn not_exported(name: &str) -> Expected {
    error(F028::NotExported { file: STORE, name })
}

/// Checks a file with `import * as store` and `marked`.
#[track_caller]
fn assert_with_store(marked: &str, expected: &[Expected]) {
    println!("{marked}");
    let using = format!("{IMPORT}{marked}\n");
    assert_errors(&[("lib/a.lr", &using), (STORE, STORE_TEXT)], expected);
}

/// Nothing is said of the exports that these don't use, which have no type.
#[test]
fn an_export_with_its_type_written_is_reached_through_the_files_name() {
    for right in [
        "function number f() { return store.limit }",
        "function Result<string, JsError> f() { return store.slug(\"Green tea\") }",
        "function string f() { return store.slug(\"Green tea\").orBug(\"no slug\") }",
        "function string f(store.Row row) { return row.id }",
        "record Page { store.Row? first; List<store.Row> rows }",
        "function store.Row? f() { return store.rowOf(\"r1\").orBug(\"no row\") }",
    ] {
        assert_with_store(right, &[]);
    }
}

#[test]
fn a_member_has_the_error_that_the_same_name_in_braces_has() {
    for (name, says) in [
        ("table", no_type("table")),
        ("untyped", no_type("untyped")),
        ("draftOf", worked_out("draftOf")),
        ("hidden", not_exported("hidden")),
        ("remove", not_exported("remove")),
        // A slip in the name of one that's there. The quick fix writes that one.
        ("limitt", near_in_file(STORE, "limitt", "limit")),
    ] {
        let in_braces = format!("import {{ «{name}» }} from \"~/bindings/store.ts\"\n");
        assert_errors(
            &[("lib/a.lr", &in_braces), (STORE, STORE_TEXT)],
            std::slice::from_ref(&says),
        );
        assert_with_store(
            &format!("function void f() {{ log.info(\"a\", value: store.«{name}») }}"),
            &[says],
        );
    }
}

/// That the checker of types adds none is in `type_infer/binding_files`.
#[test]
fn a_member_without_a_type_has_its_error_wherever_it_stands() {
    for (marked, name) in [
        ("function void f() { store.«untyped»(\"a\") }", "untyped"),
        (
            "function string f() { return store.«untyped»(\"a\").orBug(\"no\") }",
            "untyped",
        ),
        (
            "function List<string> f() { return [\"a\"].map(store.«untyped») }",
            "untyped",
        ),
        (
            "function string f() { return store.«table».id.name }",
            "table",
        ),
        ("function string f() { return store?.«table» }", "table"),
        ("number size = store.«table»", "table"),
        ("record Page { number size = store.«table» }", "table"),
        ("function void f(number size = store.«table») { }", "table"),
    ] {
        assert_with_store(marked, &[no_type(name)]);
    }
    assert_with_store(
        "test \"a\" {\n  mock store.«remove» => 1\n}",
        &[not_exported("remove")],
    );
}

#[test]
fn a_type_behind_the_dot_has_the_error_of_a_type_in_braces() {
    for (marked, says) in [
        (
            "function void f(store.«Draft» draft) { }",
            worked_out("Draft"),
        ),
        (
            "record Page { List<store.«Draft»> drafts }",
            worked_out("Draft"),
        ),
        (
            "function void f(store.«Rowe» row) { }",
            near_in_file(STORE, "Rowe", "Row"),
        ),
        (
            "function void f(store.«Order»? order) { }",
            not_exported("Order"),
        ),
    ] {
        assert_with_store(marked, &[says]);
    }
}

/// What another file exports may have any name. A type that's missing here is this file's to write.
#[test]
fn a_file_that_exports_all_of_another_file_too_only_answers_for_its_own() {
    let more = "bindings/more.ts";
    let text = "\
export * from \"./store\";
export const known: number = 1;
export const count = [5];
";
    let using = "\
import * as more from \"~/bindings/more.ts\"
function void f() { log.info(\"a\", value: more.«count») }
function number g() { return more.known }
function void h() { log.info(\"a\", value: more.other) }
";
    let name = "count";
    assert_errors(
        &[("lib/a.lr", using), (more, text), (STORE, STORE_TEXT)],
        &[error(F063::NoType { file: more, name })],
    );
}

/// The import has the one error, and nothing is said of the names behind the dot.
#[test]
fn a_member_of_a_file_that_is_not_typescript_has_no_error_of_its_own() {
    let using = "\
import * as store from «\"~/bindings/store.ts\"»
function void f(store.Row row) { store.slug(\"a\"); log.info(\"a\", value: store.remove) }
";
    let broken = "export type Row = { id: string };\nexport function slug(: string { }\n";
    let (file, line) = (STORE, 2);
    assert_errors(
        &[("lib/a.lr", using), (STORE, broken)],
        &[error(F063::Broken { file, line })],
    );
}

/// "An import has one form, so two of JavaScript's at once are two imports" (Language specification → Modules → Imports,
/// rule 2). A binding file may have a default export, as a package may.
#[test]
fn a_default_and_other_names_of_a_binding_file_are_two_imports() {
    let store =
        format!("{STORE_TEXT}export default function total(rows: Row[]): number {{ return 1; }}\n");
    for (second, used) in [("{ slug }", "slug(\"a\")"), ("* as all", "all.slug(\"a\")")] {
        let below =
            format!("function void f() {{ {used}.orBug(\"no\"); total([]).orBug(\"no\") }}\n");
        let both = format!("total from \"~/bindings/store.ts\"\nimport {second}");
        assert_errors(
            &[
                (
                    "lib/a.lr",
                    &format!("import «total, {second}» from \"~/bindings/store.ts\"\n{below}"),
                ),
                (STORE, &store),
            ],
            &[error(S181 {}).rewritten_as(&both)],
        );
        // What the quick fix leaves.
        assert_no_errors(&[
            (
                "lib/a.lr",
                &format!("import {both} from \"~/bindings/store.ts\"\n{below}"),
            ),
            (STORE, &store),
        ]);
    }
}
