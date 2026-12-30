//! Two files have an `Item` of their own, so `Item | Extra` is written alike in both and is two unions. A `match` on
//! either reads the types of its own file (Compiler → Type checking → At a package's and a binding file's boundary).

use laros_diagnostics::messages::T014;

use crate::rows_in_a_project::InProject;

use super::LIB;

const SHELVES: InProject<'static> = InProject {
    before: "\
import { Mine, Theirs, Item, Extra } from \"~/bindings/shelf.ts\"
import { Item as Book, Shelf } from \"~/bindings/books.ts\"",
    beside: &[
        (
            "bindings/shelf.ts",
            "\
import type { Item as Book } from \"./books\";
export interface Item { name: string }
export interface Extra { size: number }
export type Mine = Item | Extra;
export type Theirs = Book | Extra;
",
        ),
        (
            "bindings/books.ts",
            "\
import type { Extra } from \"./shelf\";
export interface Item { title: string }
export type Shelf = Item | Extra;
",
        ),
    ],
    ..LIB
};

#[test]
fn each_of_two_unions_with_an_item_of_its_own_file_keeps_its_types() {
    let right = "function string show(Mine mine) { return match (mine) { Item item => item.name
           Extra extra => \"@{extra.size}\" } }";
    SHELVES.assert_right(&[
        right,
        "function string show(Theirs theirs) { return match (theirs) { Book book => book.title
           Extra extra => \"@{extra.size}\" } }",
        "function string show(Shelf shelf) { return match (shelf) { Book book => book.title
           Extra extra => \"@{extra.size}\" } }",
        "function Shelf show(Theirs theirs) { return theirs }",
    ]);
    SHELVES.assert_mistakes(vec![(
        "function string show(Mine mine) { return match (mine) { Item item => «item.title»
           Extra extra => \"@{extra.size}\" } }",
        T014::NoSuchMember {
            ty: "Item",
            name: "title",
        }
        .into(),
        right,
    )]);
}
