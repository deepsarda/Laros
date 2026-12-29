//! The rows of the table, one file for each group of places. A sentence that several rows share has a
//! name, and stands here when they're in several files.

mod attributes;
mod declarations;
mod imports;
mod javascript;
mod markup;
mod names;
mod react;
mod signs;
mod statements;
mod types;

use super::WordRow;

const LACKS: &str = "Laros doesn't have `«word»`";
const NOT_NEEDED: &str = "You don't need `«word»` in Laros";
const COUNT: &str =
    "To count, use `List.range`, for example: `List.range(0, 10)`. That gives you 0 to 9.";
const ITEMS: &str = "To turn a set into a list, ask it for its `items`, for example: `tags.items`.";
const HAND_ON: &str = "In a component, hand it on with `raise` in the `match`, for example: `Failed(error) => raise error`.";
const TRUNC: &str =
    "To drop what's after the decimal point, use `math.trunc`, for example: `math.trunc(3.7)`.";
const COPY: &str = "To copy a record and change some of its fields, use `with`, for example: `todo.with(done: true)`.";
const FIELDS: &str = "For a record, write out the fields you need, for example: `[todo.title, todo.note]`. It can't list them itself.";
const KEYS: &str = "For a map, ask the map itself, for example: `prices.keys`.";
const PRINT: &str = "To print something, use `log.info`, for example: `log.info(\"saved\")`. To print a value, give it a name after the text, for example: `log.info(\"count\", count: count)`.";
const ELEMENT: &str = "To get hold of an element on the page, use `ref` with the element's type, for example: `ref dom.HTMLInputElement box`.";
const DOM: &str =
    "Write `dom.«word»` instead. Everything that only a browser has starts with `dom.`.";
const WHOLE: &str = "For other whole numbers, use `number`. It's exact for up to 15 digits.";
const LONG_ID: &str =
    "For something longer that you never calculate with, like an id, use a `string`.";
const ON_CHANGE: &str = "To do something when a value changes, use an `effect`, for example: `effect { … }`. It runs again whenever something it uses changes.";
const DERIVED: &str = "To work a value out from others, use `derived`, for example: `derived number total = price * count`. It's always up to date.";
const UNION: &str =
    "For a value that's one of a few, make a `union`, for example: `union Theme = Light | Dark`.";
const RETURN: &str = "To leave a function early, use `return`.";
const EFFECT: &str = "To run code when the component is on the page, use an `effect`, for example: `effect { … }`. It runs again whenever something it uses changes.";
const MOUNT: &str = "To make something once, like a chart, and keep it, use `mount`, for example: `mount Chart chart = Chart(canvas, options)`.";
const DERIVE: &str = "Put `derived` in front of the value, for example: `derived number total = price * count`. It's always up to date.";
const MUT: &str = "Make a normal variable and put `mut` in front, for example: `mut number count = 0`. When you change it, the page updates by itself.";
const REMEMBER: &str = "To remember a value, make a normal variable with `mut` in front, for example: `mut number count = 0`.";
const ARROW: &str =
    "Write the parameters, an arrow and the result, for example: `(number v) => v + 1`.";
const NOT: &str =
    "Put a `!` in front and the whole test in parentheses, for example: `if (!(a == b)) { … }`.";
const IS: &str = "Check the type with `is`, for example: `value is string`.";
const NO_VALUE: &str =
    "To check if there's a value at all, use `== null`, for example: `name == null`.";
const IN_BROWSER: &str =
    "To run code only in the browser, put it in an `effect`, for example: `effect { … }`.";
const ELSE_IF: &str = "Write `else if` instead.";
const WAITS: &str = "Take it out. A function that waits for something doesn't need a word for it.";
const TEST: &str =
    "Put the code in a `test` and give it a name, for example: `test \"adds two numbers\" { … }`.";
const PLAIN_TEXT: &str =
    "Take it out, and put an `@` before each `{`, for example: `\"hi @{name}\"`.";
const REGEX: &str = "Use `regex` with the pattern in quotes, for example: `regex(\"[0-9]+\")`. The pattern has to be written out, so it can't come from a variable. To ignore uppercase and lowercase, add `ignoreCase: true`.";
const UNSAFE: &str = "If you made the HTML yourself, say so, for example: `@{html.unsafe(text, \"made by our own build\")}`.";

/// Every row. A word stands once in a place.
pub(super) const GROUPS: &[&[WordRow]] = &[
    javascript::ROWS,
    react::ROWS,
    names::ROWS,
    types::ROWS,
    statements::ROWS,
    declarations::ROWS,
    signs::ROWS,
    imports::ROWS,
    markup::ROWS,
    attributes::ROWS,
];
