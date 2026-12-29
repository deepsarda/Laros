//! The errors of `app.config.lr` (API reference → 17. Configuration, setting by setting; what a
//! message says, `docs/errors.md` → The config file).
//!
//! The files are written as text. Each starts with `== ` and what it shows, marks the place of each
//! error with `«…»`, and lists the errors below it in the order they stand: a line for each, with the
//! name of its message, the words that are filled in, and `[writes …]` where `laros fix` can do it. A
//! file with no such lines has no error. Each file is also checked with its quick fixes made: "none after the quick fix"
//! (`docs/errors.md` → How a message is tested).

mod as_printed;
mod each_setting;
mod files_of_other_tools;
mod icons;
mod mistakes;
mod settings_together;
mod unfinished_files;
mod values;
mod values_in_fixed_texts;
mod variables;

use std::ops::Range;

use laros_db::DbLocate;
use laros_diagnostics::Message;
use laros_test_support::programs;

use crate::edits::with_safety;
use crate::{errors_as, project};

/// The files a config imports in these tests.
const BESIDE: [(&str, &str); 7] = [
    ("app-icon.png", ""),
    ("round-icon.PNG", ""),
    ("app-icon.svg", ""),
    ("photo.jpg", ""),
    ("clip.mp4", ""),
    ("lib/port.lr", "newtype Port(number)\n"),
    (
        "lib/hosts.lr",
        "string host = \"https://todos.example\"\nfunction string address() { return host }\n",
    ),
];

/// Asserts that each config file of `cases` has the errors written below it, and no other.
#[track_caller]
fn assert_files(cases: &str) {
    assert_files_at("app.config.lr", cases);
}

/// The same for files that stand at `path`.
#[track_caller]
fn assert_files_at(path: &str, cases: &str) {
    let cases = cases.trim_start().strip_prefix("== ").expect("a title");
    let wrong: Vec<String> = cases
        .split("\n== ")
        .filter_map(|case| {
            let (title, rest) = case.split_once('\n').expect("a title and a file");
            let expected = rest.trim_end();
            let lines: Vec<&str> = expected.lines().collect();
            let end = lines.iter().position(|line| line.starts_with("! "));
            let mut marked = lines[..end.unwrap_or(lines.len())].join("\n");
            // A `«»` below the last line stands at the file's end, behind the line break.
            if !marked.ends_with("\n«»") {
                marked.push('\n');
            }
            let text = marked.replace(['«', '»'], "");
            let found = with_its_errors(path, &text);
            if found != expected {
                return Some(format!("{title}, found:\n{found}\n\nexpected:\n{expected}"));
            }
            let after = wrong_after_the_quick_fixes(path, &text)?;
            Some(format!("{title}, {after}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n---- "));
}

/// The file `text` at `path` with its errors marked and listed below it, as [`assert_files`] reads them.
fn with_its_errors(path: &str, text: &str) -> String {
    let mut marks = Vec::new();
    let mut said = String::new();
    for (at, words) in errors_at(path, text) {
        if at.is_empty() {
            marks.push((at.start, 1, "«»"));
        } else {
            // At one place an outer mark opens first and closes last.
            marks.push((at.start, 1, "«"));
            marks.push((at.end, 0, "»"));
        }
        said += &format!("\n! {words}");
    }
    marks.sort_by_key(|&(at, opens, _)| (at, opens));
    let mut marked = String::from(text);
    for (at, _, mark) in marks.into_iter().rev() {
        marked.insert_str(at, mark);
    }
    String::from(marked.trim_end()) + &said
}

/// The errors of the file `text` at `path`: the place of each, and what it says, by name.
fn errors_at(path: &str, text: &str) -> Vec<(Range<usize>, String)> {
    let mut files = BESIDE.to_vec();
    files.push((path, text));
    let (db, _) = project(&files);
    let by_name = |message: &Message, locate: &DbLocate<'_>| {
        let (name, filled) = (message.name(), message.words(locate).collect());
        programs::Message { name, filled }.to_string()
    };
    let errors = errors_as(&db, &files, by_name)
        .into_iter()
        .map(|(_, at, words)| {
            let at = at.expect("an error at a place in the file");
            (at.start as usize..at.end as usize, words)
        });
    errors.collect()
}

/// What's wrong with `text` once `laros fix` has made its quick fixes, if anything: the errors that have
/// none should be all that's left.
fn wrong_after_the_quick_fixes(path: &str, text: &str) -> Option<String> {
    let mut fixes = Vec::new();
    let mut others = Vec::new();
    for (at, words) in errors_at(path, text) {
        match quick_fix(&at, &words) {
            Some((over, new)) => fixes.push((over.start, over.end, new.to_owned())),
            None => others.push(words),
        }
    }
    fixes.sort();
    let mut fixed = text.to_owned();
    for (start, end, new) in fixes.iter().rev() {
        fixed.replace_range(*start..*end, new);
    }
    let left: Vec<String> = errors_at(path, &fixed)
        .into_iter()
        .map(|(_, words)| words)
        .collect();
    (left != others).then(|| {
        let (left, others) = (left.join("\n"), others.join("\n"));
        format!("after its quick fixes:\n{fixed}\nfound:\n{left}\n\nexpected:\n{others}")
    })
}

/// The bytes that the quick fix of an error replaces, and its text, from the end of the error's `words`:
/// `[writes keptPages]` over the error's own place, or `[writes : over 14..15]`, and then maybe that it
/// changes what the code does.
fn quick_fix<'w>(at: &Range<usize>, words: &'w str) -> Option<(Range<usize>, &'w str)> {
    let words = words
        .strip_suffix(&with_safety(String::new(), true))
        .unwrap_or(words);
    let (_, written) = words.strip_suffix(']')?.rsplit_once(" [writes ")?;
    let elsewhere = written.rsplit_once(" over ").and_then(|(text, over)| {
        let (start, end) = over.split_once("..")?;
        Some((start.parse().ok()?..end.parse().ok()?, text))
    });
    Some(elsewhere.unwrap_or((at.clone(), written)))
}
