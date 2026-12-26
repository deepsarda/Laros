//! The names other languages have for types that Laros calls something else.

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

/// Whether `word` is a type of any value elsewhere, which Laros has none of.
pub(super) fn holds_anything(word: &str) -> bool {
    matches!(word, "any" | "unknown" | "object")
}

/// Whether another language has a type called `word`, which starts lowercase: `int`, `any`.
pub(crate) fn is_foreign_type_name(word: &str) -> bool {
    laros_name_of(word).is_some() || holds_anything(word)
}
