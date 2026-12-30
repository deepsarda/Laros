//! What the compiler does with the table of words from other languages (`docs/errors.md`, How a message
//! is tested): each row in every place where its word can stand, correct code with the same words, and
//! programs written as the messages say. The names are here, and the signs in `signs`.
//!
//! The words, and what the compiler says of each, come from the table itself, so a new row is tested with
//! all others. What the rows say is in the snapshot of `laros-diagnostics`, and programs for each word are
//! in `laros-test-support`.

#[path = "../name_errors/but_the_types.rs"]
mod but_the_types;
mod examples;
mod in_a_match;
mod longest_path;
mod lookalikes;
mod packages_nobody_needs;
mod places;
mod question_mark_behind_a_name;
mod quick_fixes;
mod signs;

use std::fmt;
use std::ops::Range;

use laros_base::{FilePath, TextRange};
use laros_db::{DbLocate, LarosDb, LarosFile, front_end_diagnostics};
use laros_diagnostics::{
    Anchor, Change, Code, Diagnostic, Locate, Message, NoSource, Place as Beside,
    messages::F007,
    words::{Place, RowId, WordRow, all},
};

use but_the_types::shown_but_the_types;

/// A file's path and its text.
type File<'f> = (&'f str, &'f str);

/// An error of a file, and the file as its quick fix leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    code: Code,
    /// What it marks. `None`: the whole file.
    range: Option<Range<usize>>,
    /// What's wrong, and what to do.
    said: [String; 2],
    fixed: Option<Fixed>,
}

/// A file as a quick fix leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fixed {
    text: String,
    /// Whether it's surely what the reader meant.
    safe: bool,
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [wrong, to_do] = &self.said;
        write!(f, "{} at {:?}: {wrong} | {to_do}", self.code, self.range)?;
        match &self.fixed {
            Some(Fixed { text, safe }) => write!(f, " | safe: {safe}, fixed: {text:?}"),
            None => Ok(()),
        }
    }
}

fn file_path(path: &str) -> FilePath {
    FilePath::new(path).expect("a valid path")
}

/// The errors of the first of `files`, by place. The others have none.
#[track_caller]
fn errors_of(files: &[File<'_>]) -> Vec<Found> {
    errors_by(files, |db, file| front_end_diagnostics(db, file).to_vec())
}

/// The errors of the first of `files` that people see, one for a line, but those of its types. The others
/// have none.
#[track_caller]
fn shown_in(files: &[File<'_>]) -> Vec<Found> {
    errors_by(files, shown_but_the_types)
}

#[track_caller]
fn errors_by(
    files: &[File<'_>],
    diagnostics: impl Fn(&LarosDb, LarosFile) -> Vec<Diagnostic>,
) -> Vec<Found> {
    let mut db = LarosDb::default();
    for (path, text) in files {
        db.set_file(file_path(path), *text);
    }
    let locate = DbLocate::new(&db);
    let mut errors = Vec::new();
    for (n, (path, text)) in files.iter().enumerate() {
        // A picture beside it isn't one.
        let Some(file) = db.laros_file(&file_path(path)) else {
            assert_ne!(n, 0, "{path} isn't a Laros file");
            continue;
        };
        let found = diagnostics(&db, file);
        let mut found: Vec<Found> = found.iter().map(|d| found_in(text, d, &locate)).collect();
        if n == 0 {
            found.sort_by_key(|error| error.range.as_ref().map(|range| range.start));
            errors = found;
        } else {
            let said: Vec<String> = found.iter().map(ToString::to_string).collect();
            assert!(said.is_empty(), "{path} beside it has {said:?}:\n{text}");
        }
    }
    errors
}

/// The errors for a name that's declared nowhere and that no row is about.
const NOWHERE: [&str; 3] = ["F007.unknown", "F007.unknown-or-a-text", "F007.function"];

fn found_in(text: &str, error: &Diagnostic, locate: &DbLocate<'_>) -> Found {
    let bytes = |at: &Anchor| -> Option<Range<usize>> {
        let range = locate.range(at)?;
        Some(range.start().into()..range.end().into())
    };
    assert_eq!(error.chain.as_ref(), &[], "{:?} has a chain", error.code());
    assert_eq!(error.more, 0, "{:?} counts others", error.code());
    let fixed = error.edit.as_ref().map(|edit| {
        let mut changes: Vec<(Range<usize>, &str)> = edit
            .changes
            .iter()
            .map(|change| {
                let Change::Text { at, place, text } = change else {
                    panic!("the edit changes no text: {error:?}");
                };
                assert_eq!(at.file(), error.anchor.file(), "an edit of another file");
                let range = bytes(at).expect("a change has a place");
                let range = match place {
                    Beside::Before => range.start..range.start,
                    Beside::After => range.end..range.end,
                    Beside::Replace => range,
                };
                (range, &text[..])
            })
            .collect();
        // From the last one, so that the places of the others stay as they are.
        changes.sort_by_key(|(range, _)| range.start);
        let mut fixed = text.to_owned();
        for (range, new) in changes.into_iter().rev() {
            fixed.replace_range(range, new);
        }
        Fixed {
            text: fixed,
            safe: edit.safe,
        }
    });
    let range = bytes(&error.anchor);
    // How such a name is used tells what to do about it, and `name_errors` tests that. Here it only matters
    // that it has no row.
    if NOWHERE.contains(&&*error.message.name())
        && let Some(range) = range
    {
        return undeclared(&text[range.clone()], range);
    }
    Found {
        code: error.code(),
        range,
        said: [error.message.text(locate), error.message.help(locate)],
        fixed,
    }
}

/// `marked` without its `«` and `»`, and the ranges between them, in order.
fn unmarked(marked: &str) -> (String, Vec<Range<usize>>) {
    let mut text = String::with_capacity(marked.len());
    let mut marks: Vec<Range<usize>> = Vec::new();
    let mut start = None;
    for c in marked.chars() {
        match c {
            '«' => assert_eq!(
                start.replace(text.len()),
                None,
                "a mark in a mark: {marked}"
            ),
            '»' => marks.push(start.take().expect("a mark to close")..text.len()),
            c => text.push(c),
        }
    }
    assert_eq!(start, None, "a mark isn't closed: {marked}");
    (text, marks)
}

/// The error that the table has in `row` for `word`, at `range`, with the row's own quick fix in `text`.
/// That's safe only where the row says one thing to do.
fn error_of_row(row: RowId, word: &str, text: &str, range: Range<usize>) -> Found {
    let error = without_fix(row, word, range.clone());
    let fixed = row.row().swapped(word).map(|written| {
        let mut fixed = text.to_owned();
        fixed.replace_range(range, &written);
        Fixed {
            text: fixed,
            safe: row.row().help.len() == 1,
        }
    });
    Found { fixed, ..error }
}

/// The same error where nothing can be swapped.
fn without_fix(row: RowId, word: &str, range: Range<usize>) -> Found {
    let at = Anchor::Syntax {
        file: file_path("lib/any.lr"),
        range: TextRange::new(offset(range.start), offset(range.end)),
    };
    let error = Diagnostic::of_word(row, word, at);
    Found {
        code: error.code(),
        range: Some(range),
        said: [error.message.text(&NoSource), error.message.help(&NoSource)],
        fixed: None,
    }
}

fn offset(at: usize) -> laros_base::TextSize {
    u32::try_from(at).expect("a short text").into()
}

/// The error for a name that's declared nowhere and that no row is about there.
fn undeclared(name: &str, range: Range<usize>) -> Found {
    let says = Message::from(F007::Unknown { name });
    Found {
        code: says.code(),
        range: Some(range),
        said: [says.text(&NoSource), says.help(&NoSource)],
        fixed: None,
    }
}

/// The error for a name that's declared nowhere, where the library has `near`, with the quick fix that
/// writes that. It's a guess, so it isn't safe.
fn undeclared_near(near: &str, name: &str, text: &str, range: Range<usize>) -> Found {
    let says = Message::from(F007::Near { name, near });
    let mut fixed = text.to_owned();
    fixed.replace_range(range.clone(), near);
    Found {
        code: says.code(),
        range: Some(range),
        said: [says.text(&NoSource), says.help(&NoSource)],
        fixed: Some(Fixed {
            text: fixed,
            safe: false,
        }),
    }
}

/// Every word of the rows at `place`, with its row.
fn words_at(place: Place) -> impl Iterator<Item = (RowId, &'static WordRow, &'static str)> {
    all()
        .filter(move |(_, row)| row.place == place)
        .flat_map(|(id, row)| row.words.iter().map(move |word| (id, row, *word)))
}

/// What's wrong in the programs of a test, so that one run tells of every one.
#[derive(Debug, Default)]
struct Wrong(Vec<String>);

impl Wrong {
    /// Notes when the first of `files` has other errors than `expected`.
    #[track_caller]
    fn check(&mut self, files: &[File<'_>], expected: &[Found]) {
        self.compare(files, &errors_of(files), expected);
    }

    /// Notes when people see other errors in `file` than `expected`.
    #[track_caller]
    fn check_shown(&mut self, file: File<'_>, expected: &[Found]) {
        self.compare(&[file], &shown_in(&[file]), expected);
    }

    fn compare(&mut self, files: &[File<'_>], found: &[Found], expected: &[Found]) {
        if found == expected {
            return;
        }
        let list = |errors: &[Found]| -> String {
            let lines: Vec<String> = errors
                .iter()
                .map(|error| format!("    {error}\n"))
                .collect();
            if lines.is_empty() {
                String::from("    none\n")
            } else {
                lines.concat()
            }
        };
        let (path, text) = files[0];
        self.0.push(format!(
            "{path}: {}\n  has\n{}  and not\n{}",
            text.trim_end(),
            list(found),
            list(expected)
        ));
    }

    /// Notes when the first of `files` has an error.
    #[track_caller]
    fn check_correct(&mut self, files: &[File<'_>]) {
        self.check(files, &[]);
    }
}

/// Runs `check`, and fails with all that it noted.
#[track_caller]
fn assert_all(check: impl FnOnce(&mut Wrong)) {
    let mut wrong = Wrong::default();
    check(&mut wrong);
    let Wrong(programs) = wrong;
    let shown: Vec<&str> = programs.iter().take(40).map(String::as_str).collect();
    assert!(
        programs.is_empty(),
        "{} of the programs:\n{}",
        programs.len(),
        shown.join("\n")
    );
}
