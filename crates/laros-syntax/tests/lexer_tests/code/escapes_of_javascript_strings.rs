//! "Single quotes and backticks are compile errors, and `laros fix` converts them" (Language
//! specification → Lexical structure → Literals → Strings, rule 1). What it writes has the same text:
//! JavaScript's escapes are read by JavaScript's rules, and written with the ones that Laros has. An
//! escape with no one meaning is left to the writer. The edit is safe, so nobody looks at it: a wrong
//! one would change the text of a program silently.

use laros_diagnostics::{Change, Code};
use laros_syntax::ast::{AstNode, StringExpr};
use laros_syntax::{Mode, SyntaxKind, parse_body_snippet};

use super::refused::converted;
use crate::{ldiag, lex_all_in_mode, lex_diags, test_file, tok};

/// The two quotes that a string of JavaScript may have, and how a message calls each.
const QUOTES: [(char, &str); 2] = [('\'', "single ones"), ('`', "backticks")];

/// The text of `laros`, a string of Laros, which has no error.
#[track_caller]
fn text_of(laros: &str) -> String {
    let parse = parse_body_snippet(&test_file(), &format!("x = {laros}\n"));
    assert_eq!(parse.errors(), [], "{laros}");
    let mut strings = parse.syntax().descendants().filter_map(StringExpr::cast);
    let value = strings.next().expect("a string").value();
    assert!(strings.next().is_none(), "two strings in {laros}");
    assert!(!value.has_holes(), "a hole in {laros}");
    value.plain_text()
}

/// Asserts, in both quotes, that the string with `inner` between them is one token and one error,
/// whose edit writes `laros`, and that `laros` is the text `value`.
#[track_caller]
fn assert_converted(inner: &str, laros: &str, value: &str) {
    for (quote, called) in QUOTES {
        let input = format!("{quote}{inner}{quote}");
        let (items, errors) = lex_all_in_mode(Mode::Code, &input);
        assert_eq!(items, [tok(SyntaxKind::BAD_STRING, &input, false)]);
        assert_eq!(
            lex_diags(&input, &errors),
            [converted(&input, called, laros)]
        );
    }
    assert_eq!(text_of(laros), value, "{laros}");
}

#[test]
fn each_escape_of_javascript_is_written_as_the_same_character() {
    for (inner, laros, value) in [
        (r"a\nb", r#""a\nb""#, "a\nb"),
        (r"a\rb", r#""a\rb""#, "a\rb"),
        (r"a\tb", r#""a\tb""#, "a\tb"),
        (r"a\0b", r#""a\0b""#, "a\0b"),
        // Laros has no letter for these.
        (r"a\bb", r#""a\u{8}b""#, "a\u{8}b"),
        (r"a\fb", r#""a\u{C}b""#, "a\u{c}b"),
        (r"a\vb", r#""a\u{B}b""#, "a\u{b}b"),
        (r"\x41", r#""\u{41}""#, "A"),
        (r"\xe9\xFf", r#""\u{E9}\u{FF}""#, "\u{e9}\u{ff}"),
        // The third digit is text.
        (r"\x414", r#""\u{41}4""#, "A4"),
        (r"\u0041", r#""\u{41}""#, "A"),
        (r"\u20ac5", r#""\u{20AC}5""#, "\u{20ac}5"),
        (r"\u{41}", r#""\u{41}""#, "A"),
        (r"\u{1F600}", r#""\u{1F600}""#, "\u{1f600}"),
        (r"\u{10FFFF}", r#""\u{10FFFF}""#, "\u{10ffff}"),
        // JavaScript takes any number of zeros, and Laros "1 to 6 hex digits" (rule 4).
        (r"\u{0000000041}", r#""\u{41}""#, "A"),
        // The characters that have an escape of their own, by their numbers.
        (r"\x0a\u000D\u{9}\x00", r#""\n\r\t\0""#, "\n\r\t\0"),
        (r"\x22\x5c", r#""\"\\""#, "\"\\"),
        (r"\n\n", r#""\n\n""#, "\n\n"),
    ] {
        assert_converted(inner, laros, value);
    }
}

/// JavaScript's text is UTF-16, so one character may be two of its escapes, whose halves mean nothing
/// alone.
#[test]
fn two_halves_of_a_surrogate_pair_are_written_as_their_one_character() {
    for (inner, laros, value) in [
        (r"\uD83D\uDE00", r#""\u{1F600}""#, "\u{1f600}"),
        (r"\ud83d\ude00", r#""\u{1F600}""#, "\u{1f600}"),
        (
            r"a\uD83D\uDE00\uD83D\uDE01b",
            r#""a\u{1F600}\u{1F601}b""#,
            "a\u{1f600}\u{1f601}b",
        ),
        // The first and the last of them.
        (r"\uD800\uDC00", r#""\u{10000}""#, "\u{10000}"),
        (r"\uD800\uDFFF", r#""\u{103FF}""#, "\u{103ff}"),
        (r"\uDBFF\uDC00", r#""\u{10FC00}""#, "\u{10fc00}"),
        (r"\uDBFF\uDFFF", r#""\u{10FFFF}""#, "\u{10ffff}"),
    ] {
        assert_converted(inner, laros, value);
    }
}

/// In JavaScript, a `\` before any other character is that character. Laros has an escape for a few
/// of them, and an error for the others, so there they stand alone.
#[test]
fn a_backslash_before_any_other_character_goes_and_the_character_stays() {
    for (inner, laros, value) in [
        (r"\\", r#""\\""#, "\\"),
        (r"\\n", r#""\\n""#, "\\n"),
        (r"\\\n", r#""\\\n""#, "\\\n"),
        (r"C:\\dir\\", r#""C:\\dir\\""#, "C:\\dir\\"),
        (r"it\'s", r#""it's""#, "it's"),
        (r"a\`b", r#""a`b""#, "a`b"),
        (r#"say \"hi\""#, r#""say \"hi\"""#, "say \"hi\""),
        (r"\a\d\q\s\w\A\N\U\X", r#""adqswANUX""#, "adqswANUX"),
        (r"\/\-\ \.\(\)", r#""/- .()""#, "/- .()"),
        (
            "\\\u{e9}\\\u{1f600}",
            "\"\u{e9}\u{1f600}\"",
            "\u{e9}\u{1f600}",
        ),
    ] {
        assert_converted(inner, laros, value);
    }
    // A tab of its own is text too, though a message shows it as `U+0009`.
    assert_eq!(text_of_the_edit("a\\\tb"), "a\tb");
}

/// A `${` that JavaScript has as text is one in Laros with a `\` in front of its braces.
#[test]
fn a_dollar_and_a_brace_that_are_text_stay_text() {
    for (inner, laros, value) in [
        (r"$5 a$b $", r#""$5 a$b $""#, "$5 a$b $"),
        (r"\$5", r#""$5""#, "$5"),
        (r"\${x}", r#""$\{x\}""#, "${x}"),
        (r"$\{x}", r#""$\{x\}""#, "${x}"),
        (r"\$\{x}", r#""$\{x\}""#, "${x}"),
        (r"\x24{x}", r#""\u{24}{x}""#, "${x}"),
        (r"\x24\x7Bx}", r#""\u{24}\u{7B}x}""#, "${x}"),
        (r"$\x7bx}", r#""$\{x\}""#, "${x}"),
        (r"$\${x}", r#""$$\{x\}""#, "$${x}"),
        (r"\\\${x}", r#""\\$\{x\}""#, "\\${x}"),
    ] {
        assert_converted(inner, laros, value);
    }
}

/// The text of the string of JavaScript with `inner` between single quotes, as its edit writes it.
#[track_caller]
fn text_of_the_edit(inner: &str) -> String {
    let input = format!("'{inner}'");
    let (_, errors) = lex_all_in_mode(Mode::Code, &input);
    let [error] = &errors[..] else {
        panic!("not one error for {input}: {errors:?}")
    };
    let edit = error.edit.as_ref().expect("an edit");
    let [Change::Text { at, text, .. }] = &edit.changes[..] else {
        panic!("not one change for {input}: {edit:?}")
    };
    assert_eq!(
        (error.code, edit.safe, at),
        (Code::S006, true, &error.anchor)
    );
    text_of(text)
}

/// Asserts that each character from `first` to `last` stays itself where `escape` writes its number,
/// and gives how many there are.
fn assert_named(first: u32, last: u32, escape: fn(u32) -> String) -> usize {
    let characters: Vec<char> = (first..=last).filter_map(char::from_u32).collect();
    for part in characters.chunks(256) {
        let inner: String = part.iter().map(|&c| escape(u32::from(c))).collect();
        assert_eq!(text_of_the_edit(&inner), part.iter().collect::<String>());
    }
    characters.len()
}

#[test]
fn every_character_that_two_or_four_digits_name_stays_itself() {
    let two = assert_named(0, 0xff, |number| format!("\\x{number:02x}"));
    let four = assert_named(0, 0xffff, |number| format!("\\u{number:04X}"));
    // All but the 2,048 halves of a pair.
    assert_eq!((two, four), (0x100, 0x1_0000 - 0x800));
}

#[test]
fn every_first_half_and_every_second_half_of_a_pair_counts() {
    let halves: Vec<u32> = (0..0x400).collect();
    for part in halves.chunks(256) {
        let inner: String = part
            .iter()
            .map(|half| {
                let (first, second) = (0xd800 + half, 0xdc00 + half);
                format!("\\u{first:04X}\\uDC01\\uD801\\u{second:04X}")
            })
            .collect();
        let meant: String = part
            .iter()
            .flat_map(|half| [0x1_0001 + half * 0x400, 0x1_0400 + half])
            .filter_map(char::from_u32)
            .collect();
        assert_eq!(text_of_the_edit(&inner), meant);
    }
}

/// An octal escape, which JavaScript itself refuses in a module, and an escape that breaks off: what
/// it stands for is the writer's to say.
#[test]
fn an_escape_with_no_one_meaning_gets_no_edit() {
    let octal = [
        r"\1", r"\7", r"\8", r"\9", r"\00", r"\01", r"\08", r"\101", r"\377", r"a\0b\02",
    ];
    let broken_off = [
        r"\x",
        r"\x4",
        r"\x4g",
        r"\xg4",
        r"\x{41}",
        r"\u",
        r"\u004",
        r"\u004g",
        r"\u 0041",
        r"\u{}",
        r"\u{41",
        r"\u{4g}",
        r"\u{ 41 }",
    ];
    let no_character = [r"\u{110000}", r"\u{FFFFFFFFFFFFFFFFFFFF}"];
    let half_a_pair = [
        r"\uD83D",
        r"\uDE00",
        r"\uD83Dx",
        r"\uD83D\n",
        r"\uD83D\\uDE00",
        r"\uD83D\u0041",
        r"\uD83D\uD83D",
        r"\uD83D\uE000",
        r"\uDE00\uD83D",
        r"\uD83D \uDE00",
        r"\uD83D\uDE0",
        r"\u{D83D}",
        r"\u{D83D}\u{DE00}",
        r"\uD83D\u{DE00}",
    ];
    // JavaScript joins the lines around the first two, which a message shows by their code points. In
    // the last, one of two has a meaning.
    let others = ["a\\\u{2028}b", "a\\\u{2029}b", r"\n\1"];
    for inner in [
        &octal[..],
        &broken_off,
        &no_character,
        &half_a_pair,
        &others,
    ]
    .concat()
    {
        for (quote, called) in QUOTES {
            let input = format!("{quote}{inner}{quote}");
            let (items, errors) = lex_all_in_mode(Mode::Code, &input);
            assert_eq!(items, [tok(SyntaxKind::BAD_STRING, &input, false)]);
            let shown = input
                .replace('\u{2028}', "U+2028")
                .replace('\u{2029}', "U+2029");
            assert_eq!(
                lex_diags(&input, &errors),
                [ldiag(
                    Code::S044,
                    0..input.len(),
                    &input,
                    &format!("strings use double quotes, and {shown} uses {called}"),
                    "Write it between double quotes, and check its escapes: there, only \\\\, \\\", \\@, \\{, \\}, \\n, \\r, \\t, \\0 and \\u{…} are escapes.",
                )]
            );
        }
    }
}
