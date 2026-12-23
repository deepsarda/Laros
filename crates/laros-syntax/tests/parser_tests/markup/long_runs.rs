//! The same broken piece of markup thousands of times over. What an `@if`, an `@for` or an `else`
//! with no block looks ahead for is read once, however many follow it, so a parse takes time in
//! step with its input. The errors are the few the rules give: a comment never closed runs to the
//! end of the file, and what it hides is no mistake of its own.

use std::ops::Range;
use std::sync::mpsc::channel;
use std::time::Duration;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Checked, Diag, Entry, at, check, diag, test_file};

const REPEATS: usize = 16_000;

/// Each of these runs parses in a fifth of a second in a debug build. A parse that looked ahead
/// again at every repeat took from 14 seconds to over a minute on the same machine.
const DEADLINE: Duration = Duration::from_secs(5);

/// Parses `unit` repeated [`REPEATS`] times as markup, and fails unless that's over by
/// [`DEADLINE`].
fn parsed_in_time(unit: &str) -> (String, Checked) {
    let input = unit.repeat(REPEATS);
    let (done, parsed) = channel();
    let text = input.clone();
    std::thread::spawn(move || {
        Entry::Content.parse(&test_file(), &text);
        // The test may have given up by now.
        let _ = done.send(());
    });
    parsed
        .recv_timeout(DEADLINE)
        .unwrap_or_else(|_| panic!("{REPEATS} of {unit:?} didn't parse in {DEADLINE:?}"));
    let checked = check(Entry::Content, &input);
    (input, checked)
}

/// The error of the `/*` at the start of `range`, which nothing closes before the file's end.
fn comment_left_open(input: &str, range: Range<usize>) -> Diag {
    diag(
        Code::S041,
        range.clone(),
        &input[range],
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->, and close it with --> where the comment ends.",
    )
}

fn else_with_no_braces(input: &str) -> Diag {
    diag(
        Code::S025,
        at(input, "else", 0),
        "else",
        "`else` looks like an else without its braces",
        "Write `else { … }`. To show the text \"else\", write `@{\"else\"}`.",
    )
}

/// Asserts the tree's top level: one `construct`, white space, and one comment with the rest of
/// the file.
fn assert_one_construct_and_its_comment(input: &str, checked: &Checked, construct: SyntaxKind) {
    let opener = at(input, "/*", 0).start;
    let top: Vec<(SyntaxKind, usize)> = checked
        .root()
        .children_with_tokens()
        .map(|child| (child.kind(), usize::from(child.text_range().end())))
        .collect();
    assert_eq!(
        top,
        [
            (construct, opener - 1),
            (SyntaxKind::WHITESPACE, opener),
            (SyntaxKind::COMMENT, input.len()),
        ]
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 0);
}

#[test]
fn thousands_of_ifs_each_before_an_open_comment_are_the_first_comments_error() {
    let (input, checked) = parsed_in_time("@if (a) /* ");
    let opener = at(&input, "/*", 0).start;
    assert_eq!(
        checked.diags,
        [comment_left_open(&input, opener..input.len())]
    );
    assert_one_construct_and_its_comment(&input, &checked, SyntaxKind::MARKUP_IF);
}

#[test]
fn thousands_of_fors_each_before_an_open_comment_are_the_first_comments_error() {
    let (input, checked) = parsed_in_time("@for (Todo t of ts; key t.id) /* ");
    let opener = at(&input, "/*", 0).start;
    assert_eq!(
        checked.diags,
        [comment_left_open(&input, opener..input.len())]
    );
    assert_one_construct_and_its_comment(&input, &checked, SyntaxKind::MARKUP_FOR);
}

#[test]
fn thousands_of_elses_each_before_an_open_comment_are_the_first_elses_errors() {
    let (input, checked) = parsed_in_time("@if (a) {x} else /* ");
    let opener = at(&input, "/*", 0).start;
    assert_eq!(
        checked.diags,
        [
            else_with_no_braces(&input),
            comment_left_open(&input, opener..input.len()),
        ]
    );
    assert_one_construct_and_its_comment(&input, &checked, SyntaxKind::MARKUP_IF);
}

/// A `//` runs to its line's end, and all of these stand on one line.
#[test]
fn thousands_of_elses_each_before_two_slashes_are_the_first_elses_error() {
    let (input, checked) = parsed_in_time("@if (a) {x} else // ");
    assert_eq!(checked.diags, [else_with_no_braces(&input)]);
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 1);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 1);
    assert_eq!(checked.count(SyntaxKind::ERROR), 0);
}

/// The same pieces well written, each a construct of its own with no error.
#[test]
fn thousands_of_whole_ifs_with_an_else_are_clean() {
    let (_, checked) = parsed_in_time("@if (a) {x} else {y} ");
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), REPEATS);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), REPEATS);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2 * REPEATS);
}
