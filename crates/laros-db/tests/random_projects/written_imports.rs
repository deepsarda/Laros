//! The import that `laros fix` writes for a name that a file misses (Language specification → Declarations →
//! Scope). In any project it brings that name in and does no harm: each edit leaves one missing name fewer,
//! no syntax error, no name that's declared twice and no import that's wrong.

use laros_db::{DbLocate, LarosDb, LarosFile, front_end_diagnostics, shown_diagnostics};
use laros_diagnostics::{Arg, Change, Code, Diagnostic, Edit, Locate, Place};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::linked::linked_project;
use crate::pipeline::{Order, ProjectFile, database};
use crate::properties::project_file;

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 600;

const PROPERTY: &str = "an import that's written brings its name in and does no harm";

/// The missing name and the edit of the first error of `file` whose edit writes an import.
fn first_import(db: &LarosDb, file: LarosFile) -> Option<(Arg, Edit)> {
    shown_diagnostics(db, file).into_iter().find_map(|error| {
        error.message.word("ways")?;
        Some((error.message.word("name")?.clone(), error.edit.clone()?))
    })
}

/// `text`, a file of the project `db`, after `edit`.
fn after(db: &LarosDb, edit: &Edit, text: &str) -> Option<String> {
    let [
        Change::Text {
            at,
            place: Place::Before,
            text: written,
        },
    ] = &edit.changes[..]
    else {
        return None;
    };
    let mut text = String::from(text);
    text.insert_str(DbLocate::new(db).range(at)?.start().into(), written);
    Some(text)
}

/// The errors of `file` that a wrong import makes: of its form, its path, its names, or a name that's
/// declared already.
fn of_imports(errors: &[Diagnostic]) -> Vec<Code> {
    let is_one = |code: &Code| {
        let name = code.as_str();
        code.is_syntax()
            || ["F002", "F003", "F005"].contains(&name)
            || ("F021"..="F033").contains(&name)
    };
    let codes = errors.iter().map(Diagnostic::code);
    codes.filter(is_one).collect()
}

/// How many errors say that `name` is nowhere in its file. One about `lib.Name`, a type behind the name of
/// its file, isn't: an import brings in `Name` alone.
fn missing(errors: &[Diagnostic], name: &Arg) -> usize {
    let is_missing = |error: &&Diagnostic| {
        matches!(error.code(), Code::F007 | Code::F034)
            && error.message.name() != "F034.behind-an-import"
            && error.message.word("name") == Some(name)
    };
    errors.iter().filter(is_missing).count()
}

/// Writes every import that the files of `input` are missing, one after the other, and checks each.
fn check_imports(input: &Input) -> Result<Exercised, Failure> {
    let mut files: Vec<ProjectFile> = input.files.iter().map(project_file).collect();
    let mut db = database(&files, Order::Forward);
    let mut exercised = Exercised::new();
    for file in &mut files {
        let laros = db.laros_file(&file.path).expect("a Laros file");
        // Each edit leaves one name fewer to bring in, and the projects have seven that files share.
        for _ in 0..8 {
            let Some((name, edit)) = first_import(&db, laros) else {
                break;
            };
            let fail = |what: &str, text: &str| {
                let detail = format!(
                    "{}, {name:?}\nbefore:\n{}\nafter:\n{text}",
                    file.path, file.text
                );
                Failure::new(PROPERTY, what, detail)
            };
            let Some(text) = after(&db, &edit, &file.text) else {
                return Err(fail("the edit isn't one insertion", ""));
            };
            let before = of_imports(&front_end_diagnostics(&db, laros));
            db.set_file(file.path.clone(), text.as_str());
            let errors = front_end_diagnostics(&db, laros);
            if missing(&errors, &name) > 0 {
                return Err(fail("the name is still missing", &text));
            }
            let now = of_imports(&errors);
            if now != before {
                return Err(fail(&format!("{before:?} have become {now:?}"), &text));
            }
            exercised.push("an import");
            if text.matches("import ").count() == file.text.matches("import ").count() {
                exercised.push("a name in the braces of an import");
            }
            file.text = text;
        }
        if first_import(&db, laros).is_some() {
            let detail = format!("{}\n{}", file.path, file.text);
            return Err(Failure::new(
                PROPERTY,
                "there's no end to the edits",
                detail,
            ));
        }
    }
    exercised.sort_unstable();
    exercised.dedup();
    Ok(exercised)
}

#[test]
fn each_import_that_is_written_brings_its_name_in_and_makes_no_error() {
    let summary = Fuzz::new("written imports", CASES).run(linked_project, check_imports);
    summary.assert_share("an import", 8);
    summary.assert_share("a name in the braces of an import", 60);
}
