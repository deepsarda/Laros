//! The characters outside a string and a comment that nobody can see, or that look like a space
//! (Language specification → Lexical structure → Source text: "An invisible one is named by its code
//! point"). There are three kinds, and `laros fix` does something else for each: one that shows
//! nothing goes, a space that isn't an ordinary one becomes one, and so does a line break.
//!
//! An error is written here by the name of its message, with the words that fill it in.

use laros_syntax::{Mode, SyntaxKind};

use crate::{lex_all_in_mode, lex_diags, test_file, tok, triv};

/// What an error says, by name, where it stands, and the safe replacement that it has.
type Named = (String, std::ops::Range<usize>, Option<String>);

fn named(input: &str, mode: Mode) -> Vec<Named> {
    let (_, errors) = lex_all_in_mode(mode, input);
    let file = test_file();
    let source = laros_syntax::TextSource::new(&file, input);
    let shown = lex_diags(input, &errors);
    let said = errors.iter().map(|error| {
        let words = error.message.words(&source);
        let words = words.map(|(hole, word)| format!(" {hole}: {word}"));
        error.message.name() + &words.collect::<String>()
    });
    let named = said.zip(shown);
    named
        .map(|(said, shown)| {
            assert_eq!(shown.not_safe, None, "{input:?}");
            (said, shown.at, shown.safe)
        })
        .collect()
}

/// Asserts that each of `chars` between two names is one error that says `message`, and that `written`
/// takes its place. In a tag it's the same as in code.
#[track_caller]
fn assert_each(chars: &[char], message: &str, written: &str) {
    for &ch in chars {
        let input = format!("a{ch}b");
        let text = ch.to_string();
        let said = message.replace('§', &format!("U+{:04X}", u32::from(ch)));
        for (mode, name) in [
            (Mode::Code, SyntaxKind::NAME),
            (Mode::Tag, SyntaxKind::ATTR_NAME),
        ] {
            let (items, _) = lex_all_in_mode(mode, &input);
            let expected = [
                tok(name, "a", false),
                triv(SyntaxKind::ERROR_CHAR, &text),
                tok(name, "b", false),
            ];
            assert_eq!(items, expected, "{ch:?} in {mode:?}");
            let at = 1..1 + ch.len_utf8();
            let expected = [(said.clone(), at, Some(written.to_owned()))];
            assert_eq!(named(&input, mode), expected, "{ch:?} in {mode:?}");
        }
    }
}

#[test]
fn a_character_that_shows_nothing_is_taken_out() {
    let shows_nothing = [
        '\0',        // a NUL
        '\u{7}',     // a bell
        '\u{B}',     // a vertical tab
        '\u{C}',     // a page break
        '\u{1B}',    // an escape
        '\u{7F}',    // a delete
        '\u{AD}',    // a hyphen that shows only at a line's end
        '\u{61C}',   // a mark for text that runs from right to left
        '\u{200B}',  // a space with no width
        '\u{200C}',  // keeps two letters apart
        '\u{200D}',  // joins two
        '\u{200E}',  // another mark for the direction of text
        '\u{202E}',  // turns the text behind it around
        '\u{2060}',  // keeps two words together
        '\u{FEFF}',  // a byte-order mark that isn't a file's first character
        '\u{FFF9}',  // starts a note between two lines
        '\u{E0041}', // a letter of a language's tag
    ];
    assert_each(&shows_nothing, "S038.invisible code: §", "");
}

#[test]
fn a_space_that_is_not_an_ordinary_one_becomes_one() {
    let spaces = [
        '\u{A0}',   // keeps two words together
        '\u{1680}', // of the Ogham script
        '\u{2002}', // half as wide as the letters are high
        '\u{2003}', // as wide
        '\u{2009}', // a thin one
        '\u{200A}', // the thinnest
        '\u{202F}', // a thin one that keeps two words together
        '\u{205F}', // of formulas
        '\u{3000}', // of Chinese and Japanese
    ];
    assert_each(&spaces, "S038.space code: §", " ");
}

#[test]
fn a_line_break_that_is_not_an_ordinary_one_becomes_one() {
    let line_breaks = [
        '\r',       // a carriage return alone
        '\u{2028}', // of Unicode, at a line's end
        '\u{2029}', // and at a paragraph's end
    ];
    assert_each(&line_breaks, "S038.line-break code: §", "\n");
}

/// "A run of the same character is one token" (Compiler → The front end → Errors the lexer finds). The
/// quick fix keeps how far the code is moved in, and the empty lines.
#[test]
fn a_run_of_the_same_character_is_one_error_and_each_of_them_is_replaced() {
    for (run, message, written) in [
        (
            "\u{A0}\u{A0}\u{A0}\u{A0}",
            "S038.space code: U+00A0",
            "    ",
        ),
        ("\u{200B}\u{200B}", "S038.invisible code: U+200B", ""),
        ("\r\r", "S038.line-break code: U+000D", "\n\n"),
    ] {
        let input = format!("a{run}b");
        let at = 1..1 + run.len();
        let expected = [(message.to_owned(), at, Some(written.to_owned()))];
        assert_eq!(named(&input, Mode::Code), expected, "{run:?}");
    }
}

#[test]
fn two_different_ones_side_by_side_are_two_errors() {
    let expected = [
        (
            String::from("S038.space code: U+00A0"),
            1..3,
            Some(String::from(" ")),
        ),
        (
            String::from("S038.invisible code: U+200B"),
            3..6,
            Some(String::new()),
        ),
    ];
    assert_eq!(named("a\u{A0}\u{200B}b", Mode::Code), expected);
}

/// "Strings, comments and the text of markup may hold any Unicode character", and an ordinary line's end
/// may have a carriage return in front.
#[test]
fn where_text_stands_and_at_an_ordinary_lines_end_none_is_an_error() {
    let text = "\u{A0}\u{200B}\u{3000}\u{2060}\u{FEFF}";
    for (mode, input) in [
        (Mode::Code, format!("a <!-- {text} --> b")),
        (Mode::Code, String::from("a\r\nb\r\n")),
        (Mode::Tag, String::from("a\r\nb\r\n")),
        (Mode::StringSingle, String::from(text)),
        (Mode::StringMulti, String::from(text)),
        (Mode::AttrText, String::from(text)),
        (Mode::Content, String::from(text)),
        (Mode::Code, String::from("\u{FEFF}a")),
    ] {
        assert_eq!(named(&input, mode), [], "{input:?} in {mode:?}");
    }
}
