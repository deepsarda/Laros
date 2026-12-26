//! `::` between two names, as Rust, C++ and PHP write it: `Plan::Free`. Laros has none, and writes a `.`
//! there in a value, in a pattern and in a type alike. So it's read as that `.` wherever it stands, and
//! nothing after it is read another way (Language specification → Lexical structure → Operators and
//! punctuation).

use laros_diagnostics::words::Place;
use laros_diagnostics::{Diagnostic, Edit};

use crate::lexer::Src;

pub(super) const JOINT: &str = "::";

/// The error of the `::` at byte `at`, which [joins two names](joins_names). Its quick fix is for a case or a
/// function of a type: `Plan::Free`. Behind any other name, most often a module, a `.` may not be enough.
pub(super) fn error_of(src: Src<'_>, at: usize) -> Diagnostic {
    let joint = src.at(at, at + JOINT.len());
    let error = Diagnostic::of_known_word(JOINT, Place::Between, joint.clone());
    let is_of_type = name_before(src.text, at).starts_with(char::is_uppercase);
    if is_of_type {
        error.with_edit(Edit::unsafe_replace(joint, "."))
    } else {
        error
    }
}

/// Whether a `::` stands at byte `at` with a name on each side that it touches.
pub(super) fn joins_names(text: &str, at: usize) -> bool {
    let after = text[at..].strip_prefix(JOINT);
    after.is_some_and(|after| after.starts_with(starts_name))
        && name_before(text, at).starts_with(starts_name)
}

/// The name that ends at byte `end`. Empty where none does.
fn name_before(text: &str, end: usize) -> &str {
    let is_in_name = |c: char| c.is_alphanumeric() || c == '_';
    let before = &text[..end];
    &before[before.trim_end_matches(is_in_name).len()..]
}

fn starts_name(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}
