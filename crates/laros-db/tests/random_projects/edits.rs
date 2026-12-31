//! Edits to a project in a database that has already answered every query. After each, the database
//! gives exactly what a fresh database of the edited project gives, whatever the edit (a comment
//! or a blank line, which should backdate, any mutation, or a file or a declaration that comes or
//! goes): Salsa reuses what an edit didn't change, and a stale answer reused shows up here as a
//! difference. And an edit that changes no meaning ([`crate::neutral_edits`]) leaves alone every
//! answer that holds no position.
//!
//! An input is a project and its edits, in order: a file labeled by [`edited`] holds the text that
//! file's path is set to by an edit, and one labeled by [`removed`] is taken away by it.

use std::collections::BTreeMap;

use laros_base::FilePath;
use laros_db::LarosDb;
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng, assert_passes, mutate};

use crate::answers::Comparing;
use crate::code_in_places::edited_code_in_places;
use crate::linked::edited_linked_project;
use crate::neutral_edits::{add_a_line, is_neutral};
use crate::pipeline::{Observation, Order, ProjectFile, database, is_clean, observe};
use crate::projects::{mutated_example_group, several_files, single_file, smooth_file};
use crate::properties::project_file;

/// The label of the text that edit `edit` sets the file at `path` to. Edits count from 1.
pub(crate) fn edited(path: &str, edit: usize) -> String {
    format!("{path} (edit {edit})")
}

/// The label of the file at `path` where edit `edit` removes it.
pub(crate) fn removed(path: &str, edit: usize) -> String {
    format!("{path} (removed by edit {edit})")
}

/// What one edit does to a file.
enum Change {
    Set(ProjectFile),
    Remove(FilePath),
}

/// What a file of an input is: one of the project's, or a change that the edit of this number
/// makes.
fn read_label(file: &(String, String)) -> (usize, Change) {
    let (label, text) = file;
    let numbered = |separator: &str| {
        let (path, rest) = label.rsplit_once(separator)?;
        Some((path, rest.strip_suffix(')')?.parse::<usize>().ok()?))
    };
    if let Some((path, edit)) = numbered(" (removed by edit ") {
        let path = FilePath::new(path).unwrap_or_else(|e| panic!("{path:?}: {e:?}"));
        return (edit, Change::Remove(path));
    }
    let (path, edit) = numbered(" (edit ").unwrap_or((label, 0));
    let file = project_file(&(path.to_owned(), text.clone()));
    (edit, Change::Set(file))
}

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 600;

/// A project, and an edit to one of its files: a comment line or a blank line added where a
/// line starts, or one or two mutations. Most projects are one well-formed file, and most of those
/// get a line: only there is it likely to change no meaning.
fn edited_project(rng: &mut Rng) -> Input {
    let is_smooth = rng.below(3) < 2;
    let mut input = match rng.below(3) {
        _ if is_smooth => smooth_file(rng),
        0 => single_file(rng),
        1 => several_files(rng),
        _ => mutated_example_group(rng),
    };
    let (path, before) = input.files[rng.below(input.files.len())].clone();
    let lines_in_six = if is_smooth { 5 } else { 2 };
    let after = if rng.below(6) < lines_in_six {
        add_a_line(rng, &before)
    } else {
        let count = rng.between(1, 2);
        mutate(rng, &before, count)
    };
    input.files.push((edited(&path, 1), after));
    input
}

/// Observes the project, applies its edits one by one to the same database, and checks after each
/// that it gives what a fresh database of the edited project gives, and what the edit must leave
/// alone.
fn check_edits(input: &Input) -> Result<Exercised, Failure> {
    let mut edits: BTreeMap<usize, Vec<Change>> = BTreeMap::new();
    let mut files: Vec<ProjectFile> = Vec::new();
    for file in &input.files {
        match read_label(file) {
            (0, Change::Set(file)) => files.push(file),
            (edit, change) => edits.entry(edit).or_default().push(change),
        }
    }
    let mut db = database(&files, Order::Forward);
    let mut before = observe(&db, &files)?;
    let mut exercised = Vec::new();
    for changes in edits.into_values() {
        before = check_edit(&mut db, &mut files, changes, &before, &mut exercised)?;
    }
    exercised.sort_unstable();
    exercised.dedup();
    Ok(exercised)
}

/// Makes `changes` to `files` and to `db`, which gave `before`, and returns what it gives now.
fn check_edit(
    db: &mut LarosDb,
    files: &mut Vec<ProjectFile>,
    changes: Vec<Change>,
    before: &Observation,
    exercised: &mut Exercised,
) -> Result<Observation, Failure> {
    let mut neutral = true;
    let mut touched = Vec::new();
    for change in changes {
        match change {
            Change::Set(file) => {
                let old = files.iter_mut().find(|old| old.path == file.path);
                neutral &= old
                    .as_ref()
                    .is_some_and(|old| is_clean(db, &old.path) && is_neutral(old, &file.text));
                touched.push(file.path.clone());
                db.set_file(file.path.clone(), file.text.as_str());
                match old {
                    Some(old) => *old = file,
                    None => files.push(file),
                }
            }
            Change::Remove(path) => {
                neutral = false;
                db.remove_file(&path);
                files.retain(|file| file.path != path);
                touched.push(path);
            }
        }
    }
    let after = observe(db, files)?;
    let fresh = observe(&database(files, Order::Forward), files)?;
    if let Some(difference) = fresh.difference(&after) {
        return Err(Failure::new(
            "an edited database gives what a fresh one does",
            format!(
                "after the edit, the edited database gives {} differently",
                difference.what
            ),
            difference.detail,
        ));
    }

    exercised.push("edited");
    if after.has_an_error_of_the_graph() {
        exercised.push("an error of the graph");
    }
    if before.report_difference(&after).is_some() {
        exercised.push("an edit that changes the report");
    }
    if before.answers.docs() != after.answers.docs() {
        exercised.push("an edit that changes documentation");
    }
    exercised.extend(elsewhere(before, &after, &touched));
    if neutral {
        exercised.push("a line added where it changes no meaning");
        check_nothing_moved(before, &after)?;
    }
    Ok(after)
}

/// What an edit of the files at `touched` did to the errors of the others.
fn elsewhere(before: &Observation, after: &Observation, touched: &[FilePath]) -> Vec<&'static str> {
    let old: BTreeMap<_, _> = before.diagnostics.iter().map(|(p, d)| (p, d)).collect();
    let mut found = Vec::new();
    for (path, new) in after
        .diagnostics
        .iter()
        .filter(|(path, _)| !touched.contains(path))
    {
        let old = old.get(path).expect("a file no edit touched was there");
        if old.iter().any(|error| !new.contains(error)) {
            found.push("an error that goes away in another file");
        }
        if new.iter().any(|error| !old.contains(error)) {
            found.push("an error that appears in another file");
        }
    }
    found
}

/// After an edit that changes no meaning, only positions differ.
fn check_nothing_moved(before: &Observation, after: &Observation) -> Result<(), Failure> {
    let answers = before
        .answers
        .difference(&after.answers, Comparing::PositionFree);
    let difference = answers.or_else(|| {
        // Anchors hold no position either: only where they're placed moves.
        let same = before.diagnostics == after.diagnostics && before.of_app == after.of_app;
        (!same).then(|| before.report_difference(after)).flatten()
    });
    match difference {
        None => Ok(()),
        Some(difference) => Err(Failure::new(
            "a comment or a blank line changes nothing but places",
            format!("adding one changes {}", difference.what),
            difference.detail,
        )),
    }
}

#[test]
fn an_edited_project_gives_what_a_fresh_database_of_it_gives() {
    let summary = Fuzz::new("edited projects", CASES).run(edited_project, check_edits);
    summary.assert_share("edited", 1);
    summary.assert_share("an edit that changes the report", 5);
    summary.assert_share("an edit that changes documentation", 50);
    summary.assert_share("a line added where it changes no meaning", 5);
}

#[test]
fn an_edit_settles_and_unsettles_names_in_other_files_as_a_fresh_database_does() {
    let run = Fuzz::new("edited linked projects", CASES);
    let summary = run.run(edited_linked_project, check_edits);
    summary.assert_share("an error that goes away in another file", 5);
    summary.assert_share("an error that appears in another file", 5);
}

#[test]
fn an_edit_of_what_code_does_changes_the_errors_as_in_a_fresh_database() {
    let run = Fuzz::new("edited code in places", CASES / 2);
    let summary = run.run(edited_code_in_places, check_edits);
    summary.assert_share("an error of the graph", 3);
    summary.assert_share("an edit that changes the report", 6);
    summary.assert_share("an error that goes away in another file", 40);
    summary.assert_share("an error that appears in another file", 20);
    summary.assert_share("a line added where it changes no meaning", 5);
}

/// Salsa panicked at the second edit, in `summary`: "returned the same value, but the previous execution changed at R6 and
/// the new execution changed at R5".
#[test]
fn a_function_that_calls_itself_for_a_moment_gives_what_a_fresh_database_does() {
    for [before, between] in [
        ["function void a() { b() }\n", "function void a() { a() }\n"],
        [
            "function void b() { log.info(\"b\") }\nfunction void a() { b(); log.info(\"a\") }\n",
            "function void b() { log.info(\"b\") }\nfunction void a() { b(); a() }\n",
        ],
    ] {
        let files = vec![
            (String::from("lib/a.lr"), before.to_owned()),
            (edited("lib/a.lr", 1), between.to_owned()),
            (edited("lib/a.lr", 2), before.to_owned()),
        ];
        assert_passes(&Input { files }, check_edits);
    }
}
