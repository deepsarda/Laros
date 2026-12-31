//! The measure of the graph: `left.txt` has a line for each printed answer, and for each error, warning and
//! lint, that isn't right yet. A line may only go. The test fails when one of the list is right already,
//! and when one that isn't on it is wrong.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use laros_test_support::programs::{Waiting, mistakes, updates_records};

use crate::answers::outcome;

/// What the list may name, by letter, and how many there are: `P1` to `P38`, and so on.
const PRINTED: (char, usize) = ('P', 38);
const ROWS: [(char, usize); 3] = [('E', 57), ('W', 8), ('N', 12)];

/// Whether each is right. If it isn't, what's wrong.
type Outcomes = BTreeMap<String, Result<(), String>>;

#[test]
fn each_answer_and_error_that_is_not_right_yet_stands_on_the_list_and_no_other_does() {
    let mut outcomes = printed_answers();
    outcomes.extend(rows());

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/left.txt");
    let mut text = fs::read_to_string(&path).expect("the list");
    if updates_records() {
        text = without_what_is_right(&text, &outcomes);
        fs::write(&path, &text).expect("the list is written");
    }
    let listed = listed(&text);
    // Written to the stream itself, since the test harness hides what a passing test prints.
    let (left, all) = (listed.len(), outcomes.len());
    writeln!(
        io::stderr(),
        "{left} of the graph's {all} answers and errors are left"
    )
    .expect("stderr");
    let wrong = wrong(&listed, &outcomes);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn names((letter, count): (char, usize)) -> impl Iterator<Item = String> {
    (1..=count).map(move |n| format!("{letter}{n}"))
}

/// The answers that the design prints.
fn printed_answers() -> Outcomes {
    let not_written = || Err(String::from("no file of `answers/` has it yet"));
    let outcomes = names(PRINTED).map(|name| {
        let outcome = outcome(&name).unwrap_or_else(not_written);
        (name, outcome)
    });
    outcomes.collect()
}

/// The errors, warnings and lints. One is right when some mistake names it, and all that do have their errors.
/// `wrong_programs` runs them, and keeps the list of those that wait.
fn rows() -> Outcomes {
    let mistakes = mistakes();
    let waiting = Waiting::read("mistakes");
    let mut rows: BTreeMap<String, Vec<&str>> = ROWS
        .into_iter()
        .flat_map(names)
        .map(|row| (row, Vec::new()))
        .collect();
    for mistake in &mistakes {
        for row in &mistake.rows {
            let of_row = rows.get_mut(row);
            let of_row = of_row.unwrap_or_else(|| panic!("{}: there's no {row}", mistake.title));
            of_row.push(&mistake.title);
        }
    }
    let outcome = |of_row: Vec<&str>| {
        if of_row.is_empty() {
            return Err(String::from("no mistake names it"));
        }
        let wait: Vec<&str> = of_row
            .into_iter()
            .filter(|title| waiting.has(title))
            .collect();
        match wait.is_empty() {
            true => Ok(()),
            false => Err(format!("these mistakes wait: {}", wait.join("; "))),
        }
    };
    rows.into_iter()
        .map(|(row, of_row)| (row, outcome(of_row)))
        .collect()
}

/// What a line of the list names: its first word. The lines above the first empty one are for the reader.
fn listed(text: &str) -> BTreeSet<String> {
    let lines = text.lines().skip_while(|line| !line.is_empty());
    lines
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

fn without_what_is_right(text: &str, outcomes: &Outcomes) -> String {
    let is_right = |name: &str| matches!(outcomes.get(name), Some(Ok(())));
    let stays = |line: &&str| !line.split_whitespace().next().is_some_and(is_right);
    text.split_inclusive('\n').filter(stays).collect()
}

fn wrong(listed: &BTreeSet<String>, outcomes: &Outcomes) -> Vec<String> {
    let unknown = listed.iter().filter(|name| !outcomes.contains_key(*name));
    let mut wrong: Vec<String> = unknown
        .map(|name| format!("{name}: there's no such answer"))
        .collect();
    for (name, outcome) in outcomes {
        match (outcome, listed.contains(name)) {
            (Ok(()), true) => wrong.push(format!("{name}: is right, so its line leaves the list")),
            (Err(why), false) => wrong.push(format!("{name}: {why}")),
            (Ok(()), false) | (Err(_), true) => {}
        }
    }
    wrong
}

#[test]
fn only_a_line_that_is_right_leaves_the_list() {
    let text =
        "What's left, for the reader.\n\nE1   changes state\nE2   starts a call\nE9   is gone\n";
    let not_yet = || Err(String::from("not yet"));
    let outcomes = [
        ("E1", Ok(())),
        ("E2", not_yet()),
        ("E3", not_yet()),
        ("E4", Ok(())),
    ];
    let outcomes: Outcomes = outcomes
        .map(|(name, outcome)| (name.to_owned(), outcome))
        .into();
    assert_eq!(
        wrong(&listed(text), &outcomes),
        [
            "E9: there's no such answer",
            "E1: is right, so its line leaves the list",
            "E3: not yet",
        ]
    );
    assert_eq!(
        without_what_is_right(text, &outcomes),
        "What's left, for the reader.\n\nE2   starts a call\nE9   is gone\n"
    );
}
