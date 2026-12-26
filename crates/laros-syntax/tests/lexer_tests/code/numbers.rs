//! Number literals: units, prefixes, signs, and every malformed number as one token with
//! one error (Language specification → Lexical structure → Literals → Numbers).

use laros_diagnostics::{
    Message, NoteId,
    messages::{S010, S012, S038, S048, S051},
};
use laros_syntax::{Mode, SyntaxKind};

use crate::{ldiag, lex_all_in_mode, lex_diags, tok, triv};

#[test]
fn numbers_and_unit_literals_of_every_kind() {
    let valid = "0 42 3.14 1_000 1.5e3ms 0xFF 0b1010 0o17 0B 512B 2kB 1MB 2GB 40pct 30s 5m 24h 7d";
    let (items, errors) = lex_all_in_mode(Mode::Code, valid);
    assert_eq!(errors, vec![]);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NUMBER, "0", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "42", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "3.14", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1_000", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "1.5e3ms", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0xFF", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0b1010", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0o17", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "0B", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "512B", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "2kB", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "1MB", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "2GB", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::PERCENT_LIT, "40pct", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "30s", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "5m", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "24h", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "7d", false),
        ]
    );
}

/// What the quick fix writes over the error's place, and whether it's safe.
#[derive(Clone, Copy)]
enum Fix {
    Safe(&'static str),
    NotSafe(&'static str),
    None,
}

/// Each number that's written wrong stays one `NUMBER` token, with one error over the part in `«»`.
#[test]
fn a_number_written_wrong_is_one_token_with_one_error() {
    use Fix::{NotSafe, Safe};
    let letters = |found, digits, rest| S010::Letters {
        found,
        digits,
        rest,
    };
    let zeros = |found, right| S051 { found, right };
    let other_case = |found, right| S048::LetterCase { found, right };
    let not_binary = |found| S010::OtherDigits {
        found,
        kind: NoteId::ABinaryNumber,
        digits: NoteId::BinaryDigits,
        example: "0b1010",
    };
    let not_hex = |found| S010::OtherDigits {
        found,
        kind: NoteId::AHexNumber,
        digits: NoteId::HexDigits,
        example: "0xFF",
    };
    let rows: [(&str, Message, Fix); 30] = [
        ("«3x»", letters("3x", "3", "x").into(), Fix::None),
        ("«1_x»", letters("1_x", "1", "_x").into(), Fix::None),
        ("«1e_»", letters("1e_", "1", "e_").into(), Fix::None),
        (
            "«5px»",
            S010::CssUnit {
                found: "5px",
                number: "5",
            }
            .into(),
            NotSafe("\"5px\""),
        ),
        (
            "«2em»",
            S010::CssUnit {
                found: "2em",
                number: "2",
            }
            .into(),
            NotSafe("\"2em\""),
        ),
        ("1_«_»000", S010::Underscore {}.into(), Safe("")),
        ("1«_»", S010::Underscore {}.into(), Safe("")),
        ("1«_».5", S010::Underscore {}.into(), Safe("")),
        ("1«_»e5", S010::Underscore {}.into(), Safe("")),
        ("1«_»ms", S010::Underscore {}.into(), Safe("")),
        ("0xA_«_»B", S010::Underscore {}.into(), Safe("")),
        ("0x«_»ff", S010::Underscore {}.into(), Safe("")),
        ("«0b12»", not_binary("0b12").into(), Fix::None),
        ("«0b1ms»", not_binary("0b1ms").into(), Fix::None),
        ("«0b_»", not_binary("0b_").into(), Fix::None),
        ("«0x1g»", not_hex("0x1g").into(), Fix::None),
        ("«0x»", not_hex("0x").into(), Fix::None),
        ("«0X»FF", S010::BigPrefix { right: "0x" }.into(), Safe("0x")),
        (
            "«.5»",
            S012::NoDigitInFront { found: ".5" }.into(),
            Safe("0.5"),
        ),
        (
            "«.5ms»",
            S012::NoDigitInFront { found: ".5ms" }.into(),
            Safe("0.5ms"),
        ),
        ("«5.»", S012::NoDigitAfter { digits: "5" }.into(), Safe("5")),
        ("5«min»", S048::Time { unit: "min" }.into(), Safe("m")),
        ("10«KB»", other_case("KB", "kB").into(), Safe("kB")),
        ("5«TB»", S048::Other { unit: "TB" }.into(), Fix::None),
        ("«007»", zeros("007", "7").into(), NotSafe("7")),
        ("«02134»", zeros("02134", "2134").into(), Fix::None),
        ("«00.5»", zeros("00.5", "0.5").into(), NotSafe("0.5")),
        ("«05e3»", zeros("05e3", "5e3").into(), NotSafe("5e3")),
        ("«007m»", zeros("007m", "7m").into(), NotSafe("7m")),
        ("«00»", zeros("00", "0").into(), NotSafe("0")),
    ];
    for (marked, message, fix) in rows {
        let start = marked.find('«').expect("a start");
        let end = marked.find('»').expect("an end") - '«'.len_utf8();
        let input = marked.replace(['«', '»'], "");
        let (items, errors) = lex_all_in_mode(Mode::Code, &input);
        assert_eq!(items, [tok(SyntaxKind::NUMBER, &input, false)]);
        let error = ldiag(message, start..end, &input[start..end]);
        let error = match fix {
            Safe(right) => error.safe(right),
            NotSafe(right) => error.not_safe(right),
            Fix::None => error,
        };
        assert_eq!(lex_diags(&input, &errors), [error], "{input:?}");
    }
}

/// Other languages write a range so, and neither point is a number's.
#[test]
fn two_points_between_two_numbers_belong_to_none_of_them() {
    let (items, errors) = lex_all_in_mode(Mode::Code, "1..5");
    assert_eq!(errors, vec![]);
    assert_eq!(
        items,
        [
            tok(SyntaxKind::NUMBER, "1", false),
            tok(SyntaxKind::DOT, ".", false),
            tok(SyntaxKind::DOT, ".", false),
            tok(SyntaxKind::NUMBER, "5", false),
        ]
    );
}

#[test]
fn a_hex_e_is_a_digit_and_a_lone_carriage_return_is_an_error() {
    // Regression: `0xfe-1` and `0x1e+2` must NOT swallow `-1` / `+2` as a scientific exponent!
    // Per Lexical structure → Source text, and Compiler → 10. The front end → The lexers → Errors
    // the lexer finds, a lone `\r` is `ERROR_CHAR` trivia with an error
    // (not `NEWLINE`), so `a` after `\r` has `break_before: false`.
    let input = "0xfe-1 0x1e+2 1e-3 1e+3 1e-\ra";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NUMBER, "0xfe", false),
            tok(SyntaxKind::MINUS, "-", false),
            tok(SyntaxKind::NUMBER, "1", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0x1e", false),
            tok(SyntaxKind::PLUS, "+", false),
            tok(SyntaxKind::NUMBER, "2", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e-3", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e+3", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e", false),
            tok(SyntaxKind::MINUS, "-", false),
            triv(SyntaxKind::ERROR_CHAR, "\r"),
            tok(SyntaxKind::NAME, "a", false),
        ]
    );
    assert_eq!(
        lex_diags(input, &errors),
        [
            ldiag(
                S010::Letters {
                    found: "1e",
                    digits: "1",
                    rest: "e"
                },
                24..26,
                "1e"
            ),
            ldiag(S038::LineBreak { code: "U+000D" }, 27..28, "\r").safe("\n"),
        ]
    );
}

#[test]
fn prefixed_numbers_stop_before_a_sign_and_an_exponent_needs_digits() {
    let input = "0xFE-1 0x1E+2 0b10-1 0o17-1 1E-3 1.5e-3 1e+ 1e-a";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NUMBER, "0xFE", false),
            tok(SyntaxKind::MINUS, "-", false),
            tok(SyntaxKind::NUMBER, "1", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0x1E", false),
            tok(SyntaxKind::PLUS, "+", false),
            tok(SyntaxKind::NUMBER, "2", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0b10", false),
            tok(SyntaxKind::MINUS, "-", false),
            tok(SyntaxKind::NUMBER, "1", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0o17", false),
            tok(SyntaxKind::MINUS, "-", false),
            tok(SyntaxKind::NUMBER, "1", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1E-3", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1.5e-3", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e", false),
            tok(SyntaxKind::PLUS, "+", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e", false),
            tok(SyntaxKind::MINUS, "-", false),
            tok(SyntaxKind::NAME, "a", false),
        ]
    );
    let no_exponent_digits = |at: std::ops::Range<usize>| {
        ldiag(
            S010::Letters {
                found: "1e",
                digits: "1",
                rest: "e",
            },
            at,
            "1e",
        )
    };
    assert_eq!(
        lex_diags(input, &errors),
        [no_exponent_digits(40..42), no_exponent_digits(44..46)]
    );
}
