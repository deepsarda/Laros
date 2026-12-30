//! The words that only a whole file is checked for, held against the document: the names of attributes
//! against its tables (Language specification → Attributes → The attributes), and both those and `await`
//! against every example it prints. The names stand in the compiler as a list, so one that's forgotten
//! there would refuse correct Laros.

use std::path::{Path, PathBuf};

use laros_db::{DbLocate, LarosDb};
use laros_diagnostics::{Code, Locate};
use laros_docs::{DocExample, Entry, choose_entry, design_doc_examples, read_design_doc};
use laros_hir::check_attributes;
use laros_syntax::{SyntaxKind, parse_example_file, validate_words};

use crate::project::file_path;
use crate::whole_files::line_of;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The names in the first column of the tables of attributes, like `length` of `` `@length(min:, max:)` ``.
fn documented_attributes(spec: &str) -> Vec<&str> {
    let start = spec.find("\n### The attributes\n").expect("the tables");
    let tables = &spec[start + 1..];
    let end = tables[1..].find("\n### ").expect("a section below them");
    let mut names: Vec<&str> = tables[..end]
        .lines()
        .filter_map(|line| line.strip_prefix("| `@")?.split(" | ").next())
        .flat_map(|cell| cell.split("`@"))
        .filter_map(|code| code.split(|c: char| !c.is_ascii_alphanumeric()).next())
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// The errors about words in the file `text`: each one's code, its line and what it stands at.
fn wrong_words(text: &str) -> Vec<(Code, usize, String)> {
    let path = file_path("lib/a.lr");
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

#[test]
fn every_attribute_in_the_documents_tables_is_one_of_the_compilers() {
    let spec = read_design_doc(&workspace()).expect("the document");
    let names = documented_attributes(&spec);
    assert!(
        names.len() >= 42,
        "the tables had 42 names, and have {}: {names:?}",
        names.len()
    );
    let missing: Vec<&str> = names
        .into_iter()
        .filter(|name| !wrong_words(&format!("@{name}\nfunction void f() {{ }}\n")).is_empty())
        .collect();
    assert_eq!(
        missing,
        Vec::<&str>::new(),
        "what the compiler doesn't have"
    );
    // The check runs at all.
    let wrong = (Code::S206, 1, String::from("Authorize"));
    assert_eq!(wrong_words("@Authorize\nfunction void f() { }\n"), [wrong]);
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
    let extracted = design_doc_examples(&workspace()).expect("the document");
    let (mut awaits, mut attributes, mut marked) = (0, 0, 0);
    let mut wrong = Vec::new();
    for example in &extracted.examples {
        let text = as_file(example);
        let root = parse_example_file(&file_path("lib/a.lr"), &text).syntax();
        for element in root.descendants_with_tokens() {
            awaits += usize::from(element.kind() == SyntaxKind::KW_AWAIT);
            attributes += usize::from(element.kind() == SyntaxKind::ATTRIBUTE);
        }
        for error in wrong_words(&text) {
            let (code, _, at) = &error;
            let is_marked = text.contains("<!-- error: state inside a row -->");
            if is_marked && *code == Code::S208 && at == "editing" {
                marked += 1;
            } else {
                wrong.push(format!("{} {error:?}\n{text}", example.start_line));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(marked, 1, "the example with state inside a row");
    println!("{awaits} awaits and {attributes} attributes");
    assert!(
        awaits >= 11 && attributes >= 300,
        "the examples have {awaits} awaits and {attributes} attributes, fewer than before"
    );
}
