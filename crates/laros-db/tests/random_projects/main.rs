//! Property tests of the whole front end over random projects: one file of each kind at its
//! path, read from text or from bytes that aren't UTF-8, projects of several files that import
//! each other, projects whose code does what its place forbids, and the spec's examples and the
//! snapshots' sources, mutated (`laros_test_support::fuzz`). On every project, through every stage
//! (parsing, validation, the item tree, each body's lowering and resolution, the types, the graph,
//! the diagnostics of each file and of the whole app, placing them for `check` and `build`, and
//! printing them to the terminal and `--json`):
//!
//! 1. Nothing panics.
//! 2. Each file's tree holds its text byte for byte, and has no empty node but an empty
//!    element's `CONTENT`.
//! 3. Every anchor of every diagnostic that people can see, its own and those of its quotes,
//!    chain and edit, has a range, inside its file and on character boundaries, whether it holds
//!    the range or the source maps give it. Only a whole file or the project has none.
//! 4. Every placed diagnostic, of `check` and of `build`, says the file, the lines and the
//!    columns its anchor's range is at, counted here from the text alone, and the list is in
//!    the order it prints in (`places`). No invisible character of a file is printed as it is, but
//!    the two joiners.
//! 5. A file with a syntax error, found by the parser alone, has it in its own diagnostics, and
//!    an error in what `check` and `build` print (`syntax_errors`).
//! 6. The front end is deterministic: a second, fresh database, with the files set in reverse
//!    order, gives the same answers (`answers`: the item trees, bodies, source maps, exports,
//!    scopes, resolutions, kinds, documentation, CSS and what the graph knows) and the same
//!    diagnostics, placed and printed the same.
//! 7. A comment line appended to a file with no syntax errors, as an edit to the same database,
//!    changes no answer, no diagnostic's code, anchor or arguments, and no line of the report.
//! 8. After an edit, a database that had answered every query before it gives exactly the
//!    answers and the report a fresh database of the edited project gives (`edits`), also when a
//!    file or a declaration comes or goes that other files use (`linked`).
//! 9. A comment line or a blank line added between a file's statements or declarations, where
//!    it's neither documentation nor content, leaves every answer that holds no position as it
//!    was, and every diagnostic before it's placed (`neutral_edits`).
//! 10. Each project's check terminates, and none takes many times what others of its length do
//!     (the runner's check). Time is linear in the text over each construct nested and repeated
//!     (`growth`).
//! 11. An import that's written for a missing name brings it in, and makes no error (`written_imports`).
//! 12. A program with one token less, or with another in its place, has another HIR (`one_token_changed`).
//!
//! Each case runs on a thread with a 1 MiB stack; a failure prints its seed, its case index
//! and its files, minimized and whole, and the command that runs it alone (see
//! `laros_test_support::fuzz::Fuzz`, which also says how to run for longer).

mod answers;
mod code_in_places;
mod edits;
mod generated;
mod growth;
mod growth_of_components_in_components;
mod growth_of_lambda_values;
mod growth_of_names_in_other_files;
mod growth_of_quotes;
mod growth_of_types_in_types;
mod growth_of_unknown_names;
mod known_failures;
mod linked;
mod mutated;
mod neutral_edits;
mod one_token_changed;
mod pipeline;
mod places;
mod projects;
mod properties;
mod raw_bytes;
mod syntax_errors;
mod written_imports;

pub(crate) use properties::check_project;
