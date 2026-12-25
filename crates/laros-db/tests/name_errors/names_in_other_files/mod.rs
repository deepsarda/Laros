//! A name that this file doesn't declare or import, and another file of the project shares: the error names
//! that file and writes the import. Whatever import it writes compiles, once it stands at the file's top.

mod different_kinds;
mod lookalikes;
mod several_files;
mod uses_of_one_name;
mod words_of_other_languages;

use laros_db::{LarosDb, shown_diagnostics};
use laros_diagnostics::{
    Arg, NoteId,
    messages::{F007, F034},
};

use crate::{Expected, Line, error, fp, line_of, no_type, project, sentences, unknown, unmark};

/// What the message says about a name of a value or a tag, and of a type.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Missing {
    Name,
    Type,
}

impl Missing {
    /// The error at `name`, whose help is `lines`.
    fn saying(self, name: &str, lines: Vec<Arg>) -> Expected {
        let imports = NoteId::Lines.with(lines);
        match self {
            Self::Name => error(F007::InOtherFiles { name, imports }),
            Self::Type => error(F034::InOtherFiles { name, imports }),
        }
    }

    /// The error at `name` where no other file has one to use.
    fn plain(self, name: &str) -> Expected {
        match self {
            Self::Name => unknown(name, None),
            Self::Type => no_type(name),
        }
    }

    /// The error at `name`, which `files` share, in this order.
    pub(crate) fn shared_by(self, name: &str, files: &[&str]) -> Expected {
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

/// The errors that people see in the project `files`, which `db` holds.
fn shown_in(db: &LarosDb, files: &[(&str, &str)]) -> Vec<Line> {
    let laros = files
        .iter()
        .filter_map(|(path, _)| db.laros_file(&fp(path)));
    let shown = laros.flat_map(|file| shown_diagnostics(db, file));
    shown.map(|error| line_of(db, &error, sentences)).collect()
}

/// Asserts that people see in the project `files` the errors `expected`, one at each mark, and no other.
#[track_caller]
fn assert_shown(files: &[(&str, &str)], expected: &[Expected]) {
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
/// `sharing`, at its one mark, and that each import this writes makes the project one with no error.
#[track_caller]
fn assert_told(files: &[(&str, &str)], missing: Missing, name: &str, sharing: &[&str]) {
    assert_shown(files, &[missing.shared_by(name, sharing)]);
    for path in sharing {
        assert_compiles_with(files, &import_of(name, path));
    }
}

/// Asserts that the project `files` has no error once the last of them starts with `import`.
#[track_caller]
fn assert_compiles_with(files: &[(&str, &str)], import: &str) {
    let ((path, marked), others) = files.split_last().expect("a file");
    let text = format!("{import}\n{}", unmark(marked).0);
    let mut files = others.to_vec();
    files.push((*path, &text));
    let (db, _) = project(&files);
    assert_eq!(shown_in(&db, &files), Vec::<Line>::new(), "{files:?}");
}

const SHOP: &str = "lib/shop.lr";
const SERVER: &str = "lib/shop.server.lr";
const PAGE: &str = "routes/page.lr";
const PART: &str = "components/basket.component.lr";

/// A name and what it's missing as, the file that declares it, and one that uses it at the mark.
type Row<'a> = (Missing, &'a str, (&'a str, &'a str), (&'a str, &'a str));
