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

/// The type to write where `word` stands inside a written type, with `<` after it or not. A type of
/// any value is one Laros doesn't have, so a type that could be meant stands for it: `string`, as
/// where none is written.
pub fn laros_name_in_type(word: &str, takes_args: bool) -> Option<&'static str> {
    match word {
        "Array" | "ReadonlyArray" if takes_args => Some("List"),
        _ if takes_args => None,
        "ReactNode" | "ReactElement" => markup_of_react(word),
        "Integer" | "Number" => Some("number"),
        "String" => Some("string"),
        "Boolean" => Some("boolean"),
        _ if holds_anything(word) => Some("string"),
        _ => laros_name_of(word),
    }
}
