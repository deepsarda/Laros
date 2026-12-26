//! Programs with the mistakes that people make, each with the errors it must give: the words of other
//! languages, and the common mistakes. The programs are text files of the crate `laros-test-support`,
//! in its folder `programs/`, and how to write one stands in that crate's module `programs`.
//!
//! A word has one error, at its mark, which is its row of the words table, and its quick fix writes
//! what the block says. A mistake has exactly the errors that stand below its lines, at their marks
//! where it has some, and what their quick fixes leave stands in its block. Each error is named, with
//! what's filled in, so a better text of a message changes nothing here. No correct program of the
//! files has an error: neither what a quick fix leaves, nor the corrected one, nor the one that
//! only looks like the mistake.
//!
//! The words and mistakes that don't have their errors yet wait on a list, and what waits must have
//! some error on each line that should have one. The few that have none stand on a second list. An entry
//! that isn't needed any more makes the test fail, so both lists only get shorter. With
//! `LAROS_UPDATE_RECORDS=1` the tests take such entries off themselves. A third list has the old mistakes
//! that have no program that only looks like them.

mod errors;

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use errors::{Found, after_the_quick_fixes, errors_of, line_at, same_code};
use laros_test_support::programs::{
    Mistake, Outcome, Project, Waiting, Wanted, WordPrograms, Wrong, assert_lookalikes, mistakes,
    words,
};

#[test]
fn each_word_of_another_language_has_its_error() {
    let outcomes: BTreeMap<String, Outcome> = words()
        .iter()
        .map(|word| (word.key(), outcome_of_word(word)))
        .collect();
    Waiting::read("words").assert_settled("words", &outcomes);
}

#[test]
fn each_common_mistake_has_its_errors() {
    let outcomes: BTreeMap<String, Outcome> = mistakes()
        .iter()
        .map(|mistake| (mistake.title.clone(), outcome_of_mistake(mistake)))
        .collect();
    Waiting::read("mistakes").assert_settled("mistakes", &outcomes);
}

/// An error is only right if correct code that looks like the mistake has none.
#[test]
fn each_common_mistake_has_a_correct_program_that_looks_like_it() {
    assert_lookalikes(&mistakes());
}

/// None may wait on a list for this: a change that makes one of them wrong is found at once.
#[test]
fn no_correct_program_has_an_error() {
    let mut wrong = Vec::new();
    let mut check = |whose: &str, what: &str, project: &Project| {
        let errors = errors_of(project);
        if !errors.is_empty() {
            wrong.push(format!("{whose}: {what} has {}", said(&errors)));
        }
    };
    for word in words() {
        for fixed in word
            .mistakes
            .iter()
            .filter_map(|mistake| mistake.fixed.as_ref())
        {
            check(&word.key(), "the program after the quick fix", fixed);
        }
        for project in &word.corrected {
            check(&word.key(), "the corrected program", project);
        }
        for project in &word.lookalikes {
            check(&word.key(), "the lookalike", project);
        }
    }
    for mistake in mistakes() {
        for project in &mistake.corrected {
            check(&mistake.title, "the corrected program", project);
        }
        for project in &mistake.lookalikes {
            check(&mistake.title, "the lookalike", project);
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

fn outcome_of_word(word: &WordPrograms) -> Outcome {
    let mut outcome = Outcome::default();
    for mistake in &word.mistakes {
        check_wrong(word, mistake, &mut outcome);
    }
    outcome
}

/// Notes in `outcome` what's wrong with the errors of `mistake`, a program with `word`.
fn check_wrong(word: &WordPrograms, mistake: &Wrong, outcome: &mut Outcome) {
    let project = &mistake.project;
    let errors = errors_of(project);
    let lines = lines_of(project.text(), mistake);
    outcome.is_silent |= !errors
        .iter()
        .any(|error| error.is_on(project.path(), &lines));

    let is_wanted = |error: &Found| {
        error.path == project.path()
            && error.range.as_ref() == Some(&mistake.mark)
            && error.message.as_ref() == Some(&word.message())
    };
    let [error] = &errors[..] else {
        outcome
            .problems
            .push(format!("one error is wanted, not {}", said(&errors)));
        return;
    };
    if !is_wanted(error) {
        outcome
            .problems
            .push(format!("another error is wanted than {}", said(&errors)));
    }
    check_quick_fix(project, &errors, mistake.fixed.as_ref(), outcome);
}

/// Notes in `outcome` what's wrong with the quick fixes of `errors`, which leave `wanted` of `project`.
fn check_quick_fix(
    project: &Project,
    errors: &[Found],
    wanted: Option<&Project>,
    outcome: &mut Outcome,
) {
    let problem = match (after_the_quick_fixes(project, errors), wanted) {
        (None, None) => return,
        (Some(found), Some(wanted)) if same_code(&found, wanted) => return,
        (Some(_), None) => String::from("no quick fix is wanted"),
        (None, Some(_)) => String::from("a quick fix is wanted"),
        (Some(found), Some(_)) => {
            let found = found.text();
            format!("another quick fix is wanted than {found:?}")
        }
    };
    outcome.problems.push(problem);
}

/// The lines of `text` that the mark of `mistake` is on.
fn lines_of(text: &str, mistake: &Wrong) -> RangeInclusive<usize> {
    line_at(text, mistake.mark.start)..=line_at(text, mistake.mark.end)
}

fn outcome_of_mistake(mistake: &Mistake) -> Outcome {
    let mut outcome = Outcome::default();
    let errors = errors_of(&mistake.project);
    let path = mistake.project.path();
    let has_an_error = |wanted: &Wanted| match wanted.line {
        Some(line) => errors.iter().any(|error| error.is_on(path, &(line..=line))),
        None => errors
            .iter()
            .any(|error| error.path == path && error.range.is_none()),
    };
    outcome.is_silent = !mistake.wanted.iter().all(has_an_error);

    let is_wanted = |(error, wanted): (&Found, &Wanted)| {
        error.path == path
            && error.lines.as_ref().map(|lines| *lines.start()) == wanted.line
            && (wanted.mark.is_none() || error.range == wanted.mark)
            && error.message.as_ref() == Some(&wanted.message)
    };
    let are_wanted = errors.iter().zip(&mistake.wanted).all(is_wanted);
    if errors.len() != mistake.wanted.len() || !are_wanted {
        outcome
            .problems
            .push(format!("other errors are wanted than {}", said(&errors)));
    }
    check_quick_fix(
        &mistake.project,
        &errors,
        mistake.fixed.as_ref(),
        &mut outcome,
    );
    outcome
}

fn said(errors: &[Found]) -> String {
    match errors {
        [] => String::from("none"),
        errors => errors
            .iter()
            .map(Found::to_string)
            .collect::<Vec<_>>()
            .join(" and "),
    }
}
