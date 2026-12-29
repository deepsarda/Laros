//! Correct programs that look like mistakes from other languages, and have no error of any kind. An
//! error for code that's right is worse than none for code that's wrong, and each check that knows
//! another language's code by its look may take right code for it. So here every name is declared, and
//! a whole project goes through the front end: parsing, validation and name resolution (Compiler → 10.
//! The front end).
//!
//! Each project is read once more with `\r\n` for each line's end, with an empty line below each line,
//! and with a comment behind each: neither ends or joins a statement (Language specification → Lexical
//! structure → Source text, and Statements and line breaks).
//!
//! What the types say of the same programs, and of all others that are correct, is in [`errors_left`].

/// Correct programs, each a list of files, and a test for each that it has no error. `PROGRAMS` has them
/// all, for [`errors_left`].
macro_rules! correct {
    ($($(#[$doc:meta])* $name:ident: $files:expr,)+) => {
        pub(crate) const PROGRAMS: &[(&str, &[(&str, &str)])] = &[$((stringify!($name), &$files)),+];

        $(
            $(#[$doc])*
            #[test]
            fn $name() {
                crate::assert_correct(&$files);
            }
        )+
    };
}

/// The files that `docs/design.md` prints whole, as the test `doc_examples` reads them.
#[path = "../doc_examples"]
mod printed {
    pub(crate) mod project;
    pub(crate) mod whole_files;
}

mod bodies_with_nothing_lost;
mod errors_left;
mod markup_and_top_level;
mod markup_as_written;
mod names_and_statements;
mod values_and_calls;
mod whole_apps;

use laros_base::FilePath;
use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::CommandKind;

/// Every diagnostic of the project `files` across both diagnostic tiers (`file_diagnostics` and
/// `project_and_route_diagnostics`, including non-`.lr` files and project-wide diagnostics): where
/// it is, what it says, and how it's fixed.
fn errors_of(files: &[(&str, String)]) -> Vec<String> {
    let path = |path: &str| FilePath::new(path).expect("a valid path");
    let mut db = LarosDb::default();
    for (name, text) in files {
        db.set_file(path(name), text.as_str());
    }
    placed_diagnostics(&db, CommandKind::Check)
        .into_iter()
        .map(|diag| {
            let file = diag.file.as_ref().map_or("<project>", FilePath::as_str);
            let at = diag
                .range
                .map(|r| format!("{}:{}-{}:{}", r.line, r.column, r.end_line, r.end_column));
            format!(
                "{file}: {} {at:?}: {}. {}",
                diag.code.as_str(),
                diag.message,
                diag.fix,
            )
        })
        .collect()
}

/// What each line of a project ends with, in turn.
const ENDS: [&str; 4] = ["\n", "\r\n", "\n\n", " <!-- a = b++ -->\n"];

/// Asserts that no file of the project has an error, however its lines end.
#[track_caller]
fn assert_correct(files: &[(&str, &str)]) {
    for end in ENDS {
        let written: Vec<(&str, String)> = files
            .iter()
            .map(|&(path, text)| (path, text.replace('\n', end)))
            .collect();
        assert_eq!(
            errors_of(&written),
            Vec::<String>::new(),
            "lines end {end:?}"
        );
    }
}

#[test]
fn an_error_in_one_file_of_a_project_is_found() {
    let files = [
        ("lib/a.lr", String::from("number a = 1\n")),
        ("lib/b.lr", String::from("number b = 1\nnumber c = b++\n")),
    ];
    let found = errors_of(&files);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("lib/b.lr: S159 Some(\"2:13-2:15\")"),
        "{found:?}"
    );
}
