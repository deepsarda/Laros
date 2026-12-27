//! What people really write stays correct over more lines too. Random programs hardly ever hold a line
//! as an app has it, so [`crate::broken_lines`] misses what goes wrong only there. Here, the line breaks
//! go into the example apps, the spec's examples and the correct programs of `programs/`.

use std::collections::BTreeSet;
use std::fs;
use std::ops::Range;
use std::path::Path;
use std::sync::OnceLock;
use std::thread;

use laros_docs::{Entry, choose_entry};
use laros_syntax::{SyntaxKind as K, SyntaxNode};
use laros_test_support::fuzz::spec_examples;
use laros_test_support::programs::{mistakes, words};
use laros_test_support::threads_to_start;

use crate::broken_lines::{check_continues, places};
use crate::invariants::{file, parse};
use crate::tree_shape::{clean_shape, shape_if_clean};

/// Each text is read this many times, with a line break at every sixth place. With all of them at once, no
/// line is left as somebody writes it, and one at a time takes minutes.
const APART: usize = 6;

/// A correct text, and the parser entry that reads it.
type Text = (&'static str, String);

/// Adds the text of each Laros file below `folder`.
fn add_files(folder: &Path, texts: &mut Vec<Text>) {
    for entry in fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("a file or a folder").path();
        if path.is_dir() {
            add_files(&path, texts);
        } else if path.extension().is_some_and(|end| end == "lr") {
            texts.push(("file", fs::read_to_string(&path).expect("a file")));
        }
    }
}

/// Everything in `programs/` that's correct.
fn programs() -> Vec<Text> {
    let mut projects = Vec::new();
    for mistake in mistakes() {
        projects.extend(mistake.fixed);
        projects.extend(mistake.corrected);
        projects.extend(mistake.lookalikes);
    }
    for word in words() {
        projects.extend(word.mistakes.into_iter().filter_map(|wrong| wrong.fixed));
        projects.extend(word.corrected);
        projects.extend(word.lookalikes);
    }
    let files = projects.into_iter().flat_map(|project| project.files);
    let laros = files.filter(|(path, _)| path.ends_with(".lr"));
    laros.map(|(_, text)| ("file", text)).collect()
}

/// Each declaration of all of them, once and alone: a break changes nothing outside of its own. What
/// holds no declaration stays whole, and what isn't clean is left out, as an example of a mistake.
fn texts() -> &'static BTreeSet<Text> {
    static TEXTS: OnceLock<BTreeSet<Text>> = OnceLock::new();
    TEXTS.get_or_init(|| {
        let mut all = programs();
        let apps = "../laros-db/tests/correct_programs/apps";
        add_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join(apps), &mut all);
        all.extend(spec_examples().into_iter().map(|example| {
            let entry = match choose_entry(&example.text) {
                Entry::File => "example file",
                Entry::Body => "body",
                Entry::MatchArms => "match arms",
                Entry::Content => "content",
                Entry::ConfigEntries => "config",
            };
            (entry, example.text)
        }));
        let mut texts = BTreeSet::new();
        for (entry, text) in all {
            let parsed = parse(entry, &file(), &text);
            if entry.ends_with("file") {
                let declarations = parsed.syntax().children();
                texts.extend(declarations.map(|it| (entry, format!("{}\n", it.text()))));
            } else {
                texts.insert((entry, text));
            }
        }
        texts.retain(|(entry, text)| clean_shape(entry, text).is_ok());
        assert!(texts.len() > 3_000, "only {} texts", texts.len());
        texts
    })
}

/// What a line break changes in `text`, or its error without one.
fn problems((entry, text): &Text) -> Vec<String> {
    let parsed = parse(entry, &file(), text);
    let before = match shape_if_clean(&parsed) {
        Ok(before) => before,
        Err(error) => return vec![format!("{error}\n      without a break: {text:?}")],
    };
    let places = places(&parsed.syntax(), *entry != "content");
    let parts = (0..APART.min(places.len())).map(|first| {
        let part: Vec<usize> = places[first..].iter().copied().step_by(APART).collect();
        check_continues(entry, text, &part, &before)
    });
    parts.filter_map(Result::err).map(|it| it.detail).collect()
}

/// What a line break changes in any of `texts`.
fn all_problems(texts: &[Text]) -> Vec<String> {
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let share = texts.len().div_ceil(threads_to_start(threads));
    thread::scope(|scope| {
        let shares = texts.chunks(share);
        let started: Vec<_> = shares
            .map(|share| scope.spawn(move || share.iter().flat_map(problems).collect::<Vec<_>>()))
            .collect();
        let done = started.into_iter();
        done.flat_map(|it| it.join().expect("no panic")).collect()
    })
}

/// The text of `root` with `make(Theme.Dark)` for each call that stands in no other. What calls a
/// member keeps what's before its name.
fn with_a_name_in_its_calls(root: &SyntaxNode) -> String {
    let calls = root.descendants().filter(|it| it.kind() == K::CALL_EXPR);
    let is_in_a_call =
        |call: &SyntaxNode| (call.ancestors().skip(1)).any(|it| it.kind() == K::ARG_LIST);
    let mut changes: Vec<(Range<usize>, &str)> = Vec::new();
    for call in calls.filter(|call| !is_in_a_call(call)) {
        let called = call.first_child().expect("what it calls");
        let tokens = called.children_with_tokens();
        let names = tokens.filter(|it| it.kind() == K::NAME);
        changes.extend(names.last().map(|it| (it.text_range().into(), "make")));
        let arguments = call.children().filter(|it| it.kind() == K::ARG_LIST);
        changes.extend(arguments.map(|it| (it.text_range().into(), "(Theme.Dark)")));
    }
    changes.sort_by_key(|(range, _)| range.start);
    let mut text = root.text().to_string();
    for (range, with) in changes.into_iter().rev() {
        text.replace_range(range, with);
    }
    text
}

#[test]
fn a_line_break_that_only_continues_changes_nothing_in_real_programs() {
    let texts: Vec<Text> = texts().iter().cloned().collect();
    assert_eq!(all_problems(&texts), [""; 0]);
}

/// At a line's start, a call with a name that has a capital letter reads like a type and its
/// parentheses. In `make(Theme.Dark) cleanup {`, the next word then looks like what's declared.
#[test]
fn a_line_break_that_only_continues_changes_nothing_around_a_name_in_a_call() {
    let with_calls = texts().iter().filter_map(|(entry, text)| {
        let changed = with_a_name_in_its_calls(&parse(entry, &file(), text).syntax());
        (changed != *text).then_some((*entry, changed))
    });
    let texts: BTreeSet<Text> = with_calls.collect();
    let texts: Vec<Text> = texts.into_iter().collect();
    assert_eq!(all_problems(&texts), [""; 0]);
}
