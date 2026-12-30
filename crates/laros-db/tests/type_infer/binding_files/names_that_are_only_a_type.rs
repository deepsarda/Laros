//! `Address()`: a type that nothing provides is no value, and "so is the name of an interface or an alias from a package
//! or a binding file" (Language specification → Expressions → Type names as values). What a type is that a package
//! exports without a value is in `packages/names_that_are_only_a_type`.

use laros_diagnostics::messages::{T010, T014};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::LIB;

const LINES: (&str, &str) = (
    "bindings/lines.ts",
    "\
export class Line { size: number = 1; }
export class Board { size: number = 1; }
export class Row { size: number = 1; }
export interface Place { size: number }
export type Maybe<T> = T | null;
",
);

/// `Shelf`, `Rack`, `Line` and `Board` are classes that it exports as types only.
const SHELVES: (&str, &str) = (
    "bindings/shelves.ts",
    "\
import type { Line } from \"./lines\";
import { Board, Place } from \"./lines\";
class Shelf { size: number = 1; static made(): Shelf { return new Shelf(); } }
class Rack { size: number = 1; }
export type { Shelf, Board };
export { type Rack, Line };
export { Place };
export { Place as Spot, type Row, Maybe as Perhaps } from \"./lines\";
export interface Address { city: string }
export default interface Label { text: string }
export type Addresses = Address[];
export type Id = string;
export type Either<A, B> = A | B;
export type Status = \"open\" | \"closed\";

export class SlugTaken extends Error {
  constructor(readonly slug: string) { super(slug); }
  static of(slug: string): SlugTaken { return new SlugTaken(slug); }
}
export interface Theme { name: string }
export const Theme: Theme = { name: \"dark\" };
export enum Kind { Book }
export namespace Names { export const first: string = \"a\"; }
export function put(it: Address): void {}
export function count(names: unknown): number { return 1; }
",
);

/// A row is a whole function `show` of an ordinary file.
const ON_SHELVES: InProject<'static> = InProject {
    path: "lib/on_shelves.lr",
    before: "\
import Label from \"~/bindings/shelves.ts\"
import { Shelf, Board, Rack, Line, Place, Spot, Row } from \"~/bindings/shelves.ts\"
import { Address, Addresses, Id, Status, Address as Home, Either, Perhaps } from \"~/bindings/shelves.ts\"
import { SlugTaken, Theme, Kind, Names, put, count } from \"~/bindings/shelves.ts\"
import * as shelves from \"~/bindings/shelves.ts\"",
    beside: &[SHELVES, LINES],
    ..LIB
};

fn is_a_type(name: &str) -> Says {
    T010::TypeForAValue { name }.into()
}

/// An interface, an alias, and a class that the file exports as a type or that it imported as one. The error has the
/// name that the Laros file writes.
#[test]
fn a_name_that_a_binding_file_exports_as_a_type_only_is_no_value() {
    let names = [
        "Address",
        "Label",
        "Home",
        "Addresses",
        "Id",
        "Status",
        "Shelf",
        "Board",
        "Rack",
        "Line",
        "Place",
        "Spot",
        "Row",
    ];
    let rows = names.map(|name| {
        [
            format!("function {name} show({name} it) {{ return «{name}» }}"),
            format!("function {name} show({name} it) {{ return it }}"),
        ]
    });
    let rows = names.iter().zip(&rows);
    let rows = rows.map(|(name, [wrong, right])| (&**wrong, is_a_type(name), &**right));
    ON_SHELVES.assert_mistakes(rows.collect());
}

#[test]
fn a_types_name_has_one_error_in_each_place_where_a_value_goes() {
    ON_SHELVES.assert_mistakes(vec![
        (
            "function Result<Shelf, JsError> show() { return «Shelf»() }",
            is_a_type("Shelf"),
            "function Result<SlugTaken, JsError> show() { return SlugTaken(\"a\") }",
        ),
        (
            "function Result<number, JsError> show() { return Ok((«Shelf»()?).size) }",
            is_a_type("Shelf"),
            "function Result<string, JsError> show() { return Ok((SlugTaken(\"a\")?).slug) }",
        ),
        (
            "function Result<Shelf, JsError> show() { return «Shelf».made() }",
            is_a_type("Shelf"),
            "function Result<SlugTaken, JsError> show() { return SlugTaken.of(\"a\") }",
        ),
        (
            "function string show(Address it) { return «Address».city }",
            is_a_type("Address"),
            "function string show(Address it) { return it.city }",
        ),
        (
            "function string? show(Address? it) { return «Address»?.city }",
            is_a_type("Address"),
            "function string? show(Address? it) { return it?.city }",
        ),
        (
            "function Address show() { return «Address» }",
            is_a_type("Address"),
            "function Address show() { return Address { city: \"Pune\" } }",
        ),
        (
            "function Result<void, JsError> show() { return put(«Address») }",
            is_a_type("Address"),
            "function Result<void, JsError> show() { return put(Address { city: \"Pune\" }) }",
        ),
        (
            "function List<Address> show(Address it) { return [it, «Address»] }",
            is_a_type("Address"),
            "function List<Address> show(Address it) { return [it] }",
        ),
        (
            "function void show(Either<string, number> it) { log.info(\"Seen\", it: «Either») }",
            is_a_type("Either"),
            "function void show(Either<string, number> it) { log.info(\"Seen\", it: it) }",
        ),
        // One of another file.
        (
            "function void show(Perhaps<string> it) { log.info(\"Seen\", it: «Perhaps») }",
            is_a_type("Perhaps"),
            "function void show(Perhaps<string> it) { log.info(\"Seen\", it: it) }",
        ),
        (
            "function string show(Id it) { return \"@{«Id»}\" }",
            is_a_type("Id"),
            "function string show(Id it) { return \"@{it}\" }",
        ),
        (
            "function boolean show(Status it) { return it == «Status» }",
            is_a_type("Status"),
            "function boolean show(Status it) { return it == Status.Open }",
        ),
        (
            "function string show(Status it) { if («Status») { return \"open\" }\n return \"\" }",
            is_a_type("Status"),
            "function string show(Status it) { if (it == Status.Open) { return \"open\" }\n return \"\" }",
        ),
        (
            "function number show(Status it) { return match («Status») { Open => 1; Closed => 2; Unlisted => 3 } }",
            is_a_type("Status"),
            "function number show(Status it) { return match (it) { Open => 1; Closed => 2; Unlisted => 3 } }",
        ),
    ]);
}

/// A case that the type doesn't have, and a name of the whole file that's only a type.
#[test]
fn a_wrong_name_behind_a_dot_is_the_only_error() {
    let no_member = |name| {
        let ty = "bindings/shelves.ts";
        T014::NoSuchMember { ty, name }.into()
    };
    ON_SHELVES.assert_mistakes(vec![
        (
            "function Status show() { return «Status.Nope» }",
            T014::NoSuchCase {
                r#type: "\"open\" | \"closed\"",
                name: "Nope",
                cases: "`Open`, `Closed` and `Unlisted`",
            }
            .into(),
            "function Status show() { return Status.Open }",
        ),
        (
            "function Result<shelves.Shelf, JsError> show() { return «shelves.Shelf»() }",
            no_member("Shelf"),
            "function Result<shelves.SlugTaken, JsError> show() { return shelves.SlugTaken(\"a\") }",
        ),
        (
            "function shelves.Address show(shelves.Address it) { return «shelves.Address» }",
            no_member("Address"),
            "function shelves.Address show(shelves.Address it) { return it }",
        ),
    ]);
}

#[test]
fn a_name_with_a_value_and_a_type_in_its_own_place_are_right() {
    ON_SHELVES.assert_types(&[
        (
            "function string show() { return Theme.name }",
            &["Theme: Theme", "Theme.name: string"],
        ),
        (
            "function string show(Theme it) { return it.name }",
            &["it: Theme", "it.name: string"],
        ),
    ]);
    ON_SHELVES.assert_right(&[
        // A class that's only a type can still be asked for.
        "function boolean show(JsError e) { return e.thrown is Shelf }",
        "function boolean show(JsError e) { return e.thrown is SlugTaken }",
        "function string show(JsError e) { return match (e.thrown) { SlugTaken taken => taken.slug; _ => \"\" } }",
        "function number show(JsError e) { return match (e.thrown) { Shelf shelf => shelf.size; _ => 0 } }",
        "function boolean show(Status it) { return it is Status.Open }",
        "function number show(Status it) { return match (it) { Status.Open => 1; Status.Closed => 2; Status.Unlisted => 3 } }",
        "function Map<Status, number> show() { return { (Status.Open): 1 } }",
        "function List<shelves.Address> show(shelves.Address it, shelves.Shelf shelf) { return [it] }",
        // An enum and a namespace are values as well.
        "function void show(Kind it) { log.info(\"Seen\", it: it, book: Kind.Book, first: Names.first) }",
        "function Result<number, JsError> show() { return count(Kind) }",
        "function Result<number, JsError> show() { return count(Names) }",
    ]);
}
