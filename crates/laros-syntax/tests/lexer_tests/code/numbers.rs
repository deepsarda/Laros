//! Number literals: units, prefixes, signs, and every malformed number as one token with
//! one error (Language specification → Lexical structure → Literals → Numbers).

use laros_diagnostics::{
    NoteId,
    messages::{S010, S011, S012, S038, S048, S049, S050, S051, S052, S053, S054},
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

/// Each malformed number stays one `NUMBER` token, with one error spanning it.
macro_rules! malformed_number {
    ($($name:ident: $input:literal, $message:expr;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let (items, errors) = lex_all_in_mode(Mode::Code, input);
            assert_eq!(items, vec![tok(SyntaxKind::NUMBER, input, false)]);
            assert_eq!(
                lex_diags(input, &errors),
                [ldiag($message, 0..input.len(), input)]
            );
        }
    )*};
}

malformed_number! {
    a_leading_zero: "007", S051 { found: "007", fix: NoteId::WriteItOrOctal.with(["7"]) };
    // An octal number has no point, no unit, and no 8 or 9.
    a_leading_zero_before_a_point: "007.5", S051 { found: "007.5", fix: NoteId::WriteTheNumber.with(["7.5"]) };
    two_zeros_before_a_point: "00.5", S051 { found: "00.5", fix: NoteId::WriteTheNumber.with(["0.5"]) };
    a_leading_zero_before_an_exponent: "05e3", S051 { found: "05e3", fix: NoteId::WriteTheNumber.with(["5e3"]) };
    a_leading_zero_before_a_unit: "007m", S051 { found: "007m", fix: NoteId::WriteTheNumber.with(["7m"]) };
    a_leading_zero_before_a_digit_no_octal_number_has: "089", S051 { found: "089", fix: NoteId::WriteTheNumber.with(["89"]) };
    a_letter_after_the_last_digit: "3x", S010 { found: "3x", digits: "3", rest: "x" };
    a_word_that_is_not_a_unit: "5min", S048 { found: "5min", unit: "min", right: "5m" };
    a_unit_in_the_wrong_case: "10KB", S049 { found: "10KB", unit: "KB", right: "10kB" };
    an_uppercase_prefix: "0XFF", S050 { found: "0XFF", right: "0xFF" };
    a_digit_outside_the_base: "0b12", S053 { found: "0b12", wrong: "2", what: NoteId::ABinaryDigit, kind: NoteId::ABinaryNumber, digits: NoteId::BinaryDigits };
    a_binary_number_with_only_a_wrong_digit: "0b2", S053 { found: "0b2", wrong: "2", what: NoteId::ABinaryDigit, kind: NoteId::ABinaryNumber, digits: NoteId::BinaryDigits };
    a_unit_after_a_prefixed_number: "0b1ms", S053 { found: "0b1ms", wrong: "m", what: NoteId::ABinaryDigit, kind: NoteId::ABinaryNumber, digits: NoteId::BinaryDigits };
    a_digit_outside_octal: "0o8", S053 { found: "0o8", wrong: "8", what: NoteId::AnOctalDigit, kind: NoteId::AnOctalNumber, digits: NoteId::OctalDigits };
    a_later_digit_outside_octal: "0o19", S053 { found: "0o19", wrong: "9", what: NoteId::AnOctalDigit, kind: NoteId::AnOctalNumber, digits: NoteId::OctalDigits };
    a_letter_outside_hex: "0xG1", S053 { found: "0xG1", wrong: "G", what: NoteId::AHexDigit, kind: NoteId::AHexNumber, digits: NoteId::HexDigits };
    a_later_letter_outside_hex: "0x1g", S053 { found: "0x1g", wrong: "g", what: NoteId::AHexDigit, kind: NoteId::AHexNumber, digits: NoteId::HexDigits };
    a_hex_prefix_with_no_digit: "0x", S052 { found: "0x", example: "0xFF" };
    a_binary_prefix_with_no_digit: "0b", S052 { found: "0b", example: "0b1010" };
    an_octal_prefix_with_no_digit: "0o", S052 { found: "0o", example: "0o17" };
    a_binary_prefix_with_an_underscore_and_no_digit: "0b_", S052 { found: "0b_", example: "0b1010" };
    no_digit_before_the_point: ".5", S012 { found: ".5", right: "0.5" };
    no_digit_after_the_point: "5.", S054 { found: "5.", right: "5.0` or `5" };
    two_underscores_in_a_row: "1__000", S011 { found: "1__000", right: "1_000" };
    two_underscores_in_a_hex_number: "0xA__B", S011 { found: "0xA__B", right: "0xA_B" };
    an_underscore_at_the_end: "1_", S011 { found: "1_", right: "1" };
    an_underscore_after_the_prefix: "0x_1", S011 { found: "0x_1", right: "0x1" };
    an_underscore_after_the_prefix_of_hex_letters: "0x_ff", S011 { found: "0x_ff", right: "0xff" };
    an_underscore_before_the_point: "1_.5", S011 { found: "1_.5", right: "1.5" };
    an_underscore_before_the_exponent: "1_e5", S011 { found: "1_e5", right: "1e5" };
    an_underscore_after_the_exponent: "1e_5", S011 { found: "1e_5", right: "1e5" };
    an_underscore_before_a_unit: "1_ms", S011 { found: "1_ms", right: "1ms" };
    two_underscores_in_a_row_before_a_unit: "1__000ms", S011 { found: "1__000ms", right: "1_000ms" };
}

// A number with two mistakes is one error too, and what it writes has neither, unless the mistake is
// a digit that's missing or outside the base.
malformed_number! {
    leading_zeros_and_nothing_else: "00", S051 { found: "00", fix: NoteId::WriteTheNumber.with(["0"]) };
    leading_zeros_before_an_exponent: "00e3", S051 { found: "00e3", fix: NoteId::WriteTheNumber.with(["0e3"]) };
    a_leading_zero_before_an_underscore: "0_7", S051 { found: "0_7", fix: NoteId::WriteItOrOctal.with(["7"]) };
    a_leading_zero_before_a_word_that_is_no_unit: "05min", S048 { found: "05min", unit: "min", right: "5m" };
    a_leading_zero_before_a_unit_in_the_wrong_case: "05KB", S049 { found: "05KB", unit: "KB", right: "5kB" };
    a_leading_zero_and_no_digit_after_the_point: "05.", S054 { found: "05.", right: "5.0` or `5" };
    an_uppercase_prefix_before_an_underscore_at_the_end: "0B1_", S050 { found: "0B1_", right: "0b1" };
    an_uppercase_prefix_before_letters_outside_the_base: "0XZZ", S053 { found: "0XZZ", wrong: "Z", what: NoteId::AHexDigit, kind: NoteId::AHexNumber, digits: NoteId::HexDigits };
    a_hex_prefix_with_an_underscore_and_no_digit: "0x_", S052 { found: "0x_", example: "0xFF" };
    two_underscores_before_a_hex_letter: "0x1__f", S011 { found: "0x1__f", right: "0x1_f" };
    an_underscore_before_a_letter: "1_x", S010 { found: "1_x", digits: "1", rest: "_x" };
    an_exponent_of_an_underscore_alone: "1e_", S010 { found: "1e_", digits: "1", rest: "e_" };
    an_underscore_before_the_point_of_a_number_with_another: "1_000_.5", S011 { found: "1_000_.5", right: "1_000.5" };
    no_digit_before_the_point_and_an_underscore_at_the_end: ".5_", S012 { found: ".5_", right: "0.5" };
    no_digit_before_the_point_of_a_number_with_a_unit: ".5ms", S012 { found: ".5ms", right: "0.5ms" };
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
                S010 {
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
            S010 {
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
