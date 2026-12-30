//! A name behind the dot of `import * as store` that can't be read has its one error before types are checked, which
//! `name_errors/members_of_a_binding_file.rs` goes through (Language specification → Modules → Binding files, rule 1).
//! What it is stays unknown, so the checker says nothing of it, nor of what follows from it.

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, does_not_fit, wrong_errors_of_the_checker,
};
use crate::rows_in_a_project::InProject;

use super::LIB;

/// `store.ts` has exports with their types and without.
const PARTLY_TYPED: InProject<'static> = InProject {
    before: "\
import * as store from \"~/bindings/store.ts\"
function number twice(number n) { return n * 2 }",
    beside: &[(
        "bindings/store.ts",
        "\
export type Row = { id: string };
export type Draft = Partial<Row>;
export const limit: number = 5;
export const table = { id: { name: \"id\" } };
export function slug(title: string): string { return title; }
export function untyped(title) { return title; }
export function draftOf(id: string): Partial<Row> { return { id }; }
export function rowOf(id: string): Row | null { return null; }
",
    )],
    ..LIB
};

/// What the checker says of `row`, a function `show`, beside the error that its name has already.
fn wrong(row: &str, says: &[Says]) -> Option<String> {
    let source = format!("{}\n{row}\n", PARTLY_TYPED.before);
    let program = Program {
        path: PARTLY_TYPED.path,
        item: PARTLY_TYPED.item,
        source: &source,
        beside: PARTLY_TYPED.beside,
    };
    let difference = wrong_errors_of_the_checker(program, says)?;
    Some(format!("{row}\n{difference}"))
}

#[test]
fn a_name_that_can_not_be_read_has_no_second_error_wherever_it_is_used() {
    let rows = [
        // One without a type.
        "function void show() { store.untyped(\"a\") }",
        "function string show() { return store.untyped(\"a\").orBug(\"no\") }",
        "function List<string> show() { return [\"a\"].map(store.untyped) }",
        "function string show() { return store.table.id.name }",
        "function number show() { return store?.table }",
        // One whose type only TypeScript works out.
        "function string show() { return store.draftOf(\"a\").orBug(\"no\").id }",
        "function string show(store.Draft draft) { return draft.id }",
        // One that the file doesn't export.
        "function string show() { return store.slgu(\"Green tea\") }",
        "function number show() { return twice(store.limitt) }",
        "function string show(store.Rowe row) { return row.id }",
    ];
    let wrong: Vec<String> = rows.iter().filter_map(|row| wrong(row, &[])).collect();
    assert_no_row_is_wrong(rows.len(), &wrong);
}

#[test]
fn what_an_unknown_function_is_given_is_checked_all_the_same() {
    let row = "function void show() { store.untyped(twice(«\"a\"»)) }";
    let says = does_not_fit("string", "number").into();
    assert_eq!(wrong(row, &[says]), None);
}

/// The same with the names that can be read.
#[test]
fn a_name_that_can_be_read_has_the_type_that_the_file_writes() {
    PARTLY_TYPED.assert_types(&[
        (
            "function string show() { return store.slug(\"Green tea\").orBug(\"no slug\") }",
            &[
                "store: bindings/store.ts",
                "\"Green tea\": string",
                "store.slug(\"Green tea\"): Result<string, JsError>",
                "\"no slug\": string",
                "store.slug(\"Green tea\").orBug(\"no slug\"): string",
            ],
        ),
        (
            "function number show() { return twice(store.limit) }",
            &[
                "store: bindings/store.ts",
                "store.limit: number",
                "twice(store.limit): number",
            ],
        ),
        (
            "function string show(store.Row row) { return row.id }",
            &["row: Row", "row.id: string"],
        ),
    ]);
    PARTLY_TYPED.assert_right(&[
        "function store.Row? show() { return store.rowOf(\"r1\").orBug(\"no row\") }",
    ]);
}
