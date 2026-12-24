//! The names other languages have for types that Laros calls something else.

use std::borrow::Cow;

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

/// What Laros has for a type of React's or of the browser's, by its path as it's written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum OfBrowser {
    /// This one, whatever type arguments the other has.
    Named(Cow<'static, str>),
    /// None that its name tells.
    Untold,
}

impl OfBrowser {
    /// `None` where `path` names no such type. `first_arg` is the first token of its type
    /// arguments, if it has some: a program may have a `ChangeEvent` of its own, but only React's
    /// takes an element.
    pub(super) fn of(path: &str, first_arg: Option<&str>) -> Option<Self> {
        if let Some(markup) = markup_of_react(path) {
            return Some(Self::named(markup));
        }
        if is_element(path) {
            return Some(Self::Named(format!("dom.{path}").into()));
        }
        if path.starts_with("JSX.") {
            return Some(Self::Untold);
        }
        let of_react = path.strip_prefix("React.");
        let takes_element = first_arg.is_some_and(is_element);
        // The DOM's events, which React wraps under the same names.
        Some(match of_react.or_else(|| takes_element.then_some(path))? {
            "ChangeEvent" | "SyntheticEvent" => Self::named("dom.Event"),
            "FormEvent" => Self::named("dom.SubmitEvent"),
            "AnimationEvent" => Self::named("dom.AnimationEvent"),
            "ClipboardEvent" => Self::named("dom.ClipboardEvent"),
            "CompositionEvent" => Self::named("dom.CompositionEvent"),
            "DragEvent" => Self::named("dom.DragEvent"),
            "FocusEvent" => Self::named("dom.FocusEvent"),
            "KeyboardEvent" => Self::named("dom.KeyboardEvent"),
            "MouseEvent" => Self::named("dom.MouseEvent"),
            "PointerEvent" => Self::named("dom.PointerEvent"),
            "TouchEvent" => Self::named("dom.TouchEvent"),
            "TransitionEvent" => Self::named("dom.TransitionEvent"),
            "UIEvent" => Self::named("dom.UIEvent"),
            "WheelEvent" => Self::named("dom.WheelEvent"),
            name if of_react.is_some() || name.ends_with("EventHandler") => Self::Untold,
            _ => return None,
        })
    }

    const fn named(name: &'static str) -> Self {
        Self::Named(Cow::Borrowed(name))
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

/// `Markup` for the types that React has for whatever renders.
fn markup_of_react(path: &str) -> Option<&'static str> {
    let is_markup = matches!(
        path.strip_prefix("React.").unwrap_or(path),
        "ReactNode" | "ReactElement" | "ReactChild" | "ReactPortal" | "JSX.Element"
    );
    is_markup.then_some("Markup")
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
    /// Its own type argument: `Readonly<T>` is `T`.
    ItsArgument,
    /// None: it makes a type out of another one, as `Partial<T>` does.
    MadeOfAnother,
    /// None: it's the type of any value.
    AnyValue,
}

/// What Laros has for the type another language calls `word`, if it's one of those that a message
/// says how to write (Language specification → Declarations → Scope). A type of the program's own
/// may have the name too, and is meant then.
pub fn type_in_laros(word: &str) -> Option<TypeInLaros> {
    let (name, args, is_nobodys_own) = match word {
        "Array" | "ReadonlyArray" | "ArrayList" => ("List", 1, true),
        "Vec" => ("List", 1, false),
        "HashMap" => ("Map", 2, true),
        "Record" | "Dict" | "Dictionary" => ("Map", 2, false),
        "HashSet" => ("Set", 1, true),
        "ReactNode" | "ReactElement" => (markup_of_react(word)?, 0, true),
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

/// [`laros_name_in_type`], with an example for each type argument that Laros needs there:
/// `List<string>` for `Array`. A word that may be the name of a type of the program's own is left.
pub(super) fn whole_type_in_laros(word: &str) -> Option<Cow<'static, str>> {
    match type_in_laros(word) {
        Some(TypeInLaros::Named {
            name,
            args: args @ 1..,
            is_nobodys_own,
        }) => is_nobodys_own.then(|| format!("{name}<{}>", vec!["string"; args].join(", ")).into()),
        _ => laros_name_in_type(word).map(Cow::Borrowed),
    }
}
