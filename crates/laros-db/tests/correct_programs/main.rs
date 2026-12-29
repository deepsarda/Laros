//! Correct programs that look like mistakes from other languages, and have no error of any kind. An
//! error for code that's right is worse than none for code that's wrong, and each check that knows
//! another language's code by its look may take right code for it. So here every name is declared, and
//! a whole project goes through the front end: parsing, validation and name resolution (Compiler → 10.
//! The front end).
//!
//! Each project is read once more with `\r\n` for each line's end, with an empty line below each line,
//! and with a comment behind each: neither ends or joins a statement (Language specification → Lexical
//! structure → Source text, and Statements and line breaks).

mod bodies_with_nothing_lost;
mod markup_and_top_level;
mod names_and_statements;
mod values_and_calls;
mod whole_apps;

use laros_base::FilePath;
use laros_db::{DbLocate, LarosDb, front_end_diagnostics};
use laros_diagnostics::Locate;

/// Every error of the project `files`, each a path and its text: where it is, what it says, and how
/// it's fixed.
fn errors_of(files: &[(&str, String)]) -> Vec<String> {
    let path = |path: &str| FilePath::new(path).expect("a valid path");
    let mut db = LarosDb::default();
    for (name, text) in files {
        db.set_file(path(name), text.as_str());
    }
    let mut errors = Vec::new();
    for (name, text) in files {
        // A binding file or a page's Markdown is part of a project, and no Laros code.
        if !name.ends_with(".lr") {
            continue;
        }
        let file = db.laros_file(&path(name)).expect("a Laros file");
        let locate = DbLocate::new(&db);
        for error in front_end_diagnostics(&db, file).iter() {
            let code = locate
                .range(&error.anchor)
                .map(|range| &text[usize::from(range.start())..usize::from(range.end())]);
            errors.push(format!(
                "{name}: {} {code:?}: {}. {}",
                error.code().as_str(),
                error.message.text(&locate),
                error.message.help(&locate)
            ));
        }
    }
    errors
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
        found[0].starts_with("lib/b.lr: S159 Some(\"++\")"),
        "{found:?}"
    );
}
