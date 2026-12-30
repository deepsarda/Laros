//! "An export of something from elsewhere, `export { find } from \"./search\"` or one of an imported name, is what that
//! binding file or package exports, a type, a value or both" (Compiler → 11. Type checking → At a package's and a binding
//! file's boundary).

use laros_diagnostics::messages::{T014, T016, T019};

use crate::packages::CHART_KIT;
use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

use super::LIB;

/// What the other files declare.
const GOODS: (&str, &str) = (
    "bindings/goods.ts",
    "\
export interface Good { name: string; price: number }
export class Refused extends Error { constructor(readonly code: string) { super(code); } }
export default class Cart { total(): number { return 1; } }
export const limit: number = 5;
export let level: string | null = null;
export function find(id: string): Good | null { return null; }
export function chained(): string { return \"\"; }
",
);

/// A file on the way to it.
const AISLE: (&str, &str) = (
    "bindings/aisle.ts",
    "export { chained } from \"./goods\";\nexport { round } from \"./shop\";\n",
);

/// The one file that Laros imports from.
const SHOP: (&str, &str) = (
    "bindings/shop.ts",
    "\
import { limit, Refused } from \"./goods\";
import Cart from \"./goods\";
export { limit, Refused, Cart };
export { find, Good as Item, level, Refused as Turned } from \"./goods\";
export { default as Basket, default } from \"./goods\";
export type { Refused as TurnedType } from \"./goods\";
export { default as Chart } from \"chart-kit\";
export { chained, round } from \"./aisle\";
export { gone } from \"./missing\";
export { nope } from \"./goods\";
",
);

/// A row is a whole function `show` of an ordinary file.
const FROM_THE_SHOP: InProject<'static> = InProject {
    path: "lib/from_the_shop.lr",
    before: "\
import Bag from \"~/bindings/shop.ts\"
import { limit, Refused, Cart, find, Item, level, Turned, Basket, TurnedType, Chart } from \"~/bindings/shop.ts\"
import { chained, round, gone, nope } from \"~/bindings/shop.ts\"
import * as shop from \"~/bindings/shop.ts\"
import { Good } from \"~/bindings/goods.ts\"",
    beside: &[SHOP, GOODS, AISLE, CHART_KIT],
    ..LIB
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

/// The names of the types are those of the file that declares them.
#[test]
fn an_export_from_another_file_is_what_that_file_exports() {
    FROM_THE_SHOP.assert_types(&[
        (
            "function Result<Item?, JsError> show() { return find(\"tea\") }",
            &["\"tea\": string", "find(\"tea\"): Result<Good?, JsError>"],
        ),
        (
            "function number show(Item item) { return item.price + limit }",
            &[
                "item: Good",
                "item.price: number",
                "limit: number",
                "item.price + limit: number",
            ],
        ),
        (
            "function Result<string, JsError> show() { return Turned(\"late\").code }",
            &[
                "\"late\": string",
                "Turned(\"late\"): Refused",
                "Turned(\"late\").code: Result<string, JsError>",
            ],
        ),
        (
            "function Result<number, JsError> show() { return Basket().total() }",
            &[
                "Basket(): Cart",
                "Basket().total(): Result<number, JsError>",
            ],
        ),
        // Over a file in between.
        (
            "function Result<string, JsError> show() { return chained() }",
            &["chained(): Result<string, JsError>"],
        ),
        // Of a package.
        (
            "function number show(Chart chart) { return chart.width }",
            &["chart: Chart", "chart.width: number"],
        ),
    ]);
    FROM_THE_SHOP.assert_right(&[
        // They're one type, by whatever name.
        "function Good show(Item item) { return item }",
        "function TurnedType show(Turned turned) { Refused same = turned\n return same }",
        "function Result<Cart, JsError> show() { return Bag() }",
        "function string show(JsError e) { return match (e.thrown) { Turned turned => turned.code; _ => \"\" } }",
        "function Result<Good?, JsError> show() { return shop.find(\"tea\") }",
    ]);
}

#[test]
fn an_export_from_another_file_has_the_same_errors() {
    FROM_THE_SHOP.assert_mistakes(vec![
        (
            "function Result<Item?, JsError> show() { return find(«5») }",
            mismatch("number", "string"),
            "function Result<Item?, JsError> show() { return find(\"5\") }",
        ),
        (
            "function Result<Item?, JsError> show() { return shop.find(«5») }",
            mismatch("number", "string"),
            "function Result<Item?, JsError> show() { return shop.find(\"5\") }",
        ),
        (
            "function string show(Item item) { return «item.phone» }",
            T014::NoSuchMember {
                ty: "Good",
                name: "phone",
            }
            .into(),
            "function string show(Item item) { return item.name }",
        ),
        (
            "function string show(Item item) { return «item.price» }",
            mismatch("number", "string"),
            "function number show(Item item) { return item.price }",
        ),
        (
            "function Result<Turned, JsError> show() { return Turned(«5») }",
            mismatch("number", "string"),
            "function Result<Turned, JsError> show() { return Turned(\"5\") }",
        ),
        (
            "function string show() { return «limit» }",
            mismatch("number", "string"),
            "function number show() { return limit }",
        ),
        (
            "function string show() { return «chained()» }",
            T019::StillInResult { value: "string" }.into(),
            "function string show() { return chained().orBug(\"It gives one\") }",
        ),
        // "Its `export let` never narrows, since the file can assign it at any time."
        (
            "function string show() { if (level != null) { return «level» }\n return \"\" }",
            T016::NarrowingEndedByHandler { name: "level" }.into(),
            "function string show() { string? now = level\n if (now != null) { return now }\n return \"\" }",
        ),
    ]);
}

/// Two files that export one name from each other, a file that isn't there, and a name that the other file doesn't have.
/// TypeScript reports each of them in the binding file.
#[test]
fn an_export_that_is_nowhere_has_no_error_where_it_is_used() {
    FROM_THE_SHOP.assert_right(&[
        "function void show() { log.info(\"What's there\", round: round, gone: gone, nope: nope) }",
        "function void show(round one, gone two, nope three) { log.info(\"What's there\", one: one, two: two, three: three) }",
    ]);
}
