//! Words that start a declaration in another language, or stand before one (Language specification →
//! Declarations).
//!
//! No row says to write `export`: only server, client and worker files take one.

use crate::words::Place::Declaration;
use crate::words::Topic::{
    Functions, Http, Methods, OtherLanguages, Records, Sharing, Tests, Types, Unions, Values,
    Waiting,
};
use crate::words::{ReadAs, WordRow};

use super::{LACKS, NOT_NEEDED, TEST, WAITS};

const INTERFACE: &str =
    "To say what several types can do, make an `interface`, for example: `interface Shape { … }`.";
const MOST_FILES: &str = "In most files, take it out. Everything in them is shared already.";
const SERVER_FILES: &str = "In a server, client or worker file, write `export` instead, for example: `export function void save() { … }`.";

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    WordRow::new(&["def", "fn", "fun", "func"], Declaration, "Laros writes `function`, not `«word»`", Functions, &[
        "Write `function`, then what it gives back, its name and its parameters, for example: `function number total(number price) { … }`. If it gives nothing back, write `void`.",
    ]).reads(ReadAs::Declaration),
    WordRow::new(&["abstract class", "class", "data class"], Declaration, LACKS, Records, &[
        "To keep data together, make a `record`, for example: `record User { string name }`.",
        "To give a record functions of its own, add an `impl`, for example: `impl User { … }`.",
        "To share data between components, make a `store`, for example: `store Cart { … }`.",
        "To show something on the page, make a `component`, for example: `component Card(string title) { … }`.",
        INTERFACE,
    ]).reads(ReadAs::Declaration),
    // The fields have their types behind them, so the word alone isn't enough.
    WordRow::new(&["struct"], Declaration, "Laros calls this a `record`, not a `struct`", Records, &[
        "Put the type of each field in front of its name, for example: `record User { string name }`.",
    ]).reads(ReadAs::Declaration),
    WordRow::new(&["enum"], Declaration, "Laros calls this a `union`, not an `enum`", Unions, &[
        "List the choices with a `|` between them, for example: `union Color = Red | Green`.",
    ]).reads(ReadAs::Declaration),
    WordRow::new(&["type"], Declaration, LACKS, Types, &[
        "For something with fields, use `record`, for example: `record User { string name }`.",
        "For what a component needs, write it as the component's parameters, for example: `component Card(string title) { … }`.",
        "For one of a few choices, use `union`, for example: `union Color = Red | Green`.",
        "For an id or something like it that shouldn't get mixed up with others, use `newtype`, for example: `newtype UserId(string)`.",
        "For a function, write its type right where you need it, for example: `(number) => string`.",
    ]).reads(ReadAs::Declaration),
    WordRow::new(&["protocol", "trait"], Declaration, "Laros calls this an `interface`, not a `«word»`", Methods, &[
        "Write `interface` instead.",
    ]).reads(ReadAs::Declaration),
    WordRow::new(&["mod", "module", "namespace"], Declaration, NOT_NEEDED, Sharing, &[
        "Put the code in a file of its own. Other files then import what they need from it, for example: `import { todos } from \"./todos\"`.",
        "If the code is in a file of its own already, just take this line out.",
    ]).reads(ReadAs::Declaration),
    WordRow::new(&["export * from", "export { … }"], Declaration, "You don't need a list of what a file shares", Sharing, &[
        "To pass on something from another file, take it out. Other files import it right from the file it's in, for example: `import { todos } from \"./todos\"`.",
        MOST_FILES,
        "In a server, client or worker file, put `export` in front of each function instead, for example: `export function void save() { … }`.",
    ]).reads(ReadAs::Declaration),
    // No quick fix here and at `pub`: the parser can't see what kind of file this is.
    WordRow::new(&["default", "export default"], Declaration, NOT_NEEDED, Sharing, &[
        "In most files, take it out. Other files import this by its name.",
        SERVER_FILES,
        "If only a name comes after it, take out the whole line.",
    ]),
    WordRow::new(&["pub", "public"], Declaration, NOT_NEEDED, Sharing, &[
        MOST_FILES,
        SERVER_FILES,
        "To let the browser call a function in a server file, write `@public expose` instead, for example: `@public expose function void save() { … }`.",
    ]),
    WordRow::new(&["private", "protected"], Declaration, LACKS, Sharing, &[
        "Take it out. In most files, nothing can be hidden. In a server, client or worker file, a function is private as long as it has no `export` or `expose` in front.",
    ]).swap(""),
    WordRow::new(&["async"], Declaration, NOT_NEEDED, Waiting, &[WAITS]).swap(""),
    WordRow::new(&["static"], Declaration, LACKS, Methods, &[
        "Write it outside of the type, as a normal function or value.",
        "If it's outside of a type already, just take the word out.",
    ]),
    // Before a field too, which never takes a `mut`.
    WordRow::new(&["readonly"], Declaration, NOT_NEEDED, Values, &[
        "Take it out. Nothing can change anyway, unless the variable that holds it has `mut` in front.",
    ]).swap(""),
    WordRow::new(&["abstract"], Declaration, LACKS, Methods, &[
        INTERFACE,
        "If the function has a body, just take the word out.",
    ]),
    WordRow::new(&["declare", "extern"], Declaration, LACKS, Sharing, &[
        "To use something from an npm package, just import it, for example: `import { nanoid } from \"nanoid\"`.",
        "If the types of a package aren't enough, write a TypeScript file in the folder `bindings/`, and import it from there.",
    ]),
    WordRow::new(&[
        "case", "data", "inline", "inner", "internal", "open", "override", "partial", "sealed",
        "suspend", "unsafe", "value", "virtual",
    ], Declaration, LACKS, OtherLanguages, &["Take it out."]).swap(""),
    WordRow::new(&["#[derive(…)]"], Declaration, "You don't need `#[…]` in Laros", Records, &[
        "Take it out. You can compare, copy and print a record without it.",
    ]).swap(""),
    WordRow::new(&["#[test]"], Declaration, "Laros doesn't have `#[test]`", Tests, &[TEST]),
    // The name of a function in a `route.server.lr`, as Next.js has it.
    WordRow::new(&["DELETE", "GET", "PATCH", "POST", "PUT"], Declaration, "The name `«word»` doesn't make a function answer requests", Http, &[
        "Put `@get`, `@post`, `@put`, `@patch` or `@delete` in front, and give it a name of its own, for example: `@public @get function Response health(Request request) { … }`.",
    ]),
];
