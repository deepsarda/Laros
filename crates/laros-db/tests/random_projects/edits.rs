//! Edits to a project in a database that has already answered every query. The database then
//! gives exactly what a fresh database of the edited project gives, whatever the edit (a comment
//! or a blank line, which should backdate, or any mutation): Salsa reuses what an edit didn't
//! change, and a stale answer reused shows up here as a difference. And an edit that changes no
//! meaning ([`crate::neutral_edits`]) leaves alone every answer that holds no position.
//!
//! An input is a project and its edits: a file labeled with its path and [`AFTER_EDIT`] holds
//! the text that file's path is set to after the first report.

use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng, mutate};

use crate::answers::Comparing;
use crate::neutral_edits::{add_a_line, is_neutral};
use crate::pipeline::{Order, ProjectFile, database, is_clean, observe};
use crate::projects::{mutated_example_group, several_files, single_file, smooth_file};
use crate::properties::project_file;

/// The end of the label of a file's text after the edit.
const AFTER_EDIT: &str = " (after edit)";

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 600;

/// A project, and an edit to one of its files: a comment line or a blank line added where a
/// line starts, or one or two mutations. Half the projects are one well-formed file, most of
/// whose lines are neutral places for one more.
fn edited_project(rng: &mut Rng) -> Input {
    let mut input = match rng.below(6) {
        0..=2 => smooth_file(rng),
        3 => single_file(rng),
        4 => several_files(rng),
        _ => mutated_example_group(rng),
    };
    let (path, before) = input.files[rng.below(input.files.len())].clone();
    let after = if rng.below(3) < 2 {
        add_a_line(rng, &before)
    } else {
        let count = rng.between(1, 2);
        mutate(rng, &before, count)
    };
    input.files.push((format!("{path}{AFTER_EDIT}"), after));
    input
}

/// Observes the project, applies its edits to the same database, and checks that it then gives
/// what a fresh database of the edited project gives, and what the edit must leave alone.
fn check_edit(input: &Input) -> Result<Exercised, Failure> {
    let (edits, base): (Vec<_>, Vec<_>) = input
        .files
        .iter()
        .partition(|(label, _)| label.ends_with(AFTER_EDIT));
    let before: Vec<ProjectFile> = base.into_iter().map(project_file).collect();
    let mut db = database(&before, Order::Forward);
    let first = observe(&db, &before)?;

    let mut after = before.clone();
    let mut neutral = !edits.is_empty();
    for (label, text) in edits {
        let edited = project_file(&(label.trim_end_matches(AFTER_EDIT).to_owned(), text.clone()));
        let old = after.iter_mut().find(|file| file.path == edited.path);
        neutral &= old
            .as_ref()
            .is_some_and(|old| is_clean(&db, &old.path) && is_neutral(old, &edited.text));
        db.set_file(edited.path.clone(), edited.text.as_str());
        match old {
            Some(old) => *old = edited,
            None => after.push(edited),
        }
    }
    let edited = observe(&db, &after)?;
    let fresh = observe(&database(&after, Order::Forward), &after)?;
    if let Some(difference) = fresh.difference(&edited) {
        return Err(Failure::new(
            "an edited database gives what a fresh one does",
            format!(
                "after the edit, the edited database gives {} differently",
                difference.what
            ),
            difference.detail,
        ));
    }

    let mut exercised = vec!["edited"];
    if first.report_difference(&fresh).is_some() {
        exercised.push("an edit that changes the report");
    }
    if first.answers.docs() != fresh.answers.docs() {
        exercised.push("an edit that changes documentation");
    }
    if neutral {
        exercised.push("a line added where it changes no meaning");
        let answers = first
            .answers
            .difference(&fresh.answers, Comparing::PositionFree);
        let difference = answers.or_else(|| {
            // Anchors hold no position either: only where they're placed moves.
            let same = first.diagnostics == fresh.diagnostics;
            (!same).then(|| first.report_difference(&fresh)).flatten()
        });
        if let Some(difference) = difference {
            return Err(Failure::new(
                "a comment or a blank line changes nothing but places",
                format!("adding one changes {}", difference.what),
                difference.detail,
            ));
        }
    }
    Ok(exercised)
}

#[test]
fn an_edited_project_gives_what_a_fresh_database_of_it_gives() {
    let summary = Fuzz::new("edited projects", CASES).run(edited_project, check_edit);
    summary.assert_share("edited", 1);
    summary.assert_share("an edit that changes the report", 5);
    summary.assert_share("an edit that changes documentation", 50);
    summary.assert_share("a line added where it changes no meaning", 5);
}
