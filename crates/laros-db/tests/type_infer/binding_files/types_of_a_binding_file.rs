//! The types that a binding file declares, named in Laros. "A written type's names resolve in the binding file's own
//! type declarations, then its imports from other binding files, then its imports from packages, through their saved
//! files" (Compiler → 11. Type checking → What counts as written out).

use laros_diagnostics::messages::T014;

use crate::programs::{Says, does_not_fit};

use crate::rows_in_a_project::InProject;

use super::LIB;

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

#[test]
fn a_type_is_imported_by_its_name() {
    LIB.assert_types(&[
        (
            "function string show(CustomerRow row) { return row.name }",
            &["row: CustomerRow", "row.name: string"],
        ),
        (
            "function number show(store.OrderRow row) { return row.lines.length }",
            &[
                "row: OrderRow",
                "row.lines: List<LineRow>",
                "row.lines.length: number",
            ],
        ),
        (
            "function Result<number, JsError> show(store.Database db) { return db.count(\"orders\") }",
            &[
                "db: Database",
                "\"orders\": string",
                "db.count(\"orders\"): Result<number, JsError>",
            ],
        ),
    ]);
}

/// "Any other, when nothing … fixes it, at its default, as TypeScript does" (API reference → 7.3 → How a package's
/// types are read).
#[test]
fn a_generic_type_takes_its_type_arguments_or_their_defaults() {
    LIB.assert_types(&[
        (
            "function string? show(PageOf<CustomerRow> page) { return page.items[0]?.name ?? page.next }",
            &[
                "page: Page<CustomerRow, string?>",
                "page.items: List<CustomerRow>",
                "0: number",
                "page.items[0]: CustomerRow?",
                "page.items[0]?.name: string?",
                "page: Page<CustomerRow, string?>",
                "page.next: string?",
                "page.items[0]?.name ?? page.next: string?",
            ],
        ),
        (
            "function number show(PageOf<OrderRow, number> page) { return page.next }",
            &["page: Page<OrderRow, number>", "page.next: number"],
        ),
    ]);
}

#[test]
fn a_type_comes_from_another_binding_file_or_from_a_package() {
    LIB.assert_types(&[
        // `Address` is of `people.ts`, whose `CustomerRow` is of `store.ts` again.
        (
            "function Result<string, JsError> show() { Address? there = addressOf(\"c1\")?\n return Ok(there?.of.name ?? \"\") }",
            &[
                "\"c1\": string",
                "addressOf(\"c1\"): Result<Address?, JsError>",
                "addressOf(\"c1\")?: Address?",
                "there: Address?",
                "there?.of: CustomerRow?",
                "there?.of.name: string?",
                "\"\": string",
                "there?.of.name ?? \"\": string",
                "Ok(there?.of.name ?? \"\"): Result<string, JsError>",
            ],
        ),
        (
            "function Result<string, JsError> show(CustomerRow row) { return nameOf(row) }",
            &["row: CustomerRow", "nameOf(row): Result<string, JsError>"],
        ),
        (
            "function Result<PageOf<CustomerRow>, JsError> show() { return pageOf(20) }",
            &[
                "20: number",
                "pageOf(20): Result<Page<CustomerRow, string?>, JsError>",
            ],
        ),
        // A class of a package whose types are saved.
        (
            "function Result<Chart.Size, JsError> show(Chart chart) { return sizeOf(chart) }",
            &["chart: Chart", "sizeOf(chart): Result<Chart.Size, JsError>"],
        ),
    ]);
    LIB.assert_mistakes(vec![
        (
            "function string show(Address there) { return «there.of.nmae» }",
            T014::Near {
                ty: "CustomerRow",
                name: "nmae",
                near: "name",
            }
            .into(),
            "function string show(Address there) { return there.of.name }",
        ),
        (
            "function Result<string, JsError> show(OrderRow row) { return nameOf(«row») }",
            mismatch("OrderRow", "CustomerRow"),
            "function Result<string, JsError> show(Address there) { return nameOf(there.of) }",
        ),
        (
            "function Result<Chart.Size, JsError> show() { return sizeOf(«\"tea\"») }",
            mismatch("string", "Chart"),
            "function Result<Chart.Size, JsError> show(Chart chart) { return sizeOf(chart) }",
        ),
    ]);
}

/// TypeScript refuses such a type, and Laros has to come to an end with it.
#[test]
fn two_types_of_two_files_that_only_name_each_other_are_nothing_that_is_known() {
    let in_a_circle = InProject {
        before: "import { Near } from \"~/bindings/near.ts\"",
        beside: &[
            (
                "bindings/near.ts",
                "import type { Far } from \"./far\";\nexport type Near = Far;\n",
            ),
            (
                "bindings/far.ts",
                "import type { Near } from \"./near\";\nexport type Far = Near;\n",
            ),
        ],
        ..LIB
    };
    in_a_circle.assert_types(&[(
        "function string show(Near it) { return it.name }",
        &["it: Unknown", "it.name: Unknown"],
    )]);
}
