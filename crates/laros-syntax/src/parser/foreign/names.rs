//! The names other languages have for types that Laros calls something else.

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
        "Integer" | "Number" => Some("number"),
        "String" => Some("string"),
        "Boolean" => Some("boolean"),
        _ if holds_anything(word) => Some("string"),
        _ => laros_name_of(word),
    }
}
