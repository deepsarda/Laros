//! The validation pass over an example: what the productions can't say and the tree alone shows
//! (Compiler → 10. The front end → The typed layer over the tree), like a `style` that isn't
//! last.
//!
//! **A body's statements are validated as the body of a page and as the body of a function.** A
//! fragment is shown without what's around it, and what's right depends on that. A page takes
//! every block that a body can hold, a `head` and a `style` included, and in a function a `for`
//! shows nothing, so it needs no `key`. What's right in one of them is right in the document, so
//! only an error that both have counts: a bare `style` is no error, and neither is a `for`
//! without a `key`.

use laros_docs::Entry;
use laros_syntax::{Parse, parse_example_file, validate};

use crate::check::{Reported, example_file};

/// What stands before a body fragment's text in each declaration it's validated in: one line.
const OPENINGS: [&str; 2] = ["page Example() {\n", "function void example() {\n"];

/// The validation pass's errors on `code`, an example whose tree under `entry` is `parse`, each
/// placed in `code`.
pub(crate) fn structure_errors(entry: Entry, code: &str, parse: &Parse) -> Vec<Reported> {
    if entry != Entry::Body {
        return validated(parse, code);
    }
    let [mut in_a_page, in_a_function] = OPENINGS.map(|opening| errors_behind(opening, code));
    in_a_page.retain(|error| in_a_function.contains(error));
    in_a_page
}

/// The validation pass's errors on `code` as the body of the declaration that starts with
/// `opening`.
fn errors_behind(opening: &str, code: &str) -> Vec<Reported> {
    let file = format!("{opening}{code}\n}}\n");
    let mut errors = validated(&parse_example_file(&example_file(), &file), &file);
    for error in &mut errors {
        let finding = &mut error.finding;
        finding.range = finding
            .range
            .map(|(start, end)| (start - opening.len(), end - opening.len()));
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
