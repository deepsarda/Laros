//! What's said about markup that a browser builds in another way than it's written: each sentence, the place that it
//! stands at, and what `laros fix` writes (Language specification → Markup → Tags, rules 9 and 10, and Compiler → The
//! parse-back check → The messages).
//!
//! - `in_one_component.rs`: each sentence about markup that one component writes.
//! - `where_two_meet.rs`: the same where a component, a function or a constant is shown, and for what's handed over.
//! - `rows_that_laros_fix_wraps.rs`: rows without a `<tbody>`, with the text once `laros fix` has written it.
//! - `correct_markup.rs`: everyday markup without any error, also where two components meet.

mod correct_markup;
mod in_one_component;
mod rows_that_laros_fix_wraps;
mod where_two_meet;

use std::cmp::Reverse;
use std::ops::Range;

use laros_base::FilePath;
use laros_db::{DbLocate, LarosDb, shown_diagnostics};
use laros_diagnostics::messages::H003;
use laros_diagnostics::{Change, Diagnostic, Locate, Message, Place};

use crate::shown::component;

/// A mistake in the content of a component, with a `«…»` around the place of each error, what each says, and the
/// correct markup that looks most like it.
type Row<'t> = (&'t str, Vec<Message>, &'t str);

type File<'t> = (&'t str, String);

/// An error with its place in its file.
struct Placed {
    path: String,
    at: Range<usize>,
    error: Diagnostic,
}

/// A page for each address that the markup links to, since a link to nothing is an error of its own.
const PAGES: [(&str, &str); 2] = [
    ("routes/page.lr", "page Home() { <p>a</p> }\n"),
    (
        "routes/[...path]/page.lr",
        "page Other(List<string> path) { <p>a</p> }\n",
    ),
];

fn project(files: &[File<'_>]) -> LarosDb {
    let mut db = LarosDb::default();
    for (path, text) in PAGES {
        db.set_file(path_of(path), text);
    }
    for (path, text) in files {
        db.set_file(path_of(path), text.clone());
    }
    db
}

fn path_of(path: &str) -> FilePath {
    FilePath::new(path).expect("a valid path")
}

/// The errors that people see in a project, by their files and places.
fn errors_in(db: &LarosDb, files: &[File<'_>]) -> Vec<Placed> {
    let locate = DbLocate::new(db);
    let mut all = Vec::new();
    for (path, text) in files {
        let file = db.laros_file(&path_of(path)).expect("a Laros file");
        let mut placed: Vec<Placed> = shown_diagnostics(db, file)
            .into_iter()
            .map(|error| {
                let range = locate.range(&error.anchor);
                let at = range.map_or(0..text.len(), |it| it.start().into()..it.end().into());
                let path = (*path).to_owned();
                Placed { path, at, error }
            })
            .collect();
        placed.sort_by_key(|it| (it.at.start, Reverse(it.at.end)));
        all.extend(placed);
    }
    all
}

/// `text` without its `«` and `»`, and what stood between each pair.
fn unmarked(text: &str) -> (String, Vec<Range<usize>>) {
    let (mut plain, mut places) = (String::new(), Vec::new());
    let mut pieces = text.split('«');
    plain += pieces.next().unwrap_or_default();
    for piece in pieces {
        let (inside, behind) = piece.split_once('»').expect("a `»` behind each `«`");
        let start = plain.len();
        plain += inside;
        places.push(start..plain.len());
        plain += behind;
    }
    (plain, places)
}

fn line(path: &str, at: &Range<usize>, text: &str, message: &Message, db: &LarosDb) -> String {
    let (locate, code) = (DbLocate::new(db), message.code());
    let (says, help) = (message.text(&locate), message.help(&locate));
    let help = help.replace('\n', "\n      ");
    format!(
        "  {path}, {}: `{}`\n    {code}: {says}\n      {help}\n",
        at.start,
        text.get(at.clone()).unwrap_or("no place")
    )
}

/// What `laros fix` makes of the files: the changes of each error that it may make on its own.
fn after_laros_fix(db: &LarosDb, files: &[File<'_>], errors: &[Placed]) -> Vec<String> {
    let locate = DbLocate::new(db);
    let edits = errors.iter().filter_map(|it| it.error.edit.as_ref());
    let changes: Vec<&Change> = edits
        .filter(|edit| edit.safe)
        .flat_map(|edit| &edit.changes)
        .collect();
    let in_file = |(path, text): &File<'_>| {
        let mut writes = Vec::new();
        for change in &changes {
            let Change::Text { at, place, text } = change else {
                panic!("no file gets another name: {change:?}");
            };
            if at.file() != Some(&path_of(path)) {
                continue;
            }
            let range = locate.range(at).expect("the place of a change");
            let (start, end) = (range.start().into(), range.end().into());
            let range: Range<usize> = match place {
                Place::Before => start..start,
                Place::After => end..end,
                Place::Replace => start..end,
            };
            writes.push((range, text));
        }
        writes.sort_by_key(|(range, _)| Reverse(range.start));
        let mut text = text.clone();
        for (range, written) in writes {
            text.replace_range(range, written);
        }
        text
    };
    files.iter().map(in_file).collect()
}

/// What's different between the errors of a project and `says`, one for each `«…»` in its files, and between its files
/// once `laros fix` is through and `fixed`. Without `fixed`, no error has a change to make.
fn difference(files: &[File<'_>], says: &[Message], fixed: Option<&[String]>) -> Option<String> {
    let (mut plain, mut places): (Vec<File<'_>>, Vec<_>) = (Vec::new(), Vec::new());
    for (nth, (path, text)) in files.iter().enumerate() {
        let (text, marks) = unmarked(text);
        plain.push((path, text));
        places.extend(marks.into_iter().map(|at| (nth, at)));
    }
    assert_eq!(
        places.len(),
        says.len(),
        "a place for each error: {files:?}"
    );
    let db = project(&plain);
    let errors = errors_in(&db, &plain);
    let expected = places.iter().zip(says).map(|((nth, at), message)| {
        let (path, text) = &plain[*nth];
        line(path, at, text, message, &db)
    });
    let expected: String = expected.collect();
    let found = errors.iter().map(|it| {
        let file = plain.iter().find(|(path, _)| *path == it.path);
        let (path, text) = file.expect("a file of the project");
        line(path, &it.at, text, &it.error.message, &db)
    });
    let found: String = found.collect();
    if found != expected {
        return Some(format!("  expected:\n{expected}\n  found:\n{found}"));
    }
    let Some(fixed) = fixed else {
        let has_edit = errors.iter().any(|it| it.error.edit.is_some());
        return has_edit.then(|| String::from("  has a change that `laros fix` makes"));
    };
    let written = after_laros_fix(&db, &plain, &errors);
    (written != fixed).then(|| format!("  after `laros fix`:\n{}", written.join("\n")))
}

/// The declarations of a row, and the component that has its markup.
fn file_with(declarations: &str, markup: &str) -> File<'static> {
    let shown = component(markup);
    (
        "components/shown.component.lr",
        format!("{declarations}\n{shown}"),
    )
}

fn wrong_rows(declarations: &str, rows: &[Row<'_>], is_fixed: bool) -> Vec<String> {
    let mut wrong = Vec::new();
    for (mistake, says, right) in rows {
        assert!(!says.is_empty(), "no error in {mistake}");
        let mended = file_with(declarations, right);
        let fixed = [mended.1.clone()];
        let fixed = is_fixed.then_some(&fixed[..]);
        let mistake_in = [file_with(declarations, mistake)];
        if let Some(difference) = difference(&mistake_in, says, fixed) {
            wrong.push(format!("{mistake}\n{difference}"));
        }
        if let Some(difference) = difference(&[mended], &[], None) {
            wrong.push(format!("{right}\n  is right\n{difference}"));
        }
    }
    wrong
}

#[track_caller]
fn assert_none(wrong: &[String]) {
    assert!(
        wrong.is_empty(),
        "{} are wrong:\n\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Checks all errors of each mistake, none of which `laros fix` mends, and that the right markup has none. The
/// `declarations` stand above the component that each row is the content of.
#[track_caller]
fn assert_said(declarations: &str, rows: &[Row<'_>]) {
    assert_none(&wrong_rows(declarations, rows, false));
}

/// The same for mistakes that `laros fix` mends: it writes the right markup, letter by letter.
#[track_caller]
fn assert_fixed(declarations: &str, rows: &[Row<'_>]) {
    assert_none(&wrong_rows(declarations, rows, true));
}

/// Checks that each markup has no error at all.
#[track_caller]
fn assert_right(declarations: &str, rows: &[&str]) {
    let wrong = rows.iter().filter_map(|markup| {
        let difference = difference(&[file_with(declarations, markup)], &[], None)?;
        Some(format!("{markup}\n{difference}"))
    });
    assert_none(&wrong.collect::<Vec<_>>());
}

/// "This `<ul>` can't go in the `<p>` around it", for a tag that stands in a paragraph.
fn in_a_paragraph(tag: &str) -> Message {
    H003::Paragraph {
        what: format!("This `<{tag}>`"),
        around: "the `<p>` around it",
        it: format!("the `<{tag}>`"),
        paragraph: "the `<p>`",
    }
    .into()
}
