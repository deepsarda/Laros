//! The properties checked on every project, beyond each stage's own (see [`crate::pipeline`]):
//! the same project gives the same answers and the same report however it's loaded, and a
//! comment line appended to a file changes neither.

use laros_base::FilePath;
use laros_db::LarosDb;
use laros_test_support::fuzz::{Exercised, Failure, Input};

use crate::pipeline::{Order, ProjectFile, database, is_clean, observe};
use crate::raw_bytes::{FROM_BYTES, check_bad_bytes_reported, unescape};

/// The comment appended to a file: a line of its own, after everything else.
const APPENDED_COMMENT: &str = "\n<!-- an unrelated note, appended -->\n";

/// Checks every property on the project `input` holds, each text at the path its label names.
pub(crate) fn check_project(input: &Input) -> Result<Exercised, Failure> {
    let files: Vec<ProjectFile> = input.files.iter().map(project_file).collect();
    let mut exercised = vec!["every stage"];
    if files.len() > 1 {
        exercised.push("several files");
    }
    if files.iter().any(|file| file.bytes.is_some()) {
        exercised.push("a file read from bytes that aren't UTF-8");
    }

    let mut db = database(&files, Order::Forward);
    let first = observe(&db, &files)?;
    if first.placed_check.is_empty() {
        exercised.push("no diagnostics");
    } else {
        exercised.push("diagnostics placed and printed");
    }
    if first.has_an_error_of_the_graph() {
        exercised.push("an error of the graph");
    }
    if !first.of_app.is_empty() {
        exercised.push("an error found over the whole app");
    }
    if check_bad_bytes_reported(&files, &first)? {
        exercised.push("S001 for a Laros file read from bad bytes");
    }

    let again = observe(&database(&files, Order::Backward), &files)?;
    if let Some(difference) = first.difference(&again) {
        return Err(Failure::new(
            "deterministic",
            format!(
                "a second database, its files set in reverse, gives {} differently",
                difference.what
            ),
            difference.detail,
        ));
    }

    // Nothing before the comment moves, so even the source maps stay as they are.
    if let Some(appended) = append_to_clean_file(&mut db, &files) {
        exercised.push("a comment appended to a clean file");
        let edited = observe(&db, &appended)?;
        if let Some(difference) = first.difference(&edited) {
            return Err(Failure::new(
                "stable under an appended comment",
                format!(
                    "appending a comment line to a file changes {}",
                    difference.what
                ),
                difference.detail,
            ));
        }
    }
    Ok(exercised)
}

/// The file `label` names, holding `text`: a file set from bytes when its label ends with
/// [`FROM_BYTES`].
pub(crate) fn project_file((label, text): &(String, String)) -> ProjectFile {
    let (path, bytes) = match label.strip_suffix(FROM_BYTES) {
        Some(path) => (path, Some(unescape(text))),
        None => (label.as_str(), None),
    };
    let path = FilePath::new(path).unwrap_or_else(|e| panic!("{path:?}: {e:?}"));
    // Each broken sequence one U+FFFD, as the WHATWG decoder reads it.
    let text = bytes.as_deref().map_or_else(
        || text.clone(),
        |bytes| String::from_utf8_lossy(bytes).into_owned(),
    );
    ProjectFile { path, text, bytes }
}

/// Appends [`APPENDED_COMMENT`] to the first Laros file with no syntax errors, in path order,
/// as an edit to `db`, and returns the project's files after it; `None` when every file has
/// syntax errors. In a file with one, the comment could close or continue what's unclosed. A
/// file set from bytes is left alone: setting its text would drop its broken bytes.
fn append_to_clean_file(db: &mut LarosDb, files: &[ProjectFile]) -> Option<Vec<ProjectFile>> {
    let mut sorted: Vec<&ProjectFile> = files.iter().filter(|f| f.bytes.is_none()).collect();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    let mut paths = sorted.into_iter().map(|file| &file.path);
    let path = paths.find(|path| is_clean(db, path))?.clone();
    let mut files = files.to_vec();
    let file = files.iter_mut().find(|f| f.path == path)?;
    file.text.push_str(APPENDED_COMMENT);
    db.set_file(path, file.text.as_str());
    Some(files)
}
