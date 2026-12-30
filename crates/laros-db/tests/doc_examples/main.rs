//! Name lookup finds nothing wrong with the document's own code: every whole file that
//! `docs/design.md` prints is looked up among the other files it prints, and gives exactly the
//! errors it's meant to (Compiler → 19. The tools built on the compiler → The compiler's own
//! tests → The document, as tests).
//!
//! `laros-docs` finds the examples, and the `doc_examples` test of `laros-syntax` checks how
//! they parse, so syntax errors aren't looked at here. [`whole_files`] says which examples are
//! whole files, [`project`] puts each one among its neighbors, and [`left_out`] lists, beside
//! the example, each name that its section leaves to the reader, with why. [`check`] compares:
//! one error more, or one fewer, fails.
//!
//! **An error here is a mistake in the document or in name lookup, until the example is read
//! and says otherwise.** Add a name to [`left_out`] only when the example neither declares nor
//! imports it.
//!
//! [`settings`] holds the document's config blocks and its tables of settings against the compiler's, and
//! [`attribute_tables`] its tables of attributes. [`words`] looks at each attribute and each `await` of the examples.
//! [`marks`] holds every line that's marked as a mistake, in fragments too, against `marked_lines.txt`: there the errors
//! about types count as well.

mod attribute_tables;
mod check;
mod left_out;
mod marks;
mod project;
mod settings;
mod tests;
mod whole_files;
mod words;

use std::io::{self, Write};
use std::path::Path;

use laros_test_support::programs::blocks_of;

/// How many whole files the document printed when this was last raised. Fewer means that
/// examples went out of the check: find out why, and lower it only if they left the document.
const WHOLE_FILES: usize = 190;

#[test]
fn every_whole_file_of_the_design_doc_has_the_name_errors_it_is_meant_to() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let extracted = laros_docs::design_doc_examples(&workspace_root).unwrap_or_else(|e| {
        panic!("{e}");
    });
    let summary = check::check_all(&extracted, left_out::LEFT_OUT).unwrap_or_else(|report| {
        panic!("{report}");
    });
    // Written to the stream itself, since the test harness hides what a passing test prints,
    // and a pass must say what it covers.
    writeln!(io::stderr(), "{summary}").expect("write to stderr");
    assert!(
        summary.whole_files >= WHOLE_FILES,
        "name lookup ran over {} whole files, fewer than the {WHOLE_FILES} it ran over before",
        summary.whole_files
    );
}

/// How many `??` and `?+` stand in `marked_lines.txt`. It only gets lower.
const NOT_YET: usize = 20;

#[test]
fn each_line_marked_as_a_mistake_has_its_error_and_no_line_around_it_has_one() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let extracted =
        laros_docs::design_doc_examples(&workspace_root).unwrap_or_else(|e| panic!("{e}"));
    let list = blocks_of("marked_lines.txt", include_str!("marked_lines.txt"));
    let marked = marks::check_marks(&extracted, &list).unwrap_or_else(|report| panic!("{report}"));
    writeln!(io::stderr(), "{marked}").expect("write to stderr");
    let not_yet: usize = marked.not_yet.values().sum();
    assert_eq!(
        not_yet, NOT_YET,
        "with fewer `??` and `?+` than before, lower `NOT_YET`"
    );
}
