//! The same piece of markup over and over, broken or whole. What an `@if`, an `@for` or an `else`
//! with no block looks ahead for is read once, however many follow it, so a parse takes time in
//! step with its input. The errors are the few the rules give: a comment never closed runs to the
//! end of the file, and what it hides is no mistake of its own.

use std::ops::Range;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;
use laros_test_support::fuzz::growth::{Shape, assert_linear};

use crate::recovery::mistakes;
use crate::{Checked, Diag, Entry, at, check, diag, test_file};

/// How often a piece stands in the text whose errors and tree are asserted.
const REPEATS: usize = 1_000;

/// How many times over the growth check's texts are parsed as one: 16 KB and 128 KB instead of 2 KB
/// and 16 KB. On the short ones, a parse that looks ahead too often still spends most of its time on
/// what isn't looking ahead.
const LONGER: usize = 8;

const IF_BEFORE_A_COMMENT: &str = "@if (a) /* ";
const FOR_BEFORE_A_COMMENT: &str = "@for (Todo t of ts; key t.id) /* ";
const ELSE_BEFORE_A_COMMENT: &str = "@if (a) {x} else /* ";
const ELSE_BEFORE_SLASHES: &str = "@if (a) {x} else // ";
const WHOLE_IF: &str = "@if (a) {x} else {y} ";

/// `piece` written many times over, for the growth check.
const fn repeated(name: &'static str, piece: &'static str) -> Shape {
    Shape {
        name,
        levels: 0,
        before: "",
        open: piece,
        middle: "",
        close: "",
        after: "",
    }
}

/// Eight times as many pieces take about eight times as long, on any machine. A parse that looked
/// ahead again at every one of them would take up to 64 times as long.
#[test]
fn a_parse_takes_time_in_step_with_how_many_pieces_of_markup_there_are() {
    let shapes = [
        repeated("ifs before an open comment", IF_BEFORE_A_COMMENT),
        repeated("fors before an open comment", FOR_BEFORE_A_COMMENT),
        repeated("elses before an open comment", ELSE_BEFORE_A_COMMENT),
        repeated("elses before two slashes", ELSE_BEFORE_SLASHES),
        repeated("whole ifs with an else", WHOLE_IF),
    ];
    assert_linear("parsing markup 8 times over", &shapes, |text| {
        Entry::Content.parse(&test_file(), &text.repeat(LONGER));
    });
}

/// `piece` written [`REPEATS`] times, and its parse.
fn parsed(piece: &str) -> (String, Checked) {
    let input = piece.repeat(REPEATS);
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
fn many_ifs_each_before_an_open_comment_are_the_first_comments_error() {
    let (input, checked) = parsed(IF_BEFORE_A_COMMENT);
    let opener = at(&input, "/*", 0).start;
    assert_eq!(
        checked.diags,
        [comment_left_open(&input, opener..input.len())]
    );
    assert_one_construct_and_its_comment(&input, &checked, SyntaxKind::MARKUP_IF);
}

#[test]
fn many_fors_each_before_an_open_comment_are_the_first_comments_error() {
    let (input, checked) = parsed(FOR_BEFORE_A_COMMENT);
    let opener = at(&input, "/*", 0).start;
    assert_eq!(
        checked.diags,
        [comment_left_open(&input, opener..input.len())]
    );
    assert_one_construct_and_its_comment(&input, &checked, SyntaxKind::MARKUP_FOR);
}

#[test]
fn many_elses_each_before_an_open_comment_are_the_first_elses_errors() {
    let (input, checked) = parsed(ELSE_BEFORE_A_COMMENT);
    let opener = at(&input, "/*", 0).start;
    let errors = [
        else_with_no_braces(&input),
        comment_left_open(&input, opener..input.len()),
    ];
    assert_eq!(mistakes(&checked), errors);
    assert_eq!(checked.diags, errors[..1]);
    assert_one_construct_and_its_comment(&input, &checked, SyntaxKind::MARKUP_IF);
}

/// A `//` runs to its line's end, and all of these stand on one line.
#[test]
fn many_elses_each_before_two_slashes_are_the_first_elses_error() {
    let (input, checked) = parsed(ELSE_BEFORE_SLASHES);
    assert_eq!(checked.diags, [else_with_no_braces(&input)]);
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 1);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 1);
    assert_eq!(checked.count(SyntaxKind::ERROR), 0);
}

/// The same pieces well written, each a construct of its own with no error.
#[test]
fn many_whole_ifs_with_an_else_are_clean() {
    let (_, checked) = parsed(WHOLE_IF);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), REPEATS);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), REPEATS);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2 * REPEATS);
}
