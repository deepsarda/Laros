//! Where a quote stops: after 100 characters of the code as it's printed, wherever that falls,
//! with a `…` only when something is left out. The error's place and its edit hold all the code.

use laros_diagnostics::Code;

use super::super::{Diag, Entry, at, check};

use crate::diag_in_full;

fn a(count: usize) -> String {
    "a".repeat(count)
}

/// Asserts the one error of `'{inner}'`, whose message quotes it as `quote`: its place is the
/// whole string, and `laros fix` writes the whole text.
fn assert_string(inner: &str, quote: &str) {
    let string = format!("'{inner}'");
    let input = format!("x = {string}\n");
    let message = format!("strings use double quotes, and {quote} uses single ones");
    let fix = format!("Write \"{inner}\". laros fix writes it.");
    let expected = diag_in_full(Code::S006, at(&input, &string, 0), &string, &message, &fix)
        .safe(&format!("\"{inner}\""));
    assert_eq!(check(Entry::File, &input).diags, [expected]);
}

/// The one error of a statement that assigns to `target`, which can't be assigned to and which
/// the message quotes as `quote`: its place is all of `target`.
fn not_assignable(input: &str, target: &str, quote: &str) -> Diag {
    diag_in_full(
        Code::S154,
        at(input, target, 0),
        target,
        &format!("`{quote}` can't be assigned to"),
        "Assign to a variable, or to a field or an item of one, like `todos[0].done = true`.",
    )
}

fn assert_target(target: &str, quote: &str) {
    let input = format!("{target} = 1\n");
    let expected = not_assignable(&input, target, quote);
    assert_eq!(check(Entry::Body, &input).diags, [expected]);
}

#[test]
fn code_of_99_or_100_characters_is_whole_and_one_of_101_is_cut() {
    assert_string(&a(97), &format!("'{}'", a(97)));
    assert_string(&a(98), &format!("'{}'", a(98)));
    assert_string(&a(99), &format!("'{}…", a(99)));

    // The same with the last character in a token of its own.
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
        let whole = wide.repeat(98);
        assert_string(&whole, &format!("'{whole}'"));
        assert_string(&wide.repeat(150), &format!("'{}…", wide.repeat(99)));
        // One byte before them, and two, so that they start at every place in a group of four.
        assert_string(&format!("ab{whole}"), &format!("'ab{}…", wide.repeat(97)));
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
        let inner = format!("{}{joined}", a(98));
        assert_string(&inner, &format!("'{}{first}…", a(98)));
        // With one character less before it, both fit.
        let inner = format!("{}{joined}", a(97));
        assert_string(&inner, &format!("'{}{joined}…", a(97)));
    }
}

/// "An invisible one is named by its code point" (Lexical structure → Source text). It counts as
/// the one character it is, and its name is never cut.
#[test]
fn an_invisible_character_at_the_cut_is_named_whole() {
    let family = "\u{1F469}\u{200D}\u{1F467}";
    let inner = format!("{}{family}", a(97));
    assert_string(&inner, &format!("'{}\u{1F469}U+200D…", a(97)));
    let inner = format!("{}{family}", a(98));
    assert_string(&inner, &format!("'{}\u{1F469}…", a(98)));
}

/// A quote shows the code as it's written, so each character of an escape counts.
#[test]
fn the_cut_may_fall_inside_an_escape() {
    assert_string(&format!("{}\\nb", a(98)), &format!("'{}\\…", a(98)));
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
    let inner = format!("{}     b", a(96));
    assert_string(&inner, &format!("'{}   …", a(96)));
    assert_target(&format!("{} + b", a(99)), &format!("{} …", a(99)));
}

/// Nothing is left out of a quote whose code ends at the 100th character, whatever stands after it.
#[test]
fn spaces_and_comments_after_100_characters_of_code_are_not_cut_code() {
    let list = format!("[{}]", a(98));
    let input = format!("{list}   <!-- {} --> = 1\n", a(200));
    let expected = not_assignable(&input, &list, &list);
    assert_eq!(check(Entry::Body, &input).diags, [expected]);
}

/// "Code it tells you to write stands there whole, up to 300 characters, since people copy it;
/// longer code is cut there with `…`. An `Edit` is never cut" (step 4).
#[test]
fn a_fix_line_writes_300_characters_of_code_and_the_edit_all_of_it() {
    for (count, written) in [
        (297, format!("\"{}\"", a(297))),
        (298, format!("\"{}\"", a(298))),
        (299, format!("\"{}…", a(299))),
        (5_000, format!("\"{}…", a(299))),
    ] {
        let string = format!("'{}'", a(count));
        let input = format!("x = {string}\n");
        let message = format!(
            "strings use double quotes, and '{}… uses single ones",
            a(99)
        );
        let fix = format!("Write {written}. laros fix writes it.");
        let expected = diag_in_full(Code::S006, at(&input, &string, 0), &string, &message, &fix)
            .safe(&format!("\"{}\"", a(count)));
        assert_eq!(check(Entry::File, &input).diags, [expected], "{count}");
    }
}
