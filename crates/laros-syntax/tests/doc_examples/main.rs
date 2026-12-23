//! Every Laros example of `docs/design.md` parses as the document marks it (Compiler → 19. The
//! tools built on the compiler → The compiler's own tests → The document, as tests).
//!
//! `laros-docs` finds the examples and chooses each one's parser entry from its own text.
//! [`check`] parses one, runs the validation pass over it ([`structure`]), and compares the
//! errors with its marks ([`comment_marks`]) and with the messages printed after it
//! ([`messages`]). [`report`] names each example that fails, and says what a pass left
//! unchecked. A failure here is a mistake in the document or in the parser: neither is excused
//! by a list in this test.

mod check;
mod comment_marks;
mod marks;
mod messages;
mod report;
mod structure;
mod tests;

use std::io::{self, Write};
use std::path::Path;

#[test]
fn every_design_doc_example_parses_as_the_document_marks_it() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let extracted = laros_docs::design_doc_examples(&workspace_root).unwrap_or_else(|e| {
        panic!("{e}");
    });
    match report::check_all(&extracted) {
        // Written to the stream itself, since the test harness hides what a passing test prints,
        // and a pass must say what it left unchecked.
        Ok(summary) => writeln!(io::stderr(), "{summary}").expect("write to stderr"),
        Err(report) => panic!("{report}"),
    }
}
