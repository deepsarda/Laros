//! Code to write that lists parts: the declaration for a type that needs one, an import's names.
//! All of them stand in it, up to as much code as a message shows (Compiler → 12. Diagnostics →
//! How a message's text is put together, rule 4).

use laros_diagnostics::{MessageLine, enough_to_show};

/// `union Color = Red | Green`, or two cases that stand for any.
pub(crate) fn union_example(name: &str, cases: &[String]) -> String {
    if cases.is_empty() {
        return format!("union {name} = First | Second");
    }
    format!("union {name} = {}", list_to_write(cases, " | "))
}

/// `record Size { number width; number height }`.
pub(crate) fn record_example(name: &str, fields: &[String]) -> String {
    format!("record {name} {{ {} }}", list_to_write(fields, "; "))
}

/// `parts` with `between` them, up to [as much](enough_to_show) as a message shows, which cuts the
/// code there with a `…`.
pub(crate) fn list_to_write(parts: &[String], between: &str) -> String {
    let mut written = String::new();
    for part in parts {
        if !written.is_empty() {
            written.push_str(between);
        }
        written.push_str(part);
        let shown = enough_to_show(&written).len();
        if shown < written.len() {
            written.truncate(shown);
            break;
        }
    }
    written
}

/// Whether a message has no room for more than `parts`, so the ones after them needn't be read.
pub(crate) fn fills_a_message(parts: &[String]) -> bool {
    let chars: usize = parts.iter().map(|part| part.chars().count()).sum();
    chars > MessageLine::Fix.most_chars()
}
