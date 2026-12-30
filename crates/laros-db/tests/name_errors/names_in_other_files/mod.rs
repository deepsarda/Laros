//! A name that this file doesn't declare or import, and another file of the project has: the error names that
//! file and says how to use it here, mostly with an import. Whoever does what it says has no error left. Where
//! an import from one file is all it takes, `laros fix` writes it.

mod a_change_in_the_other_file;
mod an_impl_away_from_its_type;
mod different_kinds;
mod imports_laros_fix_writes;
mod lookalikes;
mod several_files;
mod used_with_no_change_there;
mod uses_of_one_name;
mod when_laros_fix_writes_no_import;
mod words_of_other_languages;

use laros_db::{DbLocate, LarosDb};
use laros_diagnostics::{
    Arg, NoteId,
    messages::{F007, F034},
};

use crate::but_the_types::shown_but_the_types;
use crate::edits::{as_replacements, bytes_of};
use crate::{
    Expected, Line, assert_no_errors, error, fp, line_of, no_type, project, sentences, unknown,
    unmark,
};

/// What the message says about a name of a value or a tag, and of a type.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Missing {
    Name,
    Type,
}

impl Missing {
    /// The error at `name`, whose help is `lines`.
    fn saying(self, name: &str, lines: Vec<Arg>) -> Expected {
        let ways = NoteId::Lines.with(lines);
        match self {
            Self::Name => error(F007::InOtherFiles { name, ways }),
            Self::Type => error(F034::InOtherFiles { name, ways }),
        }
    }

    /// The error at `name` where no other file has one to use.
    fn plain(self, name: &str) -> Expected {
        match self {
            Self::Name => unknown(name, None),
            Self::Type => no_type(name),
        }
    }

    /// The error at `name`, which `files` share, in this order. With one file, its import is written.
    pub(crate) fn shared_by(self, name: &str, files: &[&str]) -> Expected {
        let told = self.told_of(name, files);
        match files {
            [only] => told.importing(&import_of(name, only)),
            _ => told,
        }
    }

    /// The error at `name`, which this file imports from the one at `path` as `here`.
    pub(crate) fn called(self, name: &str, here: &str, path: &str) -> Expected {
        self.saying(name, vec![NoteId::CalledHere.with([path, here])])
    }

    /// The same as [`Self::shared_by`] where no import is written, however many `files` there are.
    pub(crate) fn told_of(self, name: &str, files: &[&str]) -> Expected {
        let lines = files.iter().map(|file| import_line(name, file)).collect();
        self.saying(name, lines)
    }
}

/// The path that imports from the file at `path`.
fn module_of(path: &str) -> String {
    let module = path.strip_suffix(".lr").expect("a Laros file");
    format!("~/{module}")
}

/// The import of `name` from the file at `path`.
fn import_of(name: &str, path: &str) -> String {
    format!("import {{ {name} }} from \"{}\"", module_of(path))
}

/// The line of the message about the file at `path`, which shares `name`.
fn import_line(name: &str, path: &str) -> Arg {
    NoteId::ImportFromFile.with([path, name, &module_of(path)])
}

/// The errors that people see in the project `files`, which `db` holds, but those of its types.
fn shown_in(db: &LarosDb, files: &[(&str, &str)]) -> Vec<Line> {
    let laros = files
        .iter()
        .filter_map(|(path, _)| db.laros_file(&fp(path)));
    let shown = laros.flat_map(|file| shown_but_the_types(db, file));
    shown.map(|error| line_of(db, &error, sentences)).collect()
}

/// Asserts that people see in the project `files` the errors `expected`, one at each mark, and no other.
#[track_caller]
pub(crate) fn assert_shown(files: &[(&str, &str)], expected: &[Expected]) {
    let (db, marks) = project(files);
    assert_eq!(marks.len(), expected.len(), "a mark for each error");
    let expected: Vec<Line> = marks
        .into_iter()
        .zip(expected)
        .map(|((path, text, at), error)| {
            let said = error.said_at(&text, &at);
            (String::from(path), Some(at), said)
        })
        .collect();
    assert_eq!(shown_in(&db, files), expected, "{files:?}");
}

/// Asserts that the last of `files`, whose uses of `name` have no error but that it's `missing`, is told of
/// `sharing`, at its one mark. Each import that this shows makes the project one with no error, and so does
/// what `laros fix` writes, which is something with one such file alone.
#[track_caller]
fn assert_told(files: &[(&str, &str)], missing: Missing, name: &str, sharing: &[&str]) {
    assert_shown(files, &[missing.shared_by(name, sharing)]);
    for path in sharing {
        assert_compiles_with(files, &import_of(name, path));
    }
    let written = after_an_edit(files);
    assert_eq!(written.is_some(), sharing.len() == 1, "{files:?}");
    if let Some(text) = written {
        assert_compiles_as(files, &text);
    }
}

/// Asserts that the project `files` has no error once the last of them starts with `import`.
#[track_caller]
fn assert_compiles_with(files: &[(&str, &str)], import: &str) {
    let (_, marked) = files.last().expect("a file");
    assert_compiles_as(files, &format!("{import}\n{}", unmark(marked).0));
}

/// Asserts that the project `files` has no error once the last of them is `text`.
#[track_caller]
fn assert_compiles_as(files: &[(&str, &str)], text: &str) {
    let files = with_last(files, text);
    let (db, _) = project(&files);
    assert_eq!(shown_in(&db, &files), Vec::<Line>::new(), "{files:?}");
}

/// Asserts that people see the errors `expected` in the project `files`, and that whoever does what they say
/// has none left: for each of `mended`, the files that this changes or adds, as they are then.
#[track_caller]
fn assert_mended_by(files: &[(&str, &str)], expected: &[Expected], mended: &[&[(&str, &str)]]) {
    assert_shown(files, expected);
    for changed in mended {
        let stays = |path: &str| changed.iter().all(|&(other, _)| other != path);
        let mut project: Vec<_> = files.iter().filter(|(path, _)| stays(path)).collect();
        project.extend(*changed);
        assert_no_errors(&project.into_iter().copied().collect::<Vec<_>>());
    }
}

/// `files` with `text` as the last of them.
fn with_last<'a>(files: &[(&'a str, &'a str)], text: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut files = files.to_vec();
    files.last_mut().expect("a file").1 = text;
    files
}

/// The last of `files` once `laros fix` has written the first edit of the errors that people see there. `None`:
/// it writes none.
#[track_caller]
fn after_an_edit(files: &[(&str, &str)]) -> Option<String> {
    let (path, marked) = files.last().expect("a file");
    let (db, _) = project(files);
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    let edit = shown_but_the_types(&db, file)
        .into_iter()
        .find_map(|error| error.edit.filter(|edit| edit.safe))?;
    let locate = DbLocate::new(&db);
    let mut text = unmark(marked).0;
    let written = as_replacements(&text, &edit.changes, |at| {
        assert_eq!(at.file(), Some(&fp(path)));
        bytes_of(&locate, at)
    });
    for (written, over) in written.iter().rev() {
        text.replace_range(over.start as usize..over.end as usize, written);
    }
    Some(text)
}

const SHOP: &str = "lib/shop.lr";
const SERVER: &str = "lib/shop.server.lr";
const PAGE: &str = "routes/page.lr";
const PART: &str = "components/basket.component.lr";

/// A name and what it's missing as, the file that declares it, and one that uses it at the mark.
type Row<'a> = (Missing, &'a str, (&'a str, &'a str), (&'a str, &'a str));
