//! The lists of what waits only get shorter.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use super::super::waiting::{entries, with_entries, wrong_lookalikes};
use super::super::{Outcome, Waiting, folder};

fn set(entries: &[&str]) -> BTreeSet<String> {
    entries.iter().map(|&entry| entry.to_owned()).collect()
}

fn waiting(not_done: &[&str], silent: &[&str]) -> Waiting {
    Waiting {
        not_done: set(not_done),
        silent: set(silent),
    }
}

/// What the programs `done`, `unlike` and `mute` give: all as it should be, another error, none.
fn outcomes() -> BTreeMap<String, Outcome> {
    let outcome = |problems: &[&str], is_silent| Outcome {
        problems: problems.iter().map(|&problem| problem.to_owned()).collect(),
        is_silent,
    };
    BTreeMap::from([
        (String::from("done"), outcome(&[], false)),
        (String::from("unlike"), outcome(&["x", "y"], false)),
        (String::from("mute"), outcome(&["z"], true)),
    ])
}

#[test]
fn what_waits_stands_on_the_lists_and_nothing_else_does() {
    let right = waiting(&["mute", "unlike"], &["mute"]);
    assert_eq!(right.wrong(&outcomes()), Vec::<String>::new());
    assert_eq!(right.settled(&outcomes()), right);
}

#[test]
fn an_entry_that_is_not_needed_any_more_must_go() {
    let lists = waiting(&["done", "gone", "mute", "unlike"], &["mute", "unlike"]);
    let expected = [
        "done: is done, so it leaves the list",
        "gone: is done, so it leaves the list",
        "unlike: has its errors, so it leaves the silent ones",
    ];
    assert_eq!(lists.wrong(&outcomes()), expected);
    assert_eq!(
        lists.settled(&outcomes()),
        waiting(&["mute", "unlike"], &["mute"])
    );
}

#[test]
fn a_program_that_stands_on_no_list_must_be_as_wanted() {
    let expected = ["mute: has lost an error: z", "unlike: x\n    y"];
    assert_eq!(waiting(&[], &[]).wrong(&outcomes()), expected);
    // No entry is ever added.
    assert_eq!(waiting(&[], &[]).settled(&outcomes()), waiting(&[], &[]));
}

#[test]
fn a_program_that_waits_for_its_error_must_still_have_one() {
    let lists = waiting(&["mute", "unlike"], &[]);
    assert_eq!(lists.wrong(&outcomes()), ["mute: has lost an error: z"]);
}

#[test]
fn a_mistake_without_a_lookalike_stands_on_its_list_and_one_that_has_it_does_not() {
    let without = set(&["new", "old"]);
    assert_eq!(wrong_lookalikes(&without, &without), Vec::<String>::new());
    assert_eq!(
        wrong_lookalikes(&set(&["done", "old"]), &without),
        [
            "new: has no `--- lookalike`, a correct program that looks like the wrong one",
            "done: has a lookalike, so it leaves the list",
        ]
    );
}

#[test]
fn the_lists_are_written_as_they_are_read() {
    let text = "What it holds,\nover two lines.\n\nname: a\nname: b\n";
    assert_eq!(entries(text), set(&["name: a", "name: b"]));
    let shorter = "What it holds,\nover two lines.\n\nname: b\n";
    assert_eq!(with_entries(text, &set(&["name: b"])), shorter);
    let empty = "What it holds,\nover two lines.\n";
    assert_eq!(with_entries(text, &set(&[])), empty);
    assert_eq!(entries(empty), set(&[]));

    for file in fs::read_dir(folder().join("waiting")).expect("the lists") {
        let path = file.expect("a file").path();
        let text = fs::read_to_string(&path).expect("its text");
        assert_eq!(
            with_entries(&text, &entries(&text)),
            text,
            "{}",
            path.display()
        );
    }
}
