//! A project where many files miss names that others share. Looking through all files for each missing name
//! would take the square of the time, so what they declare is read once for all names (Compiler → 9.
//! Incremental builds and the 50 ms target).

use std::collections::BTreeMap;

use laros_base::FilePath;
use laros_db::{LarosDb, shown_diagnostics};
use laros_diagnostics::Code;
use laros_test_support::fuzz::growth::{Shape, Text, assert_linear};

/// A project's text: each line is one of the file whose name it starts with, up to the `|`.
const fn project(name: &'static str, before: &'static str, open: &'static str) -> Shape {
    Shape {
        name,
        levels: 0,
        before,
        open,
        middle: "",
        close: "",
        after: "",
    }
}

/// Each has as many errors as rows, and how many of them name a file.
const PROJECTS: [(Shape, Told); 6] = [
    (
        project(
            "files that each miss a name of another file",
            "",
            "a#|function number s#() { return 1 }\nb#|function number f() { return s#() }\n",
        ),
        Told::AFile,
    ),
    (
        project(
            "files that all miss one name",
            "a|function number cart() { return 1 }\n",
            "b#|function number f() { return cart() }\n",
        ),
        Told::AFile,
    ),
    (
        project(
            "a file that misses many names of another",
            "",
            "a|function number s#() { return 1 }\nb|function number f#() { return s#() }\n",
        ),
        Told::AFile,
    ),
    (
        project(
            "files that each miss a type of another file",
            "",
            "a#|record S# { string id }\nb#|record R { S# s }\n",
        ),
        Told::AFile,
    ),
    (
        project(
            "files that miss names nobody shares",
            "",
            "a#|function number other#() { return 1 }\nb#|function number f() { return s#() }\n",
        ),
        Told::NoFile,
    ),
    (
        project(
            // Each error goes through the files that share its name, so there's a fixed number of those.
            "files that all miss a name three others share",
            "x|function number cart() { return 1 }\ny|function number cart() { return 1 }\nz|function number cart() { return 1 }\n",
            "b#|function number f() { return cart() }\n",
        ),
        Told::AFile,
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Told {
    AFile,
    NoFile,
}

/// The errors that people see in the project `text`, each with whether it names a file.
fn errors(text: &str) -> Vec<(Code, Told)> {
    let mut files: BTreeMap<&str, String> = BTreeMap::new();
    for line in text.lines() {
        let (file, code) = line.split_once('|').expect("a file's name");
        let of_file = files.entry(file).or_default();
        *of_file += code;
        of_file.push('\n');
    }
    let mut db = LarosDb::new();
    let sources: Vec<_> = files
        .into_iter()
        .map(|(file, code)| {
            let path = FilePath::new(&format!("lib/{file}.lr")).expect("a valid path");
            db.set_file(path, code)
        })
        .collect();
    let laros = sources.into_iter().filter_map(|file| file.laros(&db));
    let shown = laros.flat_map(|file| shown_diagnostics(&db, file));
    shown
        .map(|error| {
            let names_a_file = error.message.word("ways").is_some();
            (
                error.code(),
                if names_a_file {
                    Told::AFile
                } else {
                    Told::NoFile
                },
            )
        })
        .collect()
}

#[test]
fn a_project_with_many_missing_names_takes_time_linear_in_its_text() {
    for (project, told) in &PROJECTS {
        let code = if project.open.contains("record") {
            Code::F034
        } else {
            Code::F007
        };
        assert_eq!(
            errors(&Text::from(project).text(50)),
            vec![(code, *told); 50],
            "{project:?}"
        );
    }
    assert_linear(
        "missing names of other files",
        &PROJECTS.map(|(project, _)| project),
        |text| {
            let _ = errors(text);
        },
    );
}
