//! The names other languages have for types that Laros calls something else.

use crate::replaced_globals::{Replacement, replaced_js_global};

/// What Laros calls the type another language calls `word`.
pub(crate) fn laros_name_of(word: &str) -> Option<&'static str> {
    match word {
        "int" | "integer" | "float" | "double" | "long" | "short" | "decimal" | "num" => {
            Some("number")
        }
        "str" | "char" => Some("string"),
        "bool" => Some("boolean"),
        _ if is_sized_number(word) => Some("number"),
        _ => None,
    }
}

/// Whether `word` is a number's type by its size, as Rust, Go and C# have them: `i32`, `uint`,
/// `float64`.
fn is_sized_number(word: &str) -> bool {
    let letters = word.trim_end_matches(|c: char| c.is_ascii_digit());
    let size = &word[letters.len()..];
    match size {
        "" => matches!(letters, "byte" | "isize" | "uint" | "usize"),
        "8" | "16" | "32" | "64" | "128" => {
            matches!(letters, "f" | "float" | "i" | "int" | "u" | "uint")
        }
        _ => false,
    }
}

/// Whether `word` is what another language has for `function`: Rust, Go and Swift, Kotlin, or Python.
pub(crate) fn is_foreign_function_word(word: &str) -> bool {
    matches!(word, "fn" | "func" | "fun" | "def")
}

/// Whether `word` is one that other languages write before the word that declares a type:
/// `abstract class`, `data class`, `pub struct`.
pub(crate) fn is_word_before_a_types(word: &str) -> bool {
    matches!(
        word,
        "abstract"
            | "case"
            | "const"
            | "data"
            | "declare"
            | "final"
            | "inline"
            | "inner"
            | "internal"
            | "open"
            | "partial"
            | "private"
            | "protected"
            | "pub"
            | "public"
            | "sealed"
            | "static"
            | "value"
    )
}

/// Whether `word` is one that other languages write before a declaration, a function's or any other:
/// `private static`, `async`, `override`.
pub(crate) fn is_word_before_a_declaration(word: &str) -> bool {
    is_word_before_a_types(word)
        || matches!(
            word,
            "async"
                | "default"
                | "extern"
                | "override"
                | "readonly"
                | "suspend"
                | "unsafe"
                | "virtual"
        )
}

/// Whether `word` is what JavaScript, or Go, Swift, Ruby and Lua, have for no value: `null`.
pub(crate) fn is_foreign_null(word: &str) -> bool {
    matches!(word, "undefined" | "nil")
}

/// Whether `word` is the browser's type of an element, like `HTMLDivElement`.
pub(crate) fn is_element(word: &str) -> bool {
    word.bytes().all(|byte| byte.is_ascii_alphanumeric())
        && (word.starts_with("HTML") || word.starts_with("SVG"))
        && word.ends_with("Element")
}

/// Whether `word` is a type of any value elsewhere, which Laros has none of.
pub(super) fn holds_anything(word: &str) -> bool {
    matches!(word, "any" | "unknown" | "object" | "Object")
}

/// What Laros has for a type, by the name another language has for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeInLaros {
    /// The type `name`, which takes so many type arguments: the ones written.
    Named {
        name: &'static str,
        args: usize,
        /// Whether the other language's type is meant whatever follows the word. A program may well
        /// call a type of its own `Record` or `Vec`, and miss only its import. So such a word is the
        /// other language's only with as many type arguments as that takes.
        is_nobodys_own: bool,
    },
    /// The type of the same name in `dom`: `dom.HTMLDivElement`.
    OfDom,
    /// Its own type argument: `Readonly<T>` is `T`.
    ItsArgument,
    /// None: it makes a type out of another one, as `Partial<T>` does.
    MadeOfAnother,
    /// None: it's the type of any value.
    AnyValue,
    /// A JavaScript global that Laros replaces: `instead` is what a use of it is told, and `ty` the
    /// type that's meant, where there is one.
    Global {
        instead: Replacement,
        ty: Option<&'static str>,
    },
    /// None: it's one of React's, and its name doesn't tell which type is meant.
    OfReact,
}

impl TypeInLaros {
    /// The type `name`, whatever type arguments the other language's has.
    const fn named(name: &'static str) -> Self {
        Self::Named {
            name,
            args: 0,
            is_nobodys_own: true,
        }
    }

    /// Whether the other language's type is meant where it's written with so many type arguments.
    ///
    /// A program may well call a type of its own `Record`, `Vec` or `Pick`, and miss only its import.
    /// So such a name is another language's where its type arguments are that language's too. The
    /// table says which names are nobody's own, as `HashMap` is, whatever follows them.
    #[must_use]
    pub const fn is_meant_with(self, written: usize) -> bool {
        match self {
            Self::Named {
                args,
                is_nobodys_own,
                ..
            } => is_nobodys_own || written == args,
            Self::ItsArgument | Self::MadeOfAnother => written > 0,
            Self::OfDom | Self::AnyValue | Self::Global { .. } | Self::OfReact => true,
        }
    }
}

/// What Laros has for the type written `path`, if it's one of another language's, of React's or of
/// the browser's. This is the one table of them, for whoever reads a type: the parser where it's
/// written in another language's order, and name resolution where a name is found nowhere. A type of
/// the program's own may have the name too, and is meant then.
///
/// `first_arg` is the path of its first type argument, if it has one: a program may have a
/// `ChangeEvent` of its own, but only React's takes an element.
#[must_use]
pub fn foreign_type(path: &str, first_arg: Option<&str>) -> Option<TypeInLaros> {
    type_in_laros(path)
        .or_else(|| type_of_react(path, first_arg))
        .or_else(|| {
            let global = path.split('.').next()?;
            let ty = match path {
                "RegExp" => Some("Regex"),
                "URL" => Some("Url"),
                _ => None,
            };
            replaced_js_global(global, None).map(|instead| TypeInLaros::Global { instead, ty })
        })
}

/// Whether a type may be [another language's](foreign_type) whose path starts with `head`.
pub(super) fn may_be_foreign(head: &str) -> bool {
    /// What tells most from a type argument.
    const ELEMENT: Option<&str> = Some("HTMLElement");
    matches!(head, "Dispatch" | "JSX" | "React" | "ReactDOM")
        || foreign_type(head, ELEMENT).is_some()
}

/// What Laros has for the type of React's or of the browser's written `path`.
fn type_of_react(path: &str, first_arg: Option<&str>) -> Option<TypeInLaros> {
    // Two that React has no type of its own for.
    let is_browsers = matches!(path, "BeforeUnloadEvent" | "CanvasRenderingContext2D");
    if is_browsers || is_element(path) {
        return Some(TypeInLaros::OfDom);
    }
    let name = path.strip_prefix("React.").unwrap_or(path);
    if is_markup(name) {
        return Some(TypeInLaros::named("Markup"));
    }
    let is_reacts = name != path || ["JSX.", "ReactDOM."].iter().any(|of| path.starts_with(of));
    let first_arg = first_arg.map(|arg| arg.strip_prefix("React.").unwrap_or(arg));
    let takes_element = first_arg.is_some_and(is_element);
    // The DOM's events, which React wraps under the same names, and its own (API reference → 12.6
    // The `dom` module). An `Event` or a `File` may well be the program's.
    let event = match name {
        "AnimationEvent" => "dom.AnimationEvent",
        "ClipboardEvent" => "dom.ClipboardEvent",
        "CompositionEvent" => "dom.CompositionEvent",
        "DragEvent" => "dom.DragEvent",
        "FocusEvent" => "dom.FocusEvent",
        "InputEvent" => "dom.InputEvent",
        "KeyboardEvent" => "dom.KeyboardEvent",
        "MouseEvent" => "dom.MouseEvent",
        "PointerEvent" => "dom.PointerEvent",
        "SubmitEvent" => "dom.SubmitEvent",
        "SyntheticEvent" => "dom.Event",
        "ToggleEvent" => "dom.ToggleEvent",
        "TouchEvent" => "dom.TouchEvent",
        "TransitionEvent" => "dom.TransitionEvent",
        "UIEvent" => "dom.UIEvent",
        "WheelEvent" => "dom.WheelEvent",
        "ChangeEvent" if is_reacts || takes_element => "dom.Event",
        "FormEvent" if is_reacts || takes_element => "dom.SubmitEvent",
        _ => {
            let is_untold = is_reacts
                || is_reacts_alone(name)
                || match name {
                    "FC" | "VFC" => first_arg.is_some(),
                    "Dispatch" => first_arg == Some("SetStateAction"),
                    _ => takes_element && name.ends_with("EventHandler"),
                };
            return is_untold.then_some(TypeInLaros::OfReact);
        }
    };
    Some(TypeInLaros::named(event))
}

/// Whether `name` is React's for whatever renders, which is `Markup`.
fn is_markup(name: &str) -> bool {
    matches!(
        name,
        "JSX.Element" | "ReactChild" | "ReactElement" | "ReactNode" | "ReactPortal"
    )
}

/// Whether `name` is a type of React's that no program would call one of its own.
fn is_reacts_alone(name: &str) -> bool {
    name.ends_with("HTMLAttributes")
        || matches!(
            name,
            "CSSProperties"
                | "ComponentProps"
                | "ComponentPropsWithRef"
                | "ComponentPropsWithoutRef"
                | "ForwardedRef"
                | "FunctionComponent"
                | "JSXElementConstructor"
                | "MutableRefObject"
                | "PropsWithChildren"
                | "RefObject"
                | "SetStateAction"
        )
}

/// What Laros has for the type another language calls `word`, one word alone, if it's one of those
/// that a message says how to write (Language specification → Declarations → Scope). A type of the
/// program's own may have the name too, and is meant then.
pub fn type_in_laros(word: &str) -> Option<TypeInLaros> {
    let (name, args, is_nobodys_own) = match word {
        "Array" | "ReadonlyArray" | "ArrayList" => ("List", 1, true),
        "Vec" => ("List", 1, false),
        "HashMap" => ("Map", 2, true),
        "Record" | "Dict" | "Dictionary" => ("Map", 2, false),
        "HashSet" => ("Set", 1, true),
        "ReactNode" | "ReactElement" => ("Markup", 0, true),
        "Integer" | "Int" | "Long" | "Double" | "Float" | "Number" => ("number", 0, true),
        "String" | "Char" => ("string", 0, true),
        "Boolean" => ("boolean", 0, true),
        "Readonly" => return Some(TypeInLaros::ItsArgument),
        "Partial" | "Pick" | "Omit" => return Some(TypeInLaros::MadeOfAnother),
        _ if holds_anything(word) => return Some(TypeInLaros::AnyValue),
        _ => (laros_name_of(word)?, 0, true),
    };
    Some(TypeInLaros::Named {
        name,
        args,
        is_nobodys_own,
    })
}

/// The name to write where `word` stands alone inside a written type, with no type arguments. A
/// type of any value is one Laros doesn't have, so a type that could be meant stands for it:
/// `string`, as where none is written.
pub(crate) fn laros_name_in_type(word: &str) -> Option<&'static str> {
    match type_in_laros(word)? {
        TypeInLaros::Named { name, args: 0, .. } => Some(name),
        TypeInLaros::AnyValue => Some("string"),
        _ => None,
    }
}
