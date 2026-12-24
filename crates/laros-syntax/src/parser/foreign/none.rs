//! `None`, which Python, Rust and Scala have for no value: `a: str = None` is `string? a = null`.
//!
//! In Laros it may as well be a case of a union, and what the program's own types are isn't known
//! here. So it's `null` where the file has no `None` of its own, and what it's a value of tells: a
//! type that allows it in so many words, `str | None`, or one that has no cases.

use crate::parser::Parser;
use crate::parser::expr::is_name_of_file;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::pair::{After, Pair};

/// Whether `value` is another language's `None`, where nothing of Laros's can be meant: in a
/// function written as in one of them.
pub(crate) fn is_foreign_none(p: &Parser<'_>, value: &str) -> bool {
    value == "None" && !is_name_of_file(p, value)
}

/// Whether `value` is another language's `None` as the value of a type that's `written` so, and is
/// `laros` as Laros writes it.
pub(crate) fn is_none_of(p: &Parser<'_>, value: &str, written: &str, laros: &str) -> bool {
    is_foreign_none(p, value) && (allows_none(written) || !may_have_cases(written, laros))
}

/// The word for a type or nothing, `Optional[str]`, which takes the type in brackets.
pub(crate) fn is_optional_type(word: &str) -> bool {
    matches!(word, "Optional" | "Option")
}

/// Whether the type `written` has `None` among its values, as another language says that.
fn allows_none(written: &str) -> bool {
    written
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|word| word == "None" || is_optional_type(word))
}

/// Whether the type `written` may be a union of the program's own, which is so where Laros has no
/// other name for it.
fn may_have_cases(written: &str, laros: &str) -> bool {
    let bare = laros.trim_end_matches('?');
    written.trim().trim_end_matches('?') == bare
        && bare.starts_with(|c: char| c.is_ascii_uppercase())
        && !["List<", "Map<", "Set<"]
            .iter()
            .any(|own| bare.starts_with(own))
}

impl Pair {
    /// Whether its value is [another language's `None`](is_none_of). `laros` is its type as Laros
    /// writes it.
    pub(super) fn is_none(self, p: &mut Parser<'_>, laros: &LarosType) -> bool {
        let ty = match (self.ty, self.after) {
            (Some(ty), _) | (None, After::Type(ty)) => ty,
            _ => return false,
        };
        let Some(value) = self.one_token_value(p) else {
            return false;
        };
        let written = ty.range(p);
        is_none_of(p, &p.text()[value], &p.text()[written], &laros.text)
    }
}
