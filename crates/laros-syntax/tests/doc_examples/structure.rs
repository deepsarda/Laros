//! The validation pass over an example: what the productions can't say and the tree alone shows
//! (Compiler → 10. The front end → The typed layer over the tree), like a `style` that isn't
//! last.
//!
//! **A body's statements are validated as a page's body.** A fragment is shown without what's
//! around it, and the places of `head` and `style` depend on just that. A page is the one
//! declaration whose body takes every block a body can hold, both of them included, so a
//! fragment that is right in some declaration is right in a page. A bare `style` is therefore
//! no error, and one with code below it is.

use laros_docs::Entry;
use laros_syntax::{Parse, parse_example_file, validate};

use crate::check::{Reported, example_file};

/// What stands before a body fragment's text in the page it's validated in: one line.
const PAGE_OPEN: &str = "page Example() {\n";

/// The validation pass's errors on `code`, an example whose tree under `entry` is `parse`, each
/// placed in `code`.
pub(crate) fn structure_errors(entry: Entry, code: &str, parse: &Parse) -> Vec<Reported> {
    if entry != Entry::Body {
        return validated(parse, code);
    }
    let page = format!("{PAGE_OPEN}{code}\n}}\n");
    let mut errors = validated(&parse_example_file(&example_file(), &page), &page);
    for error in &mut errors {
        let finding = &mut error.finding;
        finding.range = finding
            .range
            .map(|(start, end)| (start - PAGE_OPEN.len(), end - PAGE_OPEN.len()));
        finding.line = finding.line.map(|line| line - 1);
    }
    errors
}

/// The validation pass's errors on `parse`, whose text is `text`.
fn validated(parse: &Parse, text: &str) -> Vec<Reported> {
    validate(&example_file(), &parse.syntax())
        .iter()
        .map(|diagnostic| Reported::new(parse, text, diagnostic))
        .collect()
}
