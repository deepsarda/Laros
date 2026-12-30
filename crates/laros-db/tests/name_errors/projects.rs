//! A project as a test writes it, with the place of each error marked, and the errors that the database finds
//! in it.

use std::ops::Range;

use laros_base::FilePath;
use laros_db::{DbLocate, LarosDb};
use laros_diagnostics::{Anchor, Change, Code, Diagnostic, Message};

use crate::but_the_types::{found_but_the_types, shown_but_the_types};
use crate::edits::{as_replacements, bytes_of, with_rename, with_rewrites, with_safety};

/// One error as it's compared: where it is, then what it says, on a line each. An error at a
/// file as a whole, whose name is the mistake, has no range.
pub(crate) type Line = (String, Option<Range<u32>>, String);

/// A mark of a project: its file's path and text, and the range it marks there.
type Mark<'p> = (&'p str, String, Range<u32>);

/// The project `files`, and its marks in the order they open.
pub(crate) fn project<'p>(files: &[(&'p str, &str)]) -> (LarosDb, Vec<Mark<'p>>) {
    let mut db = LarosDb::default();
    let mut marks = Vec::new();
    for &(path, marked) in files {
        let (text, places) = unmark(marked);
        db.set_file(fp(path), text.as_str());
        for at in places {
            marks.push((path, text.clone(), at));
        }
    }
    (db, marks)
}

/// The errors of the project `files`, which `db` holds, but those of its types: each one about a name, and the
/// others that people see. They see [one for a line](shown_but_the_types), but what's tested here is which
/// names are found, and a line may look up several, or have another mistake beside them.
pub(crate) fn errors_of(db: &LarosDb, files: &[(&str, &str)]) -> Vec<Line> {
    errors_as(db, files, sentences)
}

/// [`errors_of`], each with what `says` gives for its message.
pub(crate) fn errors_as(
    db: &LarosDb,
    files: &[(&str, &str)],
    says: fn(&Message, &DbLocate<'_>) -> String,
) -> Vec<Line> {
    let mut found: Vec<Line> = Vec::new();
    for &(path, _) in files {
        // A file that's no Laros source, like a binding file, has no errors to ask for.
        let Some(file) = db.laros_file(&fp(path)) else {
            continue;
        };
        let (all, shown) = (found_but_the_types(db, file), shown_but_the_types(db, file));
        let is_name_error = |d: &Diagnostic| {
            let is_of_the_file =
                matches!(d.code(), Code::F057 | Code::F058 | Code::F059 | Code::F060);
            !d.repeats && !is_of_the_file && !d.code().as_str().starts_with('S')
        };
        let names = all.iter().filter(|&d| is_name_error(d));
        let others = shown.iter().filter(|&d| !is_name_error(d));
        let mut of_file: Vec<Line> = names.chain(others).map(|d| line_of(db, d, says)).collect();
        // What order the stages report in is tested with the queries; here an error is known by
        // its place. An outer one comes before those inside it, as its mark does.
        let start = |at: &Option<Range<u32>>| at.as_ref().map(|at| at.start);
        let end = |at: &Option<Range<u32>>| at.as_ref().map(|at| at.end);
        of_file.sort_by(|(_, a, said_a), (_, b, said_b)| {
            (start(a), end(b), said_a).cmp(&(start(b), end(a), said_b))
        });
        found.extend(of_file);
    }
    found
}

pub(crate) fn line_of(
    db: &LarosDb,
    d: &Diagnostic,
    says: fn(&Message, &DbLocate<'_>) -> String,
) -> Line {
    let locate = DbLocate::new(db);
    let bytes = |anchor: &Anchor| bytes_of(&locate, anchor);
    assert_eq!(d.chain.as_ref(), &[], "{:?} has a chain", d.code());
    let at = (!matches!(d.anchor, Anchor::File(_))).then(|| bytes(&d.anchor));
    let rename = d.edit.as_ref().and_then(|edit| match &edit.changes[..] {
        [Change::Rename { file, to }] => {
            assert_eq!(Some(file), d.anchor.file());
            Some(to.as_str())
        }
        _ => None,
    });
    let text_edit = d.edit.as_ref().filter(|_| rename.is_none());
    let rewrites = text_edit.map_or_else(Vec::new, |edit| {
        let file = d.anchor.file().expect("an error in a file");
        let source = db.source_file(file).expect("its file").text(db);
        // A name with the wrong letter gets the right one wherever it's used. Here, it's the one at the error.
        let is_told = |change: &&Change| {
            d.code() != Code::S106 || matches!(change, Change::Text { at, .. } if *at == d.anchor)
        };
        let changes: Vec<Change> = edit.changes.iter().filter(is_told).cloned().collect();
        as_replacements(&source, &changes, |changed| {
            assert_eq!(changed.file(), Some(file));
            bytes(changed)
        })
    });
    let file = d.anchor.file().expect("an error in a file");
    let words = with_rewrites(says(&d.message, &locate), &rewrites, at.as_ref());
    let words = with_rename(words, rename);
    let words = with_safety(words, d.edit.as_ref().is_some_and(|edit| !edit.safe));
    (file.to_string(), at, words)
}

/// What `message` says, with its code.
pub(crate) fn sentences(message: &Message, locate: &DbLocate<'_>) -> String {
    in_full(message.code(), &message.text(locate), &message.help(locate))
}

/// An error's code and its sentences.
pub(crate) fn in_full(code: Code, message: &str, fix: &str) -> String {
    format!("{code:?}: {message}\n{fix}")
}

/// `marked` without its marks, and the range each of them marks, in the order they open.
pub(crate) fn unmark(marked: &str) -> (String, Vec<Range<u32>>) {
    let mut text = String::new();
    let mut places: Vec<Range<u32>> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for c in marked.chars() {
        let here = u32::try_from(text.len()).expect("a short text");
        match c {
            '«' => {
                open.push(places.len());
                places.push(here..here);
            }
            '»' => places[open.pop().expect("a mark to close")].end = here,
            _ => text.push(c),
        }
    }
    assert!(open.is_empty(), "a mark isn't closed: {marked}");
    (text, places)
}

pub(crate) fn fp(path: &str) -> FilePath {
    FilePath::new(path).expect("valid test path")
}
