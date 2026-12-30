//! Whole projects that look like real apps. Each folder of `apps/` is one, with its files as an app has
//! them, and together they use as much of the language as they can: every kind of file, declaration,
//! statement and attribute. A new project needs nothing but its folder.

use std::fmt::Write;
use std::fs;
use std::path::Path;

use laros_test_support::files_below;

use crate::errors_left::listed_for;
use crate::{ENDS, errors_of};

/// `text` with `end` after each line. A `"""` string has no comments, so one there would be its text.
fn with_line_ends(text: &str, end: &str) -> String {
    let in_string = if end.contains("<!--") { "\n" } else { end };
    let parts = text.split("\"\"\"").enumerate();
    let parts = parts.map(|(i, part)| part.replace('\n', if i % 2 == 0 { end } else { in_string }));
    parts.collect::<Vec<_>>().join("\"\"\"")
}

/// Each app: the name of its folder, and the path and the text of each of its files.
pub(crate) fn apps() -> Vec<(String, Vec<(String, String)>)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/correct_programs/apps");
    let apps = fs::read_dir(folder).expect("the folder of the apps");
    let mut apps: Vec<_> = apps.map(|app| app.expect("an app").path()).collect();
    apps.sort();
    // An image is a file an import can name, and nobody reads its bytes.
    let text = |file| String::from_utf8_lossy(&fs::read(file).expect("a file")).into_owned();
    apps.into_iter()
        .map(|app| {
            let files = files_below(&app).into_iter();
            let files = files.map(|(path, file)| (path, text(file))).collect();
            let name = app.file_name().expect("a name").to_string_lossy();
            (name.into_owned(), files)
        })
        .collect()
}

/// Those that wait on the list of `errors_left` stay out.
#[test]
fn no_app_has_an_error() {
    let mut found = String::new();
    for (app, files) in apps() {
        let listed = listed_for(&format!("apps/{app}"));
        for end in ENDS {
            let written: Vec<(&str, String)> = files
                .iter()
                .map(|(path, text)| {
                    // A package's saved types are JSON, which has no comments.
                    let is_no_json = path.ends_with(".json") && end.contains("<!--");
                    let end = if is_no_json { "\n" } else { end };
                    (path.as_str(), with_line_ends(text, end))
                })
                .collect();
            let errors = errors_of(&written);
            if errors.len() > listed {
                let errors = errors.join("\n  ");
                writeln!(found, "{app:?}, lines end {end:?}:\n  {errors}").expect("a string");
                break;
            }
        }
    }
    assert!(found.is_empty(), "{found}");
}
