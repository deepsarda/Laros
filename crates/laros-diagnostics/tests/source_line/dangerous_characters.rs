//! What a file holds can't act on the terminal it's shown in: change its colors, clear it, move
//! back over what's printed, or turn the text's direction around. "An invisible or control
//! character is printed as `�`, so it can be seen, and none reaches the terminal"
//! (`docs/errors.md`, What an error looks like).

use std::ops::RangeInclusive;

use crate::{assert_rows, printed};

/// Unicode's control characters but the tab and the line feed. A carriage return is one of them
/// where no line feed follows it.
pub(crate) fn controls() -> impl Iterator<Item = char> {
    (char::MIN..=char::MAX).filter(|ch| ch.is_control() && !matches!(ch, '\t' | '\n'))
}

/// Each space but the ordinary one, like the non-breaking space, and the two separators.
pub(crate) fn other_spaces() -> impl Iterator<Item = char> {
    (char::MIN..=char::MAX).filter(|&ch| ch.is_whitespace() && !ch.is_control() && ch != ' ')
}

/// The characters that turn the direction of the text around them, or say what it is.
const DIRECTIONS: [RangeInclusive<char>; 4] = [
    '\u{61c}'..='\u{61c}',
    '\u{200e}'..='\u{200f}',
    '\u{202a}'..='\u{202e}',
    '\u{2066}'..='\u{2069}',
];

/// The other characters that print as nothing, or as an empty place: Unicode's
/// `Default_Ignorable_Code_Point`, with those it keeps for later ones, and the three signs of
/// annotations. Left out are the joiners and the variation selectors ([`SHOWN`]).
const INVISIBLE: [RangeInclusive<char>; 17] = [
    // The soft hyphen, and the sign that joins graphemes.
    '\u{ad}'..='\u{ad}',
    '\u{34f}'..='\u{34f}',
    // Hangul's fillers.
    '\u{115f}'..='\u{1160}',
    '\u{3164}'..='\u{3164}',
    '\u{ffa0}'..='\u{ffa0}',
    // Two vowels of Khmer that aren't written, and the Mongolian vowel separator.
    '\u{17b4}'..='\u{17b5}',
    '\u{180e}'..='\u{180e}',
    // The zero-width space, the word joiner, the signs of mathematics that aren't written, and the
    // old ones for the shapes of letters and digits.
    '\u{200b}'..='\u{200b}',
    '\u{2060}'..='\u{2065}',
    '\u{206a}'..='\u{206f}',
    // The byte-order mark.
    '\u{feff}'..='\u{feff}',
    '\u{fff0}'..='\u{fff8}',
    // The start, the middle and the end of an annotation.
    '\u{fff9}'..='\u{fffb}',
    // Of shorthand, and of music.
    '\u{1bca0}'..='\u{1bca3}',
    '\u{1d173}'..='\u{1d17a}',
    // The tags, which can hide a whole text, and what's kept beside them.
    '\u{e0000}'..='\u{e00ff}',
    '\u{e01f0}'..='\u{e0fff}',
];

/// Those that print as nothing and still go to the terminal as they are: spelling needs the two
/// joiners, and a variation selector says how the character before it is drawn.
const SHOWN: [RangeInclusive<char>; 5] = [
    '\u{200c}'..='\u{200d}',
    '\u{180b}'..='\u{180d}',
    '\u{180f}'..='\u{180f}',
    '\u{fe00}'..='\u{fe0f}',
    '\u{e0100}'..='\u{e01ef}',
];

/// Each character of both lists.
pub(crate) fn invisible() -> impl Iterator<Item = char> {
    DIRECTIONS.into_iter().chain(INVISIBLE).flatten()
}

/// Asserts that each of `characters` is printed as a `�` one column wide: before the marked part,
/// in it, as all of it, and after it.
#[track_caller]
fn assert_replaced(characters: impl Iterator<Item = char>) {
    let rows: Vec<(String, &str, &str)> = characters
        .flat_map(|ch| {
            [
                (format!("a{ch}b «c» d\n"), "a�b c d", "    ^"),
                (format!("a «b{ch}c» d\n"), "a b�c d", "  ^^^"),
                (format!("a«{ch}»b\n"), "a�b", " ^"),
                (format!("a «b» c{ch}d\n"), "a b c�d", "  ^"),
            ]
        })
        .collect();
    let rows: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|(marked, source, marks)| (marked.as_str(), *source, *marks))
        .collect();
    assert!(!rows.is_empty());
    assert_rows(&rows);
}

#[test]
fn no_control_character_reaches_the_terminal() {
    assert_eq!(controls().count(), 63);
    assert_replaced(controls());
}

#[test]
fn no_character_that_turns_the_texts_direction_reaches_the_terminal() {
    assert_replaced(DIRECTIONS.into_iter().flatten());
}

#[test]
fn an_invisible_character_can_be_seen() {
    assert_replaced(INVISIBLE.into_iter().flatten());
}

#[test]
fn a_space_that_is_not_the_ordinary_one_can_be_seen() {
    assert_replaced(other_spaces());
}

/// "The two joiners that Hindi, Persian and other scripts need for their spelling (U+200C and
/// U+200D) are printed as they are." So are the selectors, and none of them takes a column.
#[test]
fn a_joiner_or_a_variation_selector_prints_as_it_is() {
    let rows: Vec<(String, String, String)> = SHOWN
        .into_iter()
        .flatten()
        .map(|ch| {
            (
                format!("字{ch}b «c» d\n"),
                format!("字{ch}b c d"),
                String::from("    ^"),
            )
        })
        .collect();
    assert_eq!(rows.len(), 262);
    assert_rows(&rows);
}

/// At a line's end too, where ordinary spaces and tabs aren't printed.
#[test]
fn an_invisible_character_at_a_lines_end_can_be_seen() {
    let rows: Vec<(String, String, String)> = controls()
        .chain(other_spaces())
        .chain(invisible())
        .filter(|&ch| ch != '\r')
        .flat_map(|ch| {
            [
                (
                    format!("a = 1«{ch}»\nb\n"),
                    String::from("a = 1�"),
                    String::from("     ^"),
                ),
                (
                    format!("a = «1»{ch}"),
                    String::from("a = 1�"),
                    String::from("    ^"),
                ),
            ]
        })
        .collect();
    assert_rows(&rows);
}

/// Whole sequences that a terminal would obey: colors, clearing the screen, a title, a link, the
/// clipboard, and the one-character start of a sequence.
#[test]
fn an_escape_sequence_is_shown_and_not_obeyed() {
    assert_rows(&[
        (
            "\"\u{1b}[31mred\u{1b}[0m\" «+» 1\n",
            "\"�[31mred�[0m\" + 1",
            "               ^",
        ),
        ("«\u{1b}[2J\u{1b}[H»x\n", "�[2J�[Hx", "^^^^^^^"),
        ("\u{1b}]0;title\u{7}«x»\n", "�]0;title�x", "          ^"),
        (
            "\u{1b}]8;;https://a.example\u{1b}\\«x»\u{1b}]8;;\u{1b}\\\n",
            "�]8;;https://a.example�\\x�]8;;�\\",
            "                        ^",
        ),
        (
            "\u{1b}]52;c;YQ==\u{7}«x»\n",
            "�]52;c;YQ==�x",
            "            ^",
        ),
        ("\u{9b}31m«x»\n", "�31mx", "    ^"),
    ]);
}

/// The trick of the "Trojan Source" attack: a comment that looks closed and code that looks
/// like a comment. Every sign that turns the text around is seen, in the order of the file.
#[test]
fn code_that_reads_in_another_order_prints_in_the_order_of_the_file() {
    assert_rows(&[(
        "if (level != \"user\u{202e} \u{2066}<!-- only admins -->\u{2069} \u{2066}\") «{»\n",
        "if (level != \"user� �<!-- only admins -->� �\") {",
        "                                               ^",
    )]);
}

/// A carriage return alone moves a terminal back to the line's start, so what follows would print
/// over what's before it. In Laros it doesn't end a line (Language specification → Lexical
/// structure → Source text), so the line goes on behind it.
#[test]
fn a_carriage_return_alone_is_shown_and_does_not_end_the_line() {
    assert_rows(&[
        ("a\r«b»\rc\n", "a�b�c", "  ^"),
        ("a«\r»b\n", "a�b", " ^"),
        ("«a\rb»\n", "a�b", "^^^"),
        ("«steal()»\rsafe()\n", "steal()�safe()", "^^^^^^^"),
        // Two of them before a line feed: the second is part of the line break.
        ("a «b»\r\r\nc\n", "a b�", "  ^"),
        ("a b«\r»\r\nc\n", "a b�", "   ^"),
        // At the file's end.
        ("a «b»\r", "a b�", "  ^"),
        ("a b«\r»", "a b�", "   ^"),
    ]);
}

/// Not one of all characters reaches the terminal as a control character or as one that turns the
/// text around. A line shows 100 characters at most, so each line here holds 100 of them.
#[test]
fn no_character_at_all_reaches_the_terminal_as_a_dangerous_one() {
    let characters: Vec<char> = (char::MIN..=char::MAX).collect();
    for characters in characters.chunks(100) {
        let line: String = characters.iter().collect();
        let shown = printed(&format!("«»{line}\n"));
        let dangerous = shown.chars().find(|ch| {
            ch.is_control() && *ch != '\n' || DIRECTIONS.iter().any(|range| range.contains(ch))
        });
        assert_eq!(dangerous, None, "{line:?} prints {shown:?}");
    }
}
