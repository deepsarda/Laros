//! The errors of a project, each with its place, what it says, and what its quick fix changes.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Range, RangeInclusive};

use laros_base::FilePath;
use laros_db::{DbLocate, LarosDb, shown_diagnostics};
use laros_diagnostics::{Arg, Change, Diagnostic, Edit, Locate, Place};
use laros_test_support::programs::{Message, Project};

/// An error of a project.
pub(crate) struct Found {
    pub(crate) path: String,
    /// What it marks. `None`: the whole file.
    pub(crate) range: Option<Range<usize>>,
    /// The lines of what it marks, from 1.
    pub(crate) lines: Option<RangeInclusive<usize>>,
    pub(crate) wrong: String,
    pub(crate) write: String,
    /// The name of what it says. `None`: it's no word of another language, and the compiler has no
    /// names for its other messages yet.
    pub(crate) message: Option<Message>,
    /// What the quick fix changes.
    fix: Option<Vec<InPlace>>,
    code: &'static str,
    marked: String,
}

/// One change of a quick fix.
#[derive(Clone)]
enum InPlace {
    Text {
        path: String,
        range: Range<usize>,
        text: String,
    },
    Rename {
        path: String,
        to: String,
    },
}

impl Found {
    /// Whether what it marks is on one of `lines` in the file `path`, at least in part.
    pub(crate) fn is_on(&self, path: &str, lines: &RangeInclusive<usize>) -> bool {
        let overlaps =
            |own: &RangeInclusive<usize>| own.start() <= lines.end() && lines.start() <= own.end();
        self.path == path && self.lines.as_ref().is_some_and(overlaps)
    }
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            path,
            code,
            marked,
            wrong,
            write,
            ..
        } = self;
        match &self.lines {
            Some(lines) => write!(f, "{code} at {marked:?} ({path}:{}): ", lines.start())?,
            None => write!(f, "{code} ({path}): ")?,
        }
        write!(f, "{wrong} | {write}")
    }
}

/// The line of `text` that the byte `at` is on, from 1.
pub(crate) fn line_at(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// The errors of `project` that people see, by its files and then by where each starts.
pub(crate) fn errors_of(project: &Project) -> Vec<Found> {
    let mut db = LarosDb::default();
    for (path, text) in &project.files {
        db.set_file(file_path(path), text.as_str());
    }
    let mut found = Vec::new();
    for (path, text) in &project.files {
        // A page's Markdown or a script beside it is part of the project, and no Laros code.
        let Some(file) = db.laros_file(&file_path(path)) else {
            continue;
        };
        let locate = DbLocate::new(&db);
        let errors = shown_diagnostics(&db, file);
        let mut of_file: Vec<Found> = errors
            .iter()
            .map(|error| {
                let range = bytes(&locate, &error.anchor);
                let lines =
                    |range: &Range<usize>| line_at(text, range.start)..=line_at(text, range.end);
                Found {
                    path: path.clone(),
                    lines: range.as_ref().map(lines),
                    marked: range
                        .clone()
                        .map_or_else(String::new, |at| text[at].to_owned()),
                    range,
                    wrong: error.code.message_in(&error.args, &locate),
                    write: error.code.fix_in(&error.args, &locate),
                    message: message_of(error),
                    fix: error.edit.as_ref().map(|edit| changes_of(edit, &locate)),
                    code: error.code.as_str(),
                }
            })
            .collect();
        of_file.sort_by_key(|error| error.range.as_ref().map(|range| range.start));
        found.extend(of_file);
    }
    found
}

/// The name of what `error` says, if it's a word of another language: its row.
fn message_of(error: &Diagnostic) -> Option<Message> {
    let [Arg::Word(row, word)] = &*error.args else {
        return None;
    };
    Some(Message {
        name: format!("{}: {word}", row.row().place.name()),
        filled: BTreeMap::new(),
    })
}

fn file_path(path: &str) -> FilePath {
    FilePath::new(path).expect("a valid path")
}

fn bytes(locate: &DbLocate<'_>, anchor: &laros_diagnostics::Anchor) -> Option<Range<usize>> {
    let range = locate.range(anchor)?;
    Some(range.start().into()..range.end().into())
}

fn changes_of(edit: &Edit, locate: &DbLocate<'_>) -> Vec<InPlace> {
    let in_place = |change: &Change| match change {
        Change::Text { at, place, text } => {
            let range = bytes(locate, at).expect("a change has a place");
            InPlace::Text {
                path: at.file().expect("a change is in a file").as_str().into(),
                range: match place {
                    Place::Before => range.start..range.start,
                    Place::After => range.end..range.end,
                    Place::Replace => range,
                },
                text: text.to_string(),
            }
        }
        Change::Rename { file, to } => InPlace::Rename {
            path: file.as_str().into(),
            to: to.as_str().into(),
        },
    };
    edit.changes.iter().map(in_place).collect()
}

/// `project` after the quick fixes of `errors`, all at once. `None`: none of them has one.
pub(crate) fn after_the_quick_fixes(project: &Project, errors: &[Found]) -> Option<Project> {
    let fixes: Vec<&Vec<InPlace>> = errors
        .iter()
        .filter_map(|error| error.fix.as_ref())
        .collect();
    if fixes.is_empty() {
        return None;
    }
    let mut changes: Vec<InPlace> = fixes.into_iter().flatten().cloned().collect();
    // From the last one, so that the places of the others stay as they are, and a file gets its new
    // name after that.
    changes.sort_by_key(|change| match change {
        InPlace::Rename { .. } => 0,
        InPlace::Text { range, .. } => range.start + 1,
    });
    let mut project = project.clone();
    for change in changes.into_iter().rev() {
        let (InPlace::Text { path, .. } | InPlace::Rename { path, .. }) = &change;
        let file = project.files.iter_mut().find(|(file, _)| file == path);
        let (name, code) = file.expect("a change is in a file of the project");
        match change {
            InPlace::Text { range, text, .. } => code.replace_range(range, &text),
            InPlace::Rename { to, .. } => *name = to,
        }
    }
    Some(project)
}

/// Whether both projects have the same code, however their lines are indented. A quick fix leaves
/// that to `laros fmt`, and a line that it empties too.
pub(crate) fn same_code(a: &Project, b: &Project) -> bool {
    let lines = |text: &str| -> Vec<String> {
        let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
        lines.map(str::to_owned).collect()
    };
    let files = |project: &Project| -> Vec<(String, Vec<String>)> {
        let files = project.files.iter();
        files
            .map(|(path, text)| (path.clone(), lines(text)))
            .collect()
    };
    files(a) == files(b)
}
