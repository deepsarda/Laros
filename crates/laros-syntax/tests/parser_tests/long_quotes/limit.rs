//! Where a quote stops: after 100 characters of the code as it's printed, wherever that falls,
//! with a `…` only when something is left out. The error's place and its edit hold all the code.
//!
//! The quote is printed by itself here, from the parse, so that no message has to have one.

use std::ops::Range;

use laros_base::TextRange;
use laros_diagnostics::{Anchor, Arg, MessageLine, messages::S154};

use super::super::{Diag, Entry, at, check, diag};

fn a(count: usize) -> String {
    "a".repeat(count)
}

/// Asserts that `input` has the one error `expected`, and that a message's first line quotes the code at
/// its place as `quote`.
#[track_caller]
fn assert_quoted(entry: Entry, input: &str, expected: Diag, quote: &str) {
    let Range { start, end } = expected.at;
    let checked = check(entry, input);
    assert_eq!(checked.diags, [expected]);
    let place = |byte| u32::try_from(byte).expect("a short text").into();
    let code = Arg::Quote(Anchor::Syntax {
        file: checked.parse.file().clone(),
        range: TextRange::new(place(start), place(end)),
    });
    assert_eq!(code.print(&checked.parse, MessageLine::First), quote);
}

/// The one error of a statement that assigns to `target`, which can't be assigned to: its place is all of
/// `target`.
fn not_assignable(input: &str, target: &str) -> Diag {
    diag(S154 { found: target }, at(input, target, 0), target)
}

#[track_caller]
fn assert_target(target: &str, quote: &str) {
    let input = format!("{target} = 1\n");
    assert_quoted(Entry::Body, &input, not_assignable(&input, target), quote);
}

#[test]
fn code_of_99_or_100_characters_is_whole_and_one_of_101_is_cut() {
    let list = |count| format!("[{}]", a(count));
    assert_target(&list(97), &list(97));
    assert_target(&list(98), &list(98));
    assert_target(&list(99), &format!("[{}…", a(99)));
}

/// "A string's characters are Unicode code points" (Language specification → Lexical structure →
/// Literals → Strings), so one of two, three or four bytes counts once, and is never cut in two.
#[test]
fn a_character_of_several_bytes_counts_once() {
    for wide in ["é", "日", "😀"] {
        let whole = format!("[\"{}\"]", wide.repeat(96));
        assert_target(&whole, &whole);
        let longer = format!("[\"{}\"]", wide.repeat(150));
        assert_target(&longer, &format!("[\"{}…", wide.repeat(98)));
    }
}

/// An emoji with a skin tone, a letter with an accent of its own and a flag are two code points
/// each, so the cut may fall between them.
#[test]
fn the_cut_may_fall_between_the_code_points_of_one_emoji() {
    for (joined, first) in [
        ("\u{1F44D}\u{1F3FD}", "\u{1F44D}"),
        ("e\u{301}", "e"),
        ("\u{1F1EE}\u{1F1F3}", "\u{1F1EE}"),
    ] {
        let target = format!("[\"{}{joined}\"]", a(97));
        assert_target(&target, &format!("[\"{}{first}…", a(97)));
        // With one character less before it, both fit.
        let target = format!("[\"{}{joined}\"]", a(96));
        assert_target(&target, &format!("[\"{}{joined}…", a(96)));
    }
}

/// "An invisible one is named by its code point" (Lexical structure → Source text). It counts as
/// the one character it is, and its name is never cut.
#[test]
fn an_invisible_character_at_the_cut_is_named_whole() {
    let family = "\u{1F469}\u{200D}\u{1F467}";
    let target = format!("[\"{}{family}\"]", a(96));
    assert_target(&target, &format!("[\"{}\u{1F469}U+200D…", a(96)));
    let target = format!("[\"{}{family}\"]", a(97));
    assert_target(&target, &format!("[\"{}\u{1F469}…", a(97)));
}

/// A quote shows the code as it's written, so each character of an escape counts.
#[test]
fn the_cut_may_fall_inside_an_escape() {
    assert_target(
        &format!("[\"{}\\u{{1F600}}\"]", a(93)),
        &format!("[\"{}\\u{{1F…", a(93)),
    );
}

/// "Quoted code is printed from the tree with its trivia left out, so a comment or a line break
/// inside the quoted code never reaches the message." A break between two tokens is one space,
/// and the limit is on what's printed.
#[test]
fn code_over_several_lines_is_cut_by_what_is_printed_of_it() {
    let comment = "words of a comment ".repeat(10);
    for line_end in ["\n", "\r\n"] {
        let lines = |first: usize, second: usize| {
            [
                String::from("["),
                format!("    {},   <!-- {comment}-->", a(first)),
                format!("        {}", "b".repeat(second)),
                String::from("]"),
            ]
            .join(line_end)
        };
        // `[ `, the first item, `, `, the second, ` ]`: 100 characters with 45 and 49 of the items.
        assert_target(
            &lines(45, 49),
            &format!("[ {}, {} ]", a(45), "b".repeat(49)),
        );
        assert_target(
            &lines(45, 50),
            &format!("[ {}, {} …", a(45), "b".repeat(50)),
        );
        assert_target(&lines(60, 60), &format!("[ {}, {}…", a(60), "b".repeat(36)));
        // The cut falls after the space printed for the line break, and before it.
        assert_target(&lines(96, 60), &format!("[ {}, …", a(96)));
        assert_target(&lines(97, 60), &format!("[ {},…", a(97)));
    }
}

/// Spaces in the code count, and stay before the `…`.
#[test]
fn a_quote_cut_after_spaces_keeps_them() {
    assert_target(&format!("{} + b", a(99)), &format!("{} …", a(99)));
}

/// Nothing is left out of a quote whose code ends at the 100th character, whatever stands after it.
#[test]
fn spaces_and_comments_after_100_characters_of_code_are_not_cut_code() {
    let list = format!("[{}]", a(98));
    let input = format!("{list}   <!-- {} --> = 1\n", a(200));
    assert_quoted(Entry::Body, &input, not_assignable(&input, &list), &list);
}
