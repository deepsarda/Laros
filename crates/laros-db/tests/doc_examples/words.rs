//! The words that only a whole file is checked for, held against every example that the document prints: `await`, and
//! each attribute with its place and its arguments. An attribute that's forgotten in the library, or a place that's
//! missing in its `@on`, would refuse correct Laros.

use std::path::{Path, PathBuf};

use laros_db::{DbLocate, LarosDb};
use laros_diagnostics::{Code, Locate};
use laros_docs::{DocExample, Entry, choose_entry, design_doc_examples};
use laros_hir::check_attributes;
use laros_syntax::{SyntaxKind, parse_example_file, validate_words};

use crate::project::file_path;
use crate::whole_files::{line_of, path_of};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The file that an example is in, if it names none.
const ANY_FILE: &str = "lib/a.lr";

/// The errors about words in the file `text` at `path`: each one's code, its line and what it stands at.
fn wrong_words(path: &str, text: &str) -> Vec<(Code, usize, String)> {
    let path = file_path(path);
    let mut db = LarosDb::default();
    db.set_file(path.clone(), text);
    let root = parse_example_file(&path, text).syntax();
    let locate = DbLocate::new(&db);
    let errors = [validate_words(&path, &root), check_attributes(&path, &root)];
    errors
        .iter()
        .flatten()
        .map(|error| {
            let at = locate.range(&error.anchor).expect("an error in the file");
            let at = usize::from(at.start())..usize::from(at.end());
            (
                error.code(),
                line_of(text, at.start),
                String::from(&text[at]),
            )
        })
        .collect()
}

/// `example` as a file, with what stands around a fragment.
fn as_file(example: &DocExample) -> String {
    let code = &example.code;
    match choose_entry(code) {
        Entry::File => code.clone(),
        Entry::Body => format!("component A() {{\n{code}\n}}\n"),
        Entry::Content => format!("component A() {{ <div>\n{code}\n</div> }}\n"),
        Entry::MatchArms => format!("component A() {{ match (a) {{\n{code}\n}} }}\n"),
        Entry::ConfigEntries => format!("config {{\n{code}\n}}\n"),
    }
}

#[test]
fn no_example_of_the_document_has_an_error_about_an_attribute_or_an_await() {
    // The check runs at all.
    let wrong = (Code::S206, 1, String::from("Authorize"));
    let found = wrong_words(ANY_FILE, "@Authorize\nfunction void f() { }\n");
    assert_eq!(found, [wrong]);
    let extracted = design_doc_examples(&workspace()).expect("the document");
    let (mut awaits, mut attributes, mut marked, mut later, mut nameless) = (0, 0, 0, 0, 0);
    let mut wrong = Vec::new();
    for example in &extracted.examples {
        let text = as_file(example);
        let named = path_of(&example.code);
        let path = named.unwrap_or(ANY_FILE);
        let root = parse_example_file(&file_path(path), &text).syntax();
        for element in root.descendants_with_tokens() {
            awaits += usize::from(element.kind() == SyntaxKind::KW_AWAIT);
            attributes += usize::from(element.kind() == SyntaxKind::ATTRIBUTE);
        }
        for error in wrong_words(path, &text) {
            let (code, _, at) = &error;
            let is_marked = text.contains("<!-- error: state inside a row -->");
            if is_marked && *code == Code::S208 && at == "editing" {
                marked += 1;
            } else if example.is_later() && *code == Code::S206 && at == "queue" {
                later += 1;
            } else if named.is_none() && *code == Code::F068 {
                // Nobody knows whether it's in the right file.
                nameless += 1;
            } else {
                wrong.push(format!("{} {error:?}\n{text}", example.start_line));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(marked, 1, "the example with state inside a row");
    assert_eq!(later, 2, "the examples of `@queue`, which ships later");
    assert_eq!(nameless, 1, "the raw route that doesn't name its file");
    println!("{awaits} awaits and {attributes} attributes");
    assert!(
        awaits >= 11 && attributes >= 300,
        "the examples have {awaits} awaits and {attributes} attributes, fewer than before"
    );
}
