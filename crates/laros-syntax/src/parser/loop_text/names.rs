//! The names in the header of an `@catch`.

use super::pieces::{Tokens, is_value_name};

/// The two names of an `@catch` whose `header` is written so: the failure's and the context's. One name
/// is the failure's. `None` where it holds anything but names, or tells none.
pub(crate) fn names_of_catch(header: Tokens<'_, '_>) -> Option<String> {
    const CONTEXT: &str = "ctx";
    let mut names = Vec::new();
    let parts = header.0.split(|piece| piece.text() == ",");
    for part in parts.filter(|part| !part.is_empty()) {
        let [name] = part else {
            return None;
        };
        names.push(name.text());
    }
    if !names.iter().all(|name| is_value_name(name)) {
        return None;
    }
    match *names.as_slice() {
        [] | [CONTEXT] => None,
        [failure] => Some(format!("{failure}, {CONTEXT}")),
        [failure, context, ..] => Some(format!("{failure}, {context}")),
    }
}
