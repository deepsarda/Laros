//! The lists of what isn't done yet. They only get shorter: a test fails when an entry isn't needed any
//! more.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use super::{Mistake, folder, updates_records};

/// What a program gives today, beside what it should give.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    /// What isn't as it should be. None: it's done.
    pub problems: Vec<String>,
    /// Whether a line that should have an error has none.
    pub is_silent: bool,
}

/// The words or the mistakes that wait: those that don't give the errors wanted yet, and of these the
/// ones with a line that has no error at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub(super) not_done: BTreeSet<String>,
    pub(super) silent: BTreeSet<String>,
}

impl Waiting {
    /// The two lists of `what`, which is `words` or `mistakes`.
    #[must_use]
    pub fn read(what: &str) -> Self {
        let [not_done, silent] = paths(what).map(|path| {
            let text = fs::read_to_string(&path);
            entries(&text.unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        });
        Self { not_done, silent }
    }

    /// Whether `key` doesn't give the errors wanted yet.
    #[must_use]
    pub fn has(&self, key: &str) -> bool {
        self.not_done.contains(key)
    }

    /// Asserts that each of `outcomes` is done, or stands on the lists where it belongs, and that
    /// nothing else does. With [`updates_records`] it takes what's done off the lists of `what`.
    #[track_caller]
    pub fn assert_settled(self, what: &str, outcomes: &BTreeMap<String, Outcome>) {
        let settled = self.settled(outcomes);
        if updates_records() && settled != self {
            let lists = [&settled.not_done, &settled.silent];
            for (path, entries) in paths(what).iter().zip(lists) {
                let text = fs::read_to_string(path).expect("a list");
                fs::write(path, with_entries(&text, entries)).expect("the list is written");
            }
            settled.assert_right(outcomes);
        } else {
            self.assert_right(outcomes);
        }
    }

    #[track_caller]
    fn assert_right(&self, outcomes: &BTreeMap<String, Outcome>) {
        let wrong = self.wrong(outcomes);
        assert!(
            wrong.is_empty(),
            "{} of them:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    /// The lists without the entries that aren't needed any more. None is ever added.
    pub(super) fn settled(&self, outcomes: &BTreeMap<String, Outcome>) -> Self {
        let still = |entries: &BTreeSet<String>, waits: fn(&Outcome) -> bool| {
            let waits = |key: &&String| outcomes.get(*key).is_some_and(waits);
            entries.iter().filter(waits).cloned().collect()
        };
        Self {
            not_done: still(&self.not_done, |outcome| !outcome.problems.is_empty()),
            silent: still(&self.silent, |outcome| outcome.is_silent),
        }
    }

    /// What's wrong with the lists, or with what isn't on them.
    pub(super) fn wrong(&self, outcomes: &BTreeMap<String, Outcome>) -> Vec<String> {
        let settled = self.settled(outcomes);
        let done = self.not_done.difference(&settled.not_done);
        let done = done.map(|key| format!("{key}: is done, so it leaves the list"));
        let heard = self.silent.difference(&settled.silent);
        let heard = heard.map(|key| format!("{key}: has its errors, so it leaves the silent ones"));
        let mut wrong: Vec<String> = done.chain(heard).collect();
        for (key, outcome) in outcomes {
            if outcome.is_silent && !self.silent.contains(key) {
                wrong.push(format!(
                    "{key}: has lost an error: {}",
                    outcome.problems.join("; ")
                ));
            } else if !outcome.problems.is_empty() && !self.not_done.contains(key) {
                wrong.push(format!("{key}: {}", outcome.problems.join("\n    ")));
            }
        }
        wrong
    }
}

/// Asserts that each of `mistakes` has a lookalike, or stands on the list of those that have none yet, and
/// that nothing else does. With [`updates_records`] it takes those with one off that list.
#[track_caller]
pub fn assert_lookalikes(mistakes: &[Mistake]) {
    let without = mistakes
        .iter()
        .filter(|mistake| mistake.lookalikes.is_empty());
    let without = without.map(|mistake| mistake.title.clone()).collect();
    let list = folder().join("waiting/mistakes_without_a_lookalike.txt");
    assert_on_the_list(&list, &without, wrong_lookalikes);
}

/// Asserts that the list at `path` has just the entries `found`. `wrong` gets the entries of the list and
/// those `found`, and says what's wrong. With [`updates_records`] what's gone leaves the list.
#[track_caller]
pub fn assert_on_the_list(
    path: &Path,
    found: &BTreeSet<String>,
    wrong: impl Fn(&BTreeSet<String>, &BTreeSet<String>) -> Vec<String>,
) {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut listed = entries(&text);
    if updates_records() && !listed.is_subset(found) {
        listed.retain(|entry| found.contains(entry));
        fs::write(path, with_entries(&text, &listed)).expect("the list is written");
    }
    let wrong = wrong(&listed, found);
    assert!(
        wrong.is_empty(),
        "{} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// What's wrong when `without` have no lookalike, and `listed` stand on the list of those.
pub(super) fn wrong_lookalikes(
    listed: &BTreeSet<String>,
    without: &BTreeSet<String>,
) -> Vec<String> {
    let new = without.difference(listed);
    let new = new.map(|title| {
        format!("{title}: has no `--- lookalike`, a correct program that looks like the wrong one")
    });
    let done = listed.difference(without);
    let done = done.map(|title| format!("{title}: has a lookalike, so it leaves the list"));
    new.chain(done).collect()
}

fn paths(what: &str) -> [PathBuf; 2] {
    let folder = folder().join("waiting");
    ["not_done", "silent"].map(|list| folder.join(format!("{what}_{list}.txt")))
}

/// The entries of a list: its lines below the first empty one.
pub(super) fn entries(text: &str) -> BTreeSet<String> {
    let lines = text.lines().skip_while(|line| !line.is_empty());
    let lines = lines.filter(|line| !line.is_empty());
    lines.map(str::to_owned).collect()
}

/// The list `text` with only `entries`, and its introduction as it is. With none it ends there, since git
/// takes an empty line at a file's end for a mistake.
pub(super) fn with_entries(text: &str, entries: &BTreeSet<String>) -> String {
    let introduction = text.lines().take_while(|line| !line.is_empty());
    let mut lines: Vec<String> = introduction.map(str::to_owned).collect();
    if !entries.is_empty() {
        lines.push(String::new());
        lines.extend(entries.iter().cloned());
    }
    lines.join("\n") + "\n"
}
