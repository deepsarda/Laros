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
        _ => None,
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
    /// `None` where `path` names no such type.
    pub(super) fn of(path: &str) -> Option<Self> {
        if let Some(markup) = markup_of_react(path) {
            return Some(Self::named(markup));
        }
        if is_element(path) {
            return Some(Self::Named(format!("dom.{path}").into()));
        }
        if path.starts_with("JSX.") {
            return Some(Self::Untold);
        }
        // The DOM's events, which React wraps under the same names.
        Some(match path.strip_prefix("React.")? {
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
            _ => Self::Untold,
        })
    }

    const fn named(name: &'static str) -> Self {
        Self::Named(Cow::Borrowed(name))
    }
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
    /// This type, which takes so many type arguments: the ones written.
    Named { name: &'static str, args: usize },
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
    let (name, args) = match word {
        "Array" | "ReadonlyArray" | "ArrayList" | "Vec" => ("List", 1),
        "Record" | "Dict" | "Dictionary" | "HashMap" => ("Map", 2),
        "HashSet" => ("Set", 1),
        "ReactNode" | "ReactElement" => (markup_of_react(word)?, 0),
        "Integer" | "Number" => ("number", 0),
        "String" => ("string", 0),
        "Boolean" => ("boolean", 0),
        "Readonly" => return Some(TypeInLaros::ItsArgument),
        "Partial" | "Pick" | "Omit" => return Some(TypeInLaros::MadeOfAnother),
        _ if holds_anything(word) => return Some(TypeInLaros::AnyValue),
        _ => (laros_name_of(word)?, 0),
    };
    Some(TypeInLaros::Named { name, args })
}

/// The name to write where `word` stands alone inside a written type, with no type arguments. A
/// type of any value is one Laros doesn't have, so a type that could be meant stands for it:
/// `string`, as where none is written.
pub(crate) fn laros_name_in_type(word: &str) -> Option<&'static str> {
    match type_in_laros(word)? {
        TypeInLaros::Named { name, args: 0 } => Some(name),
        TypeInLaros::AnyValue => Some("string"),
        _ => None,
    }
}
