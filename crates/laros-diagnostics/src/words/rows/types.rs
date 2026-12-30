//! Types of other languages, where a type goes, and what TypeScript writes behind one (Language
//! specification → Declarations → Scope).
//!
//! React's are here by their own names, so whoever asks leaves out a `React.` before one. The row of
//! `React` answers for each of its types that has none.

use crate::words::Place::{BehindType, Type};
use crate::words::Topic::{
    self, Addresses, Components, Dates, Effects, Elements, Errors, Formatting, Functions, Json,
    Lambdas, Lists, Maps, Methods, Null, Numbers, Records, State, Texts, Types, Unions, Waiting,
};
use crate::words::WordRow;

use super::{DERIVED, DOM, FIELDS, KEYS, LONG_ID, NOT_NEEDED, ON_CHANGE, REMEMBER, UNION, WHOLE};

const ONE_NUMBER: &str = "Laros has just one type for numbers, so there's no `«word»`";
const NO_TYPE: &str = "Laros doesn't have a type `«word»`";
const NEEDS_DOM: &str = "`«word»` needs a `dom.` in front";
const NO_TYPES_OF_REACT: &str = "You don't need React's types in Laros";

/// Whether `word` is a number's type by its size, as Rust, Go and C# have them: `i32`, `float64`.
fn is_sized_number(word: &str) -> bool {
    let letters = word.trim_end_matches(|c: char| c.is_ascii_digit());
    let size = &word[letters.len()..];
    matches!(size, "8" | "16" | "32" | "64" | "128")
        && matches!(letters, "f" | "float" | "i" | "int" | "u" | "uint")
}

/// Whether `word` is the browser's type of an element: `HTMLDivElement`.
fn is_element(word: &str) -> bool {
    word.bytes().all(|byte| byte.is_ascii_alphanumeric())
        && (word.starts_with("HTML") || word.starts_with("SVG"))
        && word.ends_with("Element")
}

/// `ButtonHTMLAttributes`, `AnchorHTMLAttributes`.
fn are_attributes(word: &str) -> bool {
    word.ends_with("HTMLAttributes")
}

/// `MouseEventHandler`, `ChangeEventHandler`. A `saveEventHandler` is a function of the program's own.
fn is_handler(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase()) && word.ends_with("EventHandler")
}

const fn ty(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Type, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    ty(&[
        "Double", "Float", "Int", "Integer", "Long", "Number", "double", "float", "i32", "int",
        "integer", "isize", "long", "num", "short", "uint", "usize",
    ], ONE_NUMBER, Types, &["Write `number` instead."]).and_each(is_sized_number).swap("number"),
    ty(&["decimal"], ONE_NUMBER, Numbers, &[
        "For money, use `Money`, for example: `Money<Inr> price`. It's always exact.",
        "For anything else, write `number` instead.",
    ]).swap("number").for_line(1),
    // No quick fix: a `byte[]` would become a list of numbers.
    ty(&["byte"], ONE_NUMBER, Types, &[
        "For raw data, like a file, use `Bytes`, for example: `Bytes picture`.",
        "For a small number, write `number` instead.",
    ]),
    ty(&["Char", "String", "char", "str"], NO_TYPE, Types, &[
        "Write `string` instead.",
    ]).swap("string"),
    ty(&["Boolean", "bool"], NO_TYPE, Types, &["Write `boolean` instead."]).swap("boolean"),
    ty(&["Array", "ArrayList", "ReadonlyArray", "Vec"], NO_TYPE, Lists, &[
        "Write `List` instead.",
    ]).swap("List"),
    ty(&["HashSet"], NO_TYPE, Lists, &["Write `Set` instead."]).swap("Set"),
    ty(&["Dict", "Dictionary", "HashMap", "Record"], NO_TYPE, Maps, &[
        "To look values up by a key, write `Map` instead.",
        "If you already know all the keys, make a record with a field for each, for example: `record User { string name }`.",
    ]).swap("Map"),
    ty(&["any", "unknown"], "Laros doesn't have a type for just anything", Types, &[
        "Write the type that the value really has.",
        "To allow a few different types, make a `union` of them, for example: `union Value = string | number`.",
        "If it's JSON and could be anything, use `Json`, for example: `Json answer`.",
        "To write a function that works with every type, put a `T` after its name, for example: `function T? first<T>(List<T> items) { … }`.",
    ]),
    ty(&["Object", "object"], NO_TYPE, Records, &[
        "If you know its fields, make a record with them, for example: `record User { string name }`.",
        "If you don't know the names in it yet, use a map, for example: `Map<string, number> prices`.",
    ]),
    ty(&["Omit", "Partial", "Pick"], "Laros can't make a type out of another one", Records, &[
        "Make a record with just the fields you need, for example: `record UserName { string name }`.",
        "If a field may be missing, put a `?` after its type, for example: `record UserChange { string? name }`.",
    ]),
    ty(&["Readonly"], NOT_NEEDED, Types, &[
        "Take it out, and keep only the type inside it. A value can't change anyway, unless you put `mut` in front of it.",
    ]),
    ty(&["None", "Option", "Optional", "nil", "undefined"], NO_TYPE, Null, &[
        "If the value can be empty, put a `?` after its type, for example: `string?`.",
        "If a function gives nothing back, write `void`, for example: `function void save() { … }`.",
    ]),
    ty(&["Self"], "`Self` only works inside an `interface`", Methods, &[
        "Write the name of the type itself.",
    ]),
    // JavaScript's globals. Their rows for a value say what to call, which is no type.
    ty(&["Date", "DateTime"], NO_TYPE, Dates, &[
        "For a moment, use `Instant`, for example: `Instant createdAt`.",
        "For a day, use `PlainDate`, for example: `PlainDate birthday`.",
        "For a time on the clock, use `PlainTime`, for example: `PlainTime opensAt`.",
    ]),
    ty(&["TimeSpan"], NO_TYPE, Dates, &["Write `Duration` instead."]).swap("Duration"),
    ty(&["Guid"], NO_TYPE, Texts, &[
        "For an id that nothing else has, use a `string`, and make it with `random.uuid()`.",
    ]),
    ty(&["Error"], NO_TYPE, Errors, &[
        "Make a `union` of the things that can go wrong, for example: `union LoadError = NotFound | Offline`.",
        "For an error from a package or the browser, use `JsError`, for example: `Result<string, JsError>`.",
    ]),
    ty(&["Function"], NO_TYPE, Lambdas, &[
        "Write what goes in, an arrow and what comes out, for example: `(number) => string`.",
    ]),
    ty(&["Intl"], NO_TYPE, Formatting, &[
        "Call `format` right where you show the text, for example: `format.money(total)`. There's nothing to keep in a variable.",
    ]),
    ty(&["JSON"], NO_TYPE, Json, &["Write `Json` instead."]).swap("Json"),
    ty(&["JsonError", "SyntaxError"], NO_TYPE, Json, &[
        "Write `DecodeError` instead. That's what `json.parse` gives when a text doesn't fit.",
    ]).swap("DecodeError"),
    ty(&["Promise"], NOT_NEEDED, Waiting, &[
        "In server code, write only the type inside it. Laros waits for the result by itself.",
        "In a component, use `Async` for something that's still loading, for example: `Async<string> name = loadName()`.",
    ]),
    ty(&["RegExp"], NO_TYPE, Texts, &["Write `Regex` instead."]).swap("Regex"),
    ty(&["TextDecoder", "TextEncoder"], NO_TYPE, Texts, &[
        "To turn text into bytes, call `Bytes.from` right where you need them, for example: `Bytes.from(text)`.",
        "To turn bytes into text, call `string.from`, for example: `string.from(bytes)`.",
    ]),
    ty(&["URL"], NO_TYPE, Addresses, &["Write `Url` instead."]).swap("Url"),
    ty(&["URLSearchParams"], NO_TYPE, Addresses, &[
        "Use the whole address, for example: `Url url`. You can ask it for `url.query`.",
    ]),
    ty(&["BigInt", "bigint"], NO_TYPE, Numbers, &[
        "For money, use `Money`. It's always exact, for example: `Money<Inr> price`.",
        WHOLE,
        LONG_ID,
    ]),
    ty(&["Symbol"], NO_TYPE, Unions, &[
        UNION,
        "For an id that nothing else has, use a `string`, and make it with `random.id()`.",
    ]),
    ty(&["WeakMap"], NO_TYPE, Maps, &[
        "Use a normal map, for example: `Map<string, number> seen`. When you don't need an entry any more, take it out with `remove`.",
    ]),
    ty(&["WeakRef"], NOT_NEEDED, State, &[
        "Take it out, and keep only the type inside it. Laros frees a value as soon as nothing uses it any more.",
    ]),
    ty(&["Proxy"], NO_TYPE, Effects, &[
        ON_CHANGE,
        DERIVED,
    ]),
    ty(&["Reflect"], NO_TYPE, Records, &[
        KEYS,
        FIELDS,
    ]),
    // The browser's. An `Event` or a `File` may well be the program's own.
    ty(&["CanvasRenderingContext2D", "HTMLDivElement"], NEEDS_DOM, Elements, &[
        DOM,
    ]).and_each(is_element).swap("dom.«word»"),
    // React wraps the browser's events under the same names, with an element as a type argument that
    // goes too.
    ty(&[
        "AnimationEvent", "BeforeUnloadEvent", "ClipboardEvent", "CompositionEvent", "DragEvent",
        "FocusEvent", "InputEvent", "KeyboardEvent", "MouseEvent", "PointerEvent", "SubmitEvent",
        "ToggleEvent", "TouchEvent", "TransitionEvent", "UIEvent", "WheelEvent",
    ], NEEDS_DOM, Elements, &[DOM]).swap("dom.«word»"),
    ty(&["FormEvent"], NO_TYPE, Elements, &[
        "For the event when a form is sent, write `dom.SubmitEvent` instead.",
        "For the event when someone types, write `dom.InputEvent` instead.",
    ]).swap("dom.SubmitEvent"),
    ty(&["ChangeEvent", "SyntheticEvent"], NO_TYPE, Elements, &[
        "Write `dom.Event` instead.",
        "If you only want what someone typed, you don't need the event. Use `field`, for example: `<input field=@{title} aria-label=\"Title\" />`.",
    ]),
    // React's.
    ty(&[
        "JSX.Element", "ReactChild", "ReactElement", "ReactNode", "ReactPortal",
    ], NO_TYPE, Components, &["Write `Markup` instead."]).swap("Markup"),
    ty(&["FC", "FunctionComponent", "React.Component", "VFC"], NO_TYPES_OF_REACT, Components, &[
        "Write the component with its parameters, for example: `component Card(string title) { … }`.",
    ]),
    ty(&["PropsWithChildren"], NO_TYPES_OF_REACT, Components, &[
        "Give the component a parameter for what goes inside it, for example: `component Card(Markup children) { … }`.",
    ]),
    ty(&["ForwardedRef", "MutableRefObject", "RefObject"], NO_TYPES_OF_REACT, Elements, &[
        "To hold an element of the page, use `ref` with the element's type, for example: `ref dom.HTMLInputElement box`.",
        REMEMBER,
    ]),
    ty(&["Dispatch", "SetStateAction"], NO_TYPES_OF_REACT, Functions, &[
        "Write what the function takes, an arrow and what it gives back, for example: `(number) => void`.",
    ]).and_each(is_handler),
    ty(&[
        "CSSProperties", "ComponentProps", "ComponentPropsWithRef", "ComponentPropsWithoutRef",
        "ComponentType", "HTMLAttributes", "JSXElementConstructor", "React",
    ], NO_TYPES_OF_REACT, Components, &[
        "Give the component a parameter for each thing it needs, for example: `component Card(string title) { … }`.",
    ]).and_each(are_attributes),
    // Signs. The quick fixes are for a type that's one name.
    WordRow::new(&["[]"], BehindType, "Laros doesn't write a list's type with `[]`", Lists, &[
        "Write `List` with the type of its items, for example: `List<string>`.",
    ]).own_fix(),
    WordRow::new(&["| null", "| undefined"], BehindType, NOT_NEEDED, Null, &[
        "Put a `?` after the type instead, for example: `string?`.",
    ]).own_fix(),
    WordRow::new(&["|"], BehindType, "You can't join types with a `|` here", Unions, &[
        "For one of a few choices, make a `union` first, for example: `union Theme = Light | Dark`. Then write its name here.",
        "For one of a few types, make a `union` of them first, for example: `union Value = string | number`.",
    ]),
];
