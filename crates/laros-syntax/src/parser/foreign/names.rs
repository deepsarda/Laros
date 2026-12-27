//! The names other languages have for types that Laros calls something else. Each is in a row of the table of
//! words, which has what its error says too.

use laros_diagnostics::words::{self, Place, QuickFix, Topic, WordRow};

use crate::name_case::starts_uppercase;

/// The row of the type that another language calls `word`, where it starts lowercase: `int`, `any`. A name that
/// starts uppercase is a type's in any case. `undefined` and `nil` are values too, and are read as those.
fn type_row(word: &str) -> Option<&'static WordRow> {
    if starts_uppercase(word) {
        return None;
    }
    let row = words::row(word, Place::Type)?.row();
    (row.topic != Topic::Null).then_some(row)
}

/// What Laros calls the type another language calls `word`.
pub(crate) fn laros_name_of(word: &str) -> Option<&'static str> {
    match type_row(word)?.quick_fix {
        QuickFix::Swap(name) => Some(name),
        // Its row has no quick fix, since it may be raw data too.
        QuickFix::No if word == "byte" => Some("number"),
        QuickFix::No | QuickFix::Own => None,
    }
}

/// Whether another language has a type called `word`, which starts lowercase: `int`, `any`.
pub(crate) fn is_foreign_type_name(word: &str) -> bool {
    type_row(word).is_some()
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
