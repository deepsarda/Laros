//! What a test says about a project: which errors it has, or that it has none.

use laros_diagnostics::{
    Message, NoSource,
    messages::{F007, F034},
    words,
};

use crate::Expected;
use crate::common_errors::of_row;
use crate::projects::{Line, errors_of, project, unmark};

/// Asserts that the project `files`, each a path and its marked text, has the errors `expected`
/// and no other: one at each mark, the files in the order they're given and each one's marks in
/// the order they open.
#[track_caller]
pub(crate) fn assert_errors(files: &[(&str, &str)], expected: &[Expected]) {
    let (found, expected) = compare(files, expected);
    assert_eq!(found, expected);
}

/// [`assert_errors`], where `misnamed`, a path of `files` and its error, has that error at the
/// file itself too.
#[track_caller]
pub(crate) fn assert_errors_and_misnamed(
    files: &[(&str, &str)],
    misnamed: (&str, &Expected),
    expected: &[Expected],
) {
    let (found, mut expected) = compare(files, expected);
    let (path, e) = misnamed;
    // Before the errors inside the file, and after those of the files before it.
    let order = |path: &str| files.iter().position(|(file, _)| *file == path);
    let at = expected.partition_point(|(file, ..)| order(file) < order(path));
    expected.insert(at, (String::from(path), None, e.said_of_a_file()));
    assert_eq!(found, expected);
}

/// The errors the project `files` has, and `expected` at its marks, both as [`assert_errors`]
/// compares them.
#[track_caller]
pub(crate) fn compare(files: &[(&str, &str)], expected: &[Expected]) -> (Vec<Line>, Vec<Line>) {
    let (db, marks) = project(files);
    assert_eq!(marks.len(), expected.len(), "a mark for each error");
    let expected: Vec<Line> = marks
        .into_iter()
        .zip(expected)
        .map(|((path, text, at), e)| {
            let said = e.said_at(&text, &at);
            (String::from(path), Some(at), said)
        })
        .collect();
    (errors_of(&db, files), expected)
}

/// Asserts that each name marked in the project `files` is reported there as declared nowhere, and
/// that the project has no other error.
///
/// Some names are never reported, whatever declares them: the standard library's, like `todo`, and
/// a capitalized value's, like `MAX_SIZE`, which may be a case and waits for its type. A test whose
/// program uses one can't tell whether its declaration counts, so it runs that program without the
/// declaration too, with this.
#[track_caller]
pub(crate) fn assert_undeclared(files: &[(&str, &str)]) {
    let (db, marks) = project(files);
    assert_ne!(marks.len(), 0, "a name to report");
    // What a name could have meant is told by the names beside it, so the fix isn't compared.
    let found: Vec<Line> = errors_of(&db, files)
        .into_iter()
        .map(|(path, at, said)| (path, at, first_line(&said)))
        .collect();
    let says = |message: Message| format!("{:?}: {}", message.code(), message.text(&NoSource));
    let expected: Vec<Line> = marks
        .into_iter()
        .enumerate()
        .map(|(n, (path, text, at))| {
            let marked = &text[at.start as usize..at.end as usize];
            // The error of a type that nothing declares is at its type arguments too.
            let end = marked.find(|c: char| !c.is_alphanumeric() && c != '_');
            let name = &marked[..end.unwrap_or(marked.len())];
            // A value's or a tag's, a type's, a dotted type's, and the same for a name or a type that
            // React or another language has, and for a word of Laros's own that's called.
            let mut as_each_kind = vec![
                says(F007::Unknown { name }.into()),
                says(F007::Function { name }.into()),
                says(F007::Component { name }.into()),
                says(F007::Tag { name }.into()),
                says(variable_to_make(name)),
                says(F034::Unknown { name }.into()),
                says(F034::NothingImported { name }.into()),
                says(F034::BehindWhere { name }.into()),
            ];
            let of_a_word = [
                words::Place::Element,
                words::Place::Name,
                words::Place::CalledName,
                words::Place::CalledWord,
                words::Place::Type,
            ];
            as_each_kind.extend(of_a_word.into_iter().filter_map(|place| {
                let row = of_row(name, place)?;
                Some(format!("{:?}: {}", row.code, row.message))
            }));
            let kind = as_each_kind
                .iter()
                .position(|said| found.get(n).is_some_and(|(.., found)| found == said));
            let said = as_each_kind[kind.unwrap_or(0)].clone();
            (String::from(path), Some(at), said)
        })
        .collect();
    assert_eq!(found, expected);
}

/// `F007`, for a `name` that a line gives a value to and nothing makes.
pub(crate) fn variable_to_make(name: &str) -> Message {
    let (r#type, value) = ("number", "0");
    F007::NewVariable {
        name,
        r#type,
        value,
    }
    .into()
}

/// Asserts that `written` has the errors `expected` in the `§` of the file `text`, and that the names
/// marked in `used`, which stands in its `¤`, are known by it alone: with `without` in its place each
/// of them is [declared nowhere](assert_undeclared).
#[track_caller]
pub(crate) fn assert_declares(
    (path, text): (&str, &str),
    (written, without): (&str, &str),
    used: &str,
    expected: &[Expected],
) {
    let file = |declaration: &str, used: &str| text.replace('§', declaration).replace('¤', used);
    let declared = file(written, &unmark(used).0);
    println!("{declared}");
    assert_errors(&[(path, &declared)], expected);
    assert_undeclared(&[(path, &file(without, used))]);
}

/// Asserts that the project `files`, where nothing declares `name`, has `times` errors, and that each
/// is about that name.
#[track_caller]
pub(crate) fn assert_reported(files: &[(&str, &str)], name: &str, times: usize) {
    let (db, _) = project(files);
    let found: Vec<String> = errors_of(&db, files)
        .iter()
        .map(|(.., said)| first_line(said))
        .collect();
    let names_it = |said: &String| {
        let mut words = said.split(|c: char| !c.is_alphanumeric() && c != '_');
        words.any(|word| word == name)
    };
    assert!(
        found.len() == times && found.iter().all(names_it),
        "{name}, {times} times in {files:?}: {found:?}"
    );
}

fn first_line(said: &str) -> String {
    said.lines().next().map(String::from).unwrap_or_default()
}

/// Asserts that no file of the project has an error.
#[track_caller]
pub(crate) fn assert_no_errors(files: &[(&str, &str)]) {
    assert_errors(files, &[]);
}
