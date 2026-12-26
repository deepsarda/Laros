//! Code to write that lists parts: the declaration for a type that needs one, an import's names.
//! All of them stand in it, up to as much code as a message shows (Compiler → 12. Diagnostics →
//! How a message's text is put together, rule 4).

use laros_diagnostics::enough_to_show;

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
