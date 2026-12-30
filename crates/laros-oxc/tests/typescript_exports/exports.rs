//! Each way to export something from a TypeScript file, and what the exported name stands for.

use super::check;

#[test]
fn a_function_with_its_parameters_and_what_it_returns() {
    check(&[
        (
            "export function find(id: string): string[] { return [id] }",
            "\
export find value find
find
  (id: string): Array<string>
",
        ),
        (
            "export async function find(id: string): Promise<string> { return id }",
            "\
export find value find
find
  (id: string): Promise<string>
",
        ),
        (
            "export function search(text: string, limit?: number, page: number = 1, ...tags: string[]): void {}",
            "\
export search value search
search
  (text: string, limit?: number, page?: number, ...tags: Array<string>): void
",
        ),
        // The names inside a pattern say nothing to a caller.
        (
            "export function save({ id }: Row, [first]: string[], ...[rest]: string[]): void {}
             type Row = { id: string };",
            "\
export save value save
Row
  id: string
save
  (value: Row, value: Array<string>, ...values: Array<string>): void
",
        ),
        (
            "export declare function outside(id: string): string;",
            "\
export outside value outside
outside
  (id: string): string
",
        ),
    ]);
}

#[test]
fn a_function_behind_a_const() {
    check(&[
        (
            "export const find = (id: string): string => id;",
            "\
export find value find
find
  (id: string): string
",
        ),
        (
            "export const find = async <T>(id: T): Promise<T> => id;",
            "\
export find value find
find
  <T>(id: 'T): Promise<'T>
",
        ),
        (
            "export const find = async function (id: string): Promise<void> {};",
            "\
export find value find
find
  (id: string): Promise<void>
",
        ),
        // The type behind the name counts, and not the function's own.
        (
            "export const find: (id: string, more?: boolean) => Promise<number> = async (it) => 1;",
            "\
export find value find
find
  (id: string, more?: boolean): Promise<number>
",
        ),
    ]);
}

#[test]
fn a_value_with_the_type_behind_its_name() {
    check(&[(
        "export const size: number = 5, names = [\"a\"];
         export let when: Date;
         export var old: unknown;",
        "\
export names value worked-out()
export old value unknown, can change
export size value number
export when value Date, can change
",
    )]);
}

/// "Its `export let` never narrows, since the file can assign it at any time" (Language specification → Expressions →
/// How long a narrowing lasts, rule 1). So it's noted for each way to export one.
#[test]
fn a_variable_that_its_file_can_assign_under_each_of_its_names() {
    check(&[
        (
            "let live: number;
             const fixed: number = 1;
             export { live, live as latest, fixed, fixed as first };",
            "\
export first value number
export fixed value number
export latest value number, can change
export live value number, can change
",
        ),
        (
            "export let run: (id: string) => void;
             export function stop(id: string): void {}",
            "\
export run value run, can change
export stop value stop
run
  (id: string): void
stop
  (id: string): void
",
        ),
    ]);
}

/// Only the forms without a body can be called, unless there's a single one.
#[test]
fn an_overloaded_function_with_each_way_to_call_it() {
    check(&[
        (
            "export function read(id: string): string;
             export function read(id: string, all: boolean): string[];
             export function read(id: string, all?: boolean): string | string[] { return id }",
            "\
export read value read
read
  (id: string): string
  (id: string, all: boolean): Array<string>
",
        ),
        (
            "export default function read(id: string): string;
             export default function read(id: number): number;
             export default function read(id: any): any { return id }",
            "\
export default value default
default
  (id: string): string
  (id: number): number
",
        ),
    ]);
}

#[test]
fn a_default_export_is_called_default() {
    check(&[
        (
            "export default async function find(id: string): Promise<void> {}",
            "\
export default value default
default
  (id: string): Promise<void>
",
        ),
        (
            "export default function (id: string): string { return id }",
            "\
export default value default
default
  (id: string): string
",
        ),
        (
            "export default (id: string): string => id;",
            "\
export default value default
default
  (id: string): string
",
        ),
        (
            "const find = (id: string): string => id;
             export default find;",
            "\
export default value find
find
  (id: string): string
",
        ),
        (
            "export default interface Row { id: string }",
            "\
export default type default
default
  id: string
",
        ),
        (
            "export default { id: \"a\" };",
            "export default value worked-out()\n",
        ),
    ]);
}

#[test]
fn an_export_under_another_name() {
    check(&[
        (
            "function find(id: string): string { return id }
             type Row = { id: string };
             export { find, find as search, find as default, type Row as Line };",
            "\
export Line type Row
export default value find
export find value find
export search value find
Row
  id: string
find
  (id: string): string
",
        ),
        // Without the list, nothing is exported.
        (
            "function find(id: string): string { return id }
             type Row = { id: string };
             export {};",
            "",
        ),
    ]);
}

/// A name can stand for a type and for a value. A function that shares its name with a type has one of its own.
#[test]
fn a_type_and_a_value_of_one_name() {
    check(&[(
        "export type User = { id: string };
         export function User(id: string): User { return { id } }
         export interface Limit { most: number }
         export const Limit: Limit = { most: 5 };",
        "\
export Limit type Limit value Limit
export User type User value `typeof User`
Limit
  most: number
User
  id: string
`typeof User`
  (id: string): User
",
    )]);
}

/// What an imported name is stands in the other file, so it may be a type there, a value or both.
#[test]
fn an_import_that_is_exported_again() {
    check(&[
        (
            "import type { Row } from \"./rows\";
             export type { Row };
             export type { Row as Line };",
            "\
export Line type \"./rows\".Row
export Row type \"./rows\".Row
",
        ),
        (
            "import postgres, { sql as query } from \"postgres\";
             export { postgres, query as default };",
            "\
export default type \"postgres\".sql value value of \"postgres\".sql
export postgres type \"postgres\".default value value of \"postgres\".default
",
        ),
    ]);
}

#[test]
fn the_exports_of_another_file_are_only_known_to_be_there() {
    check(&[
        ("export * from \"./all\";", "export … from\n"),
        ("export * as all from \"./all\";", "export … from\n"),
        (
            "export * from \"./all\";
             export const size: number = 5;",
            "\
export size value number
export … from
",
        ),
        // An import alone exports nothing.
        ("import { all } from \"./all\";\nimport \"./all\";", ""),
    ]);
}

/// "An export of something from elsewhere, `export { find } from \"./search\"` …, is what that binding file or package
/// exports, a type, a value or both" (Compiler → 11. Type checking → At a package's and a binding file's boundary). The
/// file has no others then.
#[test]
fn an_export_from_another_file_under_its_own_name_or_another() {
    check(&[
        (
            "export { find, Row as Line } from \"./rows\";
             export { default as Basket, default } from \"cart-kit\";
             export const size: number = 5;",
            "\
export Basket type \"cart-kit\".default value value of \"cart-kit\".default
export Line type \"./rows\".Row value value of \"./rows\".Row
export default type \"cart-kit\".default value value of \"cart-kit\".default
export find type \"./rows\".find value value of \"./rows\".find
export size value number
",
        ),
        // Only the type.
        (
            "export type { Row } from \"./rows\";
             export { type Line, find } from \"./rows\";",
            "\
export Line type \"./rows\".Line
export Row type \"./rows\".Row
export find type \"./rows\".find value value of \"./rows\".find
",
        ),
    ]);
}

/// The file has no such value when it runs. A name beside it in the same list keeps its own.
#[test]
fn an_export_of_a_type_alone_has_no_value() {
    check(&[
        // Nothing says how one is made then.
        (
            "class Shelf { size: number = 1 }
             export type { Shelf };",
            "\
export Shelf type Shelf
Shelf
  size: number
",
        ),
        (
            "class Shelf { size: number = 1 }
             export { type Shelf as Rack, Shelf };",
            "\
export Rack type Shelf
export Shelf type Shelf value `typeof Shelf`
Shelf
  size: number
`typeof Shelf`
  new (): Shelf
",
        ),
        // The import has said it already.
        (
            "import type { Row } from \"./rows\";
             import { type Line, find } from \"./rows\";
             import type Cart from \"./cart\";
             export { Row, Line, find, Cart };",
            "\
export Cart type \"./cart\".default
export Line type \"./rows\".Line
export Row type \"./rows\".Row
export find type \"./rows\".find value value of \"./rows\".find
",
        ),
        // Or the list does.
        (
            "import { Row, Line, find } from \"./rows\";
             export { Row, type Line };
             export type { find };",
            "\
export Line type \"./rows\".Line
export Row type \"./rows\".Row value value of \"./rows\".Row
export find type \"./rows\".find
",
        ),
    ]);
}

/// `@nothrow` counts for the function that its doc comment stands at, and for no other.
#[test]
fn a_function_that_is_marked_nothrow() {
    check(&[
        (
            "// Tidies up. @nothrow
             export function not(id: string): string { return id }
             /* @nothrow */
             export function neither(id: string): string { return id }
             /** Never throws: @nothrows */
             export function other(id: string): string { return id }",
            "\
export neither value neither
export not value not
export other value other
neither
  (id: string): string
not
  (id: string): string
other
  (id: string): string
",
        ),
        (
            "const one = 1; // the first
             /** @nothrow */ // it can't
             export function a(id: string): string { return id } // the end
             export const b = (id: string): string => id; // the end
             /**
              * Cuts it.
              *
              * @param id what it cuts
              * @nothrow
              */
             export const c = (id: string): string => id;
             /** @nothrow */
             export const d: (id: string) => string = c;
             /** @nothrow */
             function e(id: string): string { return id }
             export { e };
             type Cut = (id: string) => string;
             /** @nothrow */
             export const f: Cut = c;
             export const g: Cut = c;
             /** @nothrow */
             export default function (id: string): string { return id }",
            "\
export a value a
export b value b
export c value c
export d value d
export default value default
export e value e
export f value f
export g value g
a
  (id: string): string @nothrow
b
  (id: string): string
c
  (id: string): string @nothrow
d
  (id: string): string @nothrow
default
  (id: string): string @nothrow
e
  (id: string): string @nothrow
f
  (id: string): string @nothrow
g
  (id: string): string
",
        ),
        (
            "/** @nothrow */
             export function read(id: string): string;
             /** @nothrow */
             export function read(id: number): number;
             export function read(id: any): any { return id }",
            "\
export read value read
read
  (id: string): string @nothrow
  (id: number): number @nothrow
",
        ),
    ]);
}
