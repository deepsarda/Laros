//! Whole projects that look like real apps. Each folder of `apps/` is one, with its files as an app has
//! them, and together they use as much of the language as they can: every kind of file, declaration,
//! statement and attribute. A new project needs nothing but its folder.

use std::fmt::Write;
use std::fs;
use std::path::Path;

use crate::{ENDS, errors_of};

/// Adds every file below `folder`, by its path from the project's root: `before`, and the rest.
fn add_files(folder: &Path, before: &str, files: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(folder).expect("a folder") {
        let entry = entry.expect("a file or a folder");
        let name = entry.file_name().into_string().expect("a name in UTF-8");
        if entry.path().is_dir() {
            add_files(&entry.path(), &format!("{before}{name}/"), files);
        } else {
            // An image is a file an import can name, and nobody reads its bytes.
            let bytes = fs::read(entry.path()).expect("a file");
            files.push((
                format!("{before}{name}"),
                String::from_utf8_lossy(&bytes).into_owned(),
            ));
        }
    }
}

/// `text` with `end` after each line. A `"""` string has no comments, so one there would be its text.
fn with_line_ends(text: &str, end: &str) -> String {
    let in_string = if end.contains("<!--") { "\n" } else { end };
    let parts = text.split("\"\"\"").enumerate();
    let parts = parts.map(|(i, part)| part.replace('\n', if i % 2 == 0 { end } else { in_string }));
    parts.collect::<Vec<_>>().join("\"\"\"")
}

#[test]
fn no_app_has_an_error() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/correct_programs/apps");
    let apps = fs::read_dir(folder).expect("the folder of the apps");
    let mut apps: Vec<_> = apps.map(|app| app.expect("an app").path()).collect();
    apps.sort();
    let mut found = String::new();
    for app in apps {
        let mut files = Vec::new();
        add_files(&app, "", &mut files);
        files.sort();
        for end in ENDS {
            let written: Vec<(&str, String)> = files
                .iter()
                .map(|(path, text)| (path.as_str(), with_line_ends(text, end)))
                .collect();
            let errors = errors_of(&written);
            if !errors.is_empty() {
                let app = app.file_name().expect("a name");
                let errors = errors.join("\n  ");
                writeln!(found, "{app:?}, lines end {end:?}:\n  {errors}").expect("a string");
                break;
            }
        }
    }
    assert!(found.is_empty(), "{found}");
}
