//! Items of brackets on lines of their own with no comma between them. "Inside `( )`, `[ ]` and the
//! braces of a map literal, a line break never ends a statement. The items are separated by commas"
//! (Language specification → Lexical structure → Statements and line breaks, rule 3). So an item
//! that could go on from the one above does, and any other is an error where the comma goes.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S021},
};
use laros_syntax::SyntaxKind;

use crate::reads_as::{assert_goes_on, without_trivia};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error for a `,` that's missing before the `[` at its `nth` place in `input`, in brackets
/// that `close` closes.
fn no_comma(input: &str, close: char, nth: usize) -> Diag {
    diag(
        S020 {
            expected: NoteId::EitherQuoted.with([Arg::from(","), Arg::from(close.to_string())]),
            found: NoteId::Quoted.with(["["]),
            fix: NoteId::AddHere
                .with([NoteId::EitherQuoted.with([Arg::from(","), Arg::from(close.to_string())])]),
        },
        at(input, "[", nth),
        "[",
    )
}

/// A row of two is no index. "So a run of broken text is one error, never one per token" (Compiler →
/// 10. The front end → The parser → Recovery, item 1), so the rows up to the next comma are one,
/// and what stands below the list is whole.
#[test]
fn rows_of_a_list_with_no_comma_between_them_are_one_error() {
    let input = concat!(
        "x = [\n  [1, 2]\n  [3, 4]\n  [5, 6]\n]\n",
        "y = [\n  [1, 2]\n  [3, 4],\n  [5, 6]\n  [7, 8]\n]\n",
    );
    let checked = assert_parse(
        "rows_of_a_list_with_no_commas",
        Entry::Body,
        input,
        &[
            no_comma(input, ']', 2),
            no_comma(input, ']', 6),
            no_comma(input, ']', 8),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}

#[test]
fn a_row_with_no_comma_before_it_in_a_call_or_a_map_is_one_error() {
    let input = "x = f(\n  [1, 2]\n  [3, 4]\n)\ny = 1\n";
    let name = "rows_of_a_call_with_no_comma";
    assert_parse(name, Entry::Body, input, &[no_comma(input, ')', 1)]);

    let input = "x = { \"a\": [1, 2]\n  [3, 4] }\ny = 1\n";
    let name = "rows_of_a_map_with_no_comma";
    assert_parse(name, Entry::Body, input, &[no_comma(input, '}', 1)]);
}

/// `[1]` below `[1]` is its first item, and `(b, c)` below `a` its arguments.
#[test]
fn an_item_that_could_go_on_from_the_one_above_does() {
    for (first, second) in [
        ("x = [\n  [1]", "[2]\n]"),
        ("x = f(\n  a", "(b)\n)"),
        ("x = f(\n  a", "(b, c)\n)"),
        ("x = [l", "[0], c]"),
        ("x = [", "[1, 2],\n  [3, 4]\n]"),
        ("return (<p>a</p>", "(b))"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// In brackets a line break ends nothing, so `a` and the tag below it stand side by side, and a
/// second value there needs a `,` or the close behind the first.
#[test]
fn a_tag_below_a_value_in_brackets_is_one_error_behind_the_value() {
    for (name, input, expected, fix) in [
        (
            "a_tag_below_a_value_in_a_call",
            "f(a\n  <b>c</b>, 1)\ny = 1\n",
            NoteId::EitherQuoted.with([",", ")"]),
            NoteId::AddHere.with([NoteId::EitherQuoted.with([",", ")"])]),
        ),
        (
            "a_tag_below_a_value_in_parentheses",
            "x = (a\n  <b>c</b>)\ny = 1\n",
            NoteId::Quoted.with([")"]),
            NoteId::AddHere.with([NoteId::Quoted.with([")"])]),
        ),
    ] {
        let error = diag(
            S020 {
                expected,
                found: NoteId::ALineBreak,
                fix,
            },
            at(input, "\n", 0).start..at(input, "\n", 0).start,
            "",
        );
        let checked = assert_parse(name, Entry::Body, input, &[error]);
        assert_eq!(checked.root().children().count(), 2);
    }
}

/// A call or a list that nothing closes ends at its line, though the one below could go on from it.
#[test]
fn a_bracket_left_open_above_a_line_in_brackets_is_one_error_and_the_line_stays() {
    for (opener, input) in [
        ("(", "x = f(a, b\n(c).d()\ny = 1\n"),
        ("[", "x = [a, b\n[c].d()\ny = 1\n"),
    ] {
        let checked = check(Entry::Body, input);
        let error = diag(
            S021 {
                open: opener,
                close: NoteId::Quoted.with([if opener == "(" { ")" } else { "]" }]),
            },
            at(input, opener, 0),
            opener,
        );
        assert_eq!(checked.diags, [error], "{input:?}");
        let below = input.split_once('\n').expect("two lines").1;
        let lines = without_trivia(&check(Entry::Body, below).root());
        assert!(
            without_trivia(&checked.root()).ends_with(&lines[1..]),
            "{input:?}"
        );
    }
}

/// An index holds one value.
#[test]
fn a_second_value_in_an_index_is_one_error_behind_the_first() {
    let input = "x = l[0, 1]\ny = 1\n";
    let expected = diag(
        S020 {
            expected: NoteId::Quoted.with(["]"]),
            found: NoteId::Quoted.with([","]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with(["]"])]),
        },
        at(input, ",", 0).start..at(input, ",", 0).start,
        "",
    );
    let checked = assert_parse("two_values_in_an_index", Entry::Body, input, &[expected]);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}

/// "The innermost brackets decide: a block inside parentheses … ends its statements at line breaks
/// as usual."
#[test]
fn a_block_in_brackets_ends_its_own_lines() {
    let input = "x = [() => { f()\n(b).c() }]\ny = f(match (a) { 1 => b\n2 => d })\n";
    let checked = assert_parse("blocks_in_brackets_over_lines", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
}
