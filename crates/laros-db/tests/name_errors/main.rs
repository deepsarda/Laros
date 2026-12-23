//! Every error name resolution finds in a whole project, read through the database: a member of
//! `db`, `env` or `content` that isn't there, what `import * as` reaches, a statement at a file's
//! top level, a name written twice in one list, a name JavaScript has and Laros doesn't, and
//! which unknown names stay quiet beside a declaration that lost its own (Language specification
//! → Modules → Imports, Declarations → Scope; Compiler → 10. The front end → Name resolution).
//!
//! A project is written with each error's place marked, `db.«nope».all()`, and checked against
//! the whole list of its errors: one more, one fewer, or one at another place fails.

mod advice_put_into_the_program;
mod bare_keys_beside_quoted_ones;
mod bodies_with_very_many_unknown_names;
mod colon_equals_in_a_values_place;
mod components_written_as_in_react;
mod config_values;
mod declarations_with_a_slip;
mod declarations_without_a_value;
mod empty_import_names;
mod first_letters_in_other_files;
mod first_letters_of_names;
mod import_lists_without_a_comma;
mod import_paths;
mod import_paths_between_folders;
mod imports_of_scripts;
mod js_names;
mod lists_of_many_names;
mod loops_of_other_languages;
mod loops_taken_apart;
mod lost_names;
mod misnamed_and_used_above;
mod misnamed_database_files;
mod names_a_lost_one_cannot_be;
mod names_as_they_will_be;
mod names_beside_a_type_after_parts;
mod names_declared_as_in_react;
mod names_declared_twice;
mod names_from_elsewhere;
mod names_of_fields;
mod project_members;
mod refused_declarations;
mod refused_type_parameters;
mod repeated_names;
mod rest_parameters;
mod returns_in_a_body_of_markup;
mod setup_statements;
mod stores_named_in_clauses;
mod strings_with_an_f_before_them;
mod tests_against_undefined;
mod type_in_an_import_list;
mod type_parameters_declared_around;
mod types_and_names_in_every_place;
mod types_of_other_languages;
mod types_of_other_languages_before_a_value;
mod types_through_star;
mod undeclared_names_in_every_place;
mod undefined_as_a_variables_value;
mod unions_with_no_members;
mod values_taken_apart;
mod values_through_star;
mod variables_declared_in_a_condition;

use std::ops::Range;

use laros_base::FilePath;
use laros_db::{DbLocate, LarosDb, front_end_diagnostics};
use laros_diagnostics::{Anchor, Change, Code, Diagnostic, Edit, Locate, Place};

/// An error a marked project expects at one of its marks.
#[derive(Debug, Clone)]
pub struct Expected {
    code: Code,
    message: String,
    fix: String,
    /// What `laros fix` writes in place of the marked text, for an error whose edit is that.
    rewrite: Option<String>,
}

pub fn error(code: Code, message: &str, fix: &str) -> Expected {
    Expected {
        code,
        message: String::from(message),
        fix: String::from(fix),
        rewrite: None,
    }
}

impl Expected {
    pub fn rewritten_as(self, text: &str) -> Self {
        Self {
            rewrite: Some(String::from(text)),
            ..self
        }
    }

    fn said(&self) -> String {
        said(self.code, &self.message, &self.fix, self.rewrite.as_deref())
    }
}

/// `F007`, for a name declared nowhere, with the nearest name offered for it.
pub fn unknown(name: &str, near: Option<&str>) -> Expected {
    error(
        Code::F007,
        &format!("`{name}` isn't declared"),
        &format!(
            "Check the spelling, or declare or import it.{}",
            near.map_or_else(String::new, |near| format!(" Did you mean `{near}`?"))
        ),
    )
}

/// `F034`, for a type declared nowhere, with no name near it.
pub fn no_type(name: &str) -> Expected {
    error(
        Code::F034,
        &format!("no type named {name} is declared or imported"),
        &format!("Check the spelling, or import it: import {{ {name} }} from \"…\"."),
    )
}

/// `S020`, where the parser expected `what`, like "a name" or "`from`", and found `found`.
pub fn expected_found(what: &str, found: &str) -> Expected {
    error(
        Code::S020,
        &format!("expected {what}, found `{found}`"),
        &format!("Add {what} here."),
    )
}

/// One error as it's compared: where it is, then what it says, on a line each. An error at a
/// file as a whole, whose name is the mistake, has no range.
pub type Line = (String, Option<Range<u32>>, String);

/// Asserts that the project `files`, each a path and its marked text, has the errors `expected`
/// and no other: one at each mark, the files in the order they're given and each one's marks in
/// the order they open.
#[track_caller]
pub fn assert_errors(files: &[(&str, &str)], expected: &[Expected]) {
    let (found, expected) = compare(files, expected);
    assert_eq!(found, expected);
}

/// [`assert_errors`], where `misnamed`, a path of `files` and its error, has that error at the
/// file itself too.
#[track_caller]
pub fn assert_errors_and_misnamed(
    files: &[(&str, &str)],
    misnamed: (&str, &Expected),
    expected: &[Expected],
) {
    let (found, mut expected) = compare(files, expected);
    let (path, e) = misnamed;
    // Before the errors inside the file, and after those of the files before it.
    let order = |path: &str| files.iter().position(|(file, _)| *file == path);
    let at = expected.partition_point(|(file, ..)| order(file) < order(path));
    expected.insert(at, (String::from(path), None, e.said()));
    assert_eq!(found, expected);
}

/// The errors the project `files` has, and `expected` at its marks, both as [`assert_errors`]
/// compares them.
#[track_caller]
pub fn compare(files: &[(&str, &str)], expected: &[Expected]) -> (Vec<Line>, Vec<Line>) {
    let mut db = LarosDb::default();
    let mut marks = Vec::new();
    for &(path, marked) in files {
        let (text, places) = unmark(marked);
        db.set_file(fp(path), text.as_str());
        marks.extend(places.into_iter().map(|at| (path, at)));
    }
    assert_eq!(marks.len(), expected.len(), "a mark for each error");
    let expected: Vec<Line> = marks
        .into_iter()
        .zip(expected)
        .map(|((path, at), e)| (String::from(path), Some(at), e.said()))
        .collect();

    let mut found: Vec<Line> = Vec::new();
    for &(path, _) in files {
        // A file that's no Laros source, like a binding file, has no errors to ask for.
        let Some(file) = db.laros_file(&fp(path)) else {
            continue;
        };
        let mut of_file: Vec<Line> = front_end_diagnostics(&db, file)
            .iter()
            .map(|d| line_of(&db, d))
            .collect();
        // What order the stages report in is tested with the queries; here an error is known by
        // its place. An outer one comes before those inside it, as its mark does.
        let start = |at: &Option<Range<u32>>| at.as_ref().map(|at| at.start);
        let end = |at: &Option<Range<u32>>| at.as_ref().map(|at| at.end);
        of_file.sort_by(|(_, a, said_a), (_, b, said_b)| {
            (start(a), end(b), said_a).cmp(&(start(b), end(a), said_b))
        });
        found.extend(of_file);
    }
    (found, expected)
}

/// Asserts that no file of the project has an error.
#[track_caller]
pub fn assert_no_errors(files: &[(&str, &str)]) {
    assert_errors(files, &[]);
}

fn line_of(db: &LarosDb, d: &Diagnostic) -> Line {
    let locate = DbLocate::new(db);
    let bytes = |anchor| {
        let range = locate
            .range(anchor)
            .unwrap_or_else(|| panic!("{:?} at {anchor:?} places nowhere", d.code));
        u32::from(range.start())..u32::from(range.end())
    };
    assert_eq!(d.chain.as_ref(), &[], "{:?} has a chain", d.code);
    let at = (!matches!(d.anchor, Anchor::File(_))).then(|| bytes(&d.anchor));
    let rewrite = d.edit.as_ref().map(|edit| match edit {
        Edit {
            changes,
            safe: true,
        } => match &changes[..] {
            [
                Change::Text {
                    at: changed,
                    place: Place::Replace,
                    text,
                },
            ] if Some(bytes(changed)) == at => text.to_string(),
            _ => panic!("the edit isn't a rewrite of the error's place: {edit:?}"),
        },
        Edit { safe: false, .. } => panic!("the edit isn't safe: {edit:?}"),
    });
    let message = d.code.message_in(&d.args, &locate);
    let fix = d.code.fix_in(&d.args, &locate);
    let file = d.anchor.file().expect("an error in a file");
    (
        file.to_string(),
        at,
        said(d.code, &message, &fix, rewrite.as_deref()),
    )
}

fn said(code: Code, message: &str, fix: &str, rewrite: Option<&str>) -> String {
    let rewrite = rewrite.map_or_else(String::new, |text| format!(" [writes {text}]"));
    format!("{code:?}: {message}\n{fix}{rewrite}")
}

/// `marked` without its marks, and the range each of them marks, in the order they open.
fn unmark(marked: &str) -> (String, Vec<Range<u32>>) {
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

fn fp(path: &str) -> FilePath {
    FilePath::new(path).expect("valid test path")
}
