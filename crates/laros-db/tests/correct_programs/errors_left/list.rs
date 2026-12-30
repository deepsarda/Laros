//! The list of the errors that are left: how often each code comes for each program.

mod tests;

use std::collections::BTreeMap;
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use laros_diagnostics::{PlacedDiagnostic, render_terminal};
use laros_test_support::programs::updates_records;

/// A program's name and an error's code.
type Key = (String, String);

/// How many errors there are of each.
type Counts = BTreeMap<Key, usize>;

/// Stands between a line's parts. A line is read from its end, so a program's name may hold one.
const GAP: &str = "  ";

fn path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/correct_programs/errors_left.txt")
}

/// How many errors the list has for `program`.
pub(crate) fn listed_for(program: &str) -> usize {
    let listed = read(&fs::read_to_string(path()).expect("the list"));
    let of_program = listed.iter().filter(|((name, _), _)| name == program);
    of_program.map(|(_, count)| count).sum()
}

/// Asserts that `found`, each program with its errors, is just what the list has, and gives how many
/// errors that are.
///
/// With `LAROS_UPDATE_RECORDS=1` it takes off the list what's gone, as the other lists do. Only
/// `LAROS_UPDATE_RECORDS=anew` adds what's new.
#[track_caller]
pub(super) fn assert_on_the_list(found: Vec<(String, Vec<PlacedDiagnostic>)>) -> usize {
    let mut errors: BTreeMap<Key, Vec<PlacedDiagnostic>> = BTreeMap::new();
    for (program, of_program) in found {
        for error in of_program {
            let key = (program.clone(), error.code.as_str().to_owned());
            errors.entry(key).or_default().push(error);
        }
    }
    let counts: Counts = errors
        .iter()
        .map(|(key, of_key)| (key.clone(), of_key.len()))
        .collect();

    let path = path();
    let mut text = fs::read_to_string(&path).expect("the list");
    let adds = env::var_os("LAROS_UPDATE_RECORDS").is_some_and(|value| value == "anew");
    if adds || updates_records() {
        let kept = if adds {
            counts.clone()
        } else {
            without_what_is_gone(&read(&text), &counts)
        };
        text = written(&text, &kept);
        fs::write(&path, &text).expect("the list is written");
    }
    let report = report(&text, &counts, |key| render_terminal(&errors[key]));
    assert!(report.is_empty(), "{report}");
    total(&counts)
}

/// What's wrong with the list `text` when there are `found`. `shown` gives the errors of a program and a
/// code as people see them. Empty: nothing.
fn report(text: &str, found: &Counts, shown: impl Fn(&Key) -> String) -> String {
    let listed = read(text);
    let of = |counts: &Counts, key: &Key| counts.get(key).copied().unwrap_or(0);
    let mut report = String::new();
    for (key, &count) in found {
        let before = of(&listed, key);
        if count > before {
            let (program, code) = key;
            let new = count - before;
            let errors = shown(key);
            write!(
                report,
                "\n{program}: {new} new {code}, of these {count}:\n{errors}"
            )
            .expect("a string");
        }
    }
    let gone = listed
        .iter()
        .filter(|(key, count)| of(found, key) < **count);
    let gone =
        gone.map(|(key, &count)| format!("{}, and now {}\n", line(key, count), of(found, key)));
    let gone: String = gone.collect();
    if !gone.is_empty() {
        write!(
            report,
            "\nFewer than the list has. `LAROS_UPDATE_RECORDS=1` takes them off:\n{gone}"
        )
        .expect("a string");
    }
    if report.is_empty() && written(text, &listed) != text {
        report.push_str(
            "\nThe list's order or its total is wrong. `LAROS_UPDATE_RECORDS=1` writes it right.\n",
        );
    }
    if !report.is_empty() {
        let (now, before) = (total(found), total(&listed));
        report.insert_str(
            0,
            &format!("Errors in correct programs: {now}. The list has {before}.\n"),
        );
    }
    report
}

/// The counts of the list, none above what there's of `found`.
fn without_what_is_gone(listed: &Counts, found: &Counts) -> Counts {
    let still = |(key, &count): (&Key, &usize)| Some((key.clone(), count.min(*found.get(key)?)));
    listed.iter().filter_map(still).collect()
}

fn total(counts: &Counts) -> usize {
    counts.values().sum()
}

fn line((program, code): &Key, count: usize) -> String {
    format!("{program}{GAP}{code}{GAP}{count}")
}

/// The lines of the list below its first empty one. A program and a code that stand there twice, as after
/// a merge, count once, with the lower number.
fn read(text: &str) -> Counts {
    let lines = text.lines().skip_while(|line| !line.is_empty());
    let mut counts = Counts::new();
    for line in lines.filter(|line| !line.is_empty()) {
        let mut parts = line.rsplitn(3, GAP);
        let count: Option<usize> = parts.next().and_then(|count| count.parse().ok());
        let (Some(count), Some(code), Some(program)) = (count, parts.next(), parts.next()) else {
            panic!(
                "a line has a program, a code and a number, with two spaces between them: {line:?}"
            );
        };
        let key = (program.to_owned(), code.to_owned());
        counts
            .entry(key)
            .and_modify(|other| *other = count.min(*other))
            .or_insert(count);
    }
    counts
}

/// The list `text` with `counts`: their total in the first line, what else its introduction says, and a
/// line for each.
fn written(text: &str, counts: &Counts) -> String {
    let introduction = text.lines().skip(1).take_while(|line| !line.is_empty());
    let mut lines = vec![format!(
        "Errors left in correct programs: {}",
        total(counts)
    )];
    lines.extend(introduction.map(str::to_owned));
    if !counts.is_empty() {
        lines.push(String::new());
        lines.extend(counts.iter().map(|(key, &count)| line(key, count)));
    }
    lines.join("\n") + "\n"
}
