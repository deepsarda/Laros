//! What code refuses: JavaScript's operators, single quotes and backticks, non-ASCII names
//! and characters no token takes (Language specification → Lexical structure → Comments, Names, Literals → Strings, and
//! Operators and punctuation).

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S006, S013, S014, S037, S038, S039, S043, S045, S055, S056, S057, S058},
};
use laros_syntax::{Mode, SyntaxKind};

use crate::value_signs::dollar_sign;
use crate::{LexDiag, at, ldiag, lex_all_in_mode, lex_diags, tok, triv};

#[test]
fn javascript_operators_quotes_and_stray_characters_are_each_one_error() {
    let input = "\u{feff}a === b !== c ** d ++ e -- f & g ^ ~h 'hi' `yo` größe “\u{00a0}\u{feff}";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);

    assert_eq!(
        items,
        vec![
            triv(SyntaxKind::BOM, "\u{feff}"),
            tok(SyntaxKind::NAME, "a", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_EQ_EQ_EQ, "===", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "b", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BANG_EQ_EQ, "!==", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "c", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_STAR_STAR, "**", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "d", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_PLUS_PLUS, "++", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "e", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_MINUS_MINUS, "--", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "f", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BIT_AND, "&", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "g", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BIT_XOR, "^", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BIT_NOT, "~", false),
            tok(SyntaxKind::NAME, "h", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::BAD_STRING, "'hi'", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::BAD_STRING, "`yo`", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "größe", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::ERROR_CHAR, "“"),
            triv(SyntaxKind::ERROR_CHAR, "\u{00a0}"),
            triv(SyntaxKind::ERROR_CHAR, "\u{feff}"), // mid-file BOM is ERROR_CHAR, not BOM!
        ]
    );

    let mut expected = vec![
        ldiag(
            S014 {
                sign: "===",
                ours: "==",
                fix: "… == …",
            },
            at(input, "===", 0),
            "===",
        )
        .safe("=="),
        ldiag(
            S014 {
                sign: "!==",
                ours: "!=",
                fix: "… != …",
            },
            at(input, "!==", 0),
            "!==",
        )
        .safe("!="),
        ldiag(
            S056 {
                instead: "math.pow(…, …)",
            },
            at(input, "**", 0),
            "**",
        ),
        ldiag(
            S055 {
                sign: "++",
                what: NoteId::Increment,
                fix: NoteId::WriteTheCode.with(["… += 1"]),
            },
            at(input, "++", 0),
            "++",
        ),
        ldiag(
            S055 {
                sign: "--",
                what: NoteId::Decrement,
                fix: NoteId::WriteTheCode.with(["… -= 1"]),
            },
            at(input, "--", 0),
            "--",
        ),
        ldiag(
            S058 {
                sign: "&",
                what: NoteId::And,
                fix: NoteId::WriteTheCallOrTheTest.with(["math.bitAnd(…, …)", "… && …"]),
            },
            at(input, "&", 0),
            "&",
        ),
        ldiag(
            S057 {
                sign: "^",
                what: NoteId::BitwiseXor,
                instead: "math.bitXor(…, …)",
            },
            at(input, "^", 0),
            "^",
        ),
        ldiag(
            S057 {
                sign: "~",
                what: NoteId::BitwiseNot,
                instead: "math.bitNot(…)",
            },
            at(input, "~", 0),
            "~",
        ),
        ldiag(
            S006 {
                found: "'hi'",
                words: NoteId::SingleQuotes,
                right: "\"hi\"",
            },
            at(input, "'hi'", 0),
            "'hi'",
        )
        .safe("\"hi\""),
        ldiag(
            S006 {
                found: "`yo`",
                words: NoteId::Backticks,
                right: "\"yo\"",
            },
            at(input, "`yo`", 0),
            "`yo`",
        )
        .safe("\"yo\""),
        ldiag(S013 { found: "größe" }, at(input, "größe", 0), "größe"),
        ldiag(S037 { found: "“" }, at(input, "“", 0), "“"),
        ldiag(
            S039 {
                code: "00A0",
                what: NoteId::NonBreakingSpace,
            },
            at(input, "\u{00a0}", 0),
            "\u{00a0}",
        ),
    ];
    // A byte-order mark anywhere but the very start is a stray character (Lexical structure → Source text),
    // named by its code point since it's invisible.
    let last_bom = input.len() - '\u{feff}'.len_utf8();
    expected.push(ldiag(
        S038 {
            code: "FEFF",
            what: NoteId::MisplacedByteOrderMark,
        },
        last_bom..input.len(),
        "\u{feff}",
    ));
    assert_eq!(lex_diags(input, &errors), expected);
}

/// `laros fix` turns every closed single-quoted or backtick string into the double-quoted
/// string with the same text (Lexical structure → Literals → Strings, rule 1): JavaScript's escapes are rewritten,
/// a `"` gets its backslash, and a backtick's `${` becomes the sign of Laros's own values.
pub(super) fn converted(input: &str, quotes: impl Into<Arg>, laros: &str) -> LexDiag {
    ldiag(
        S006 {
            found: input,
            words: quotes,
            right: laros,
        },
        0..input.len(),
        input,
    )
    .safe(laros)
}

macro_rules! closed_js_string {
    ($($name:ident: $input:literal, $quotes:expr => $laros:literal;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let (items, errors) = lex_all_in_mode(Mode::Code, input);
            assert_eq!(items, vec![tok(SyntaxKind::BAD_STRING, input, false)]);
            assert_eq!(lex_diags(input, &errors), [converted(input, $quotes, $laros)]);
        }
    )*};
}

closed_js_string! {
    a_double_quote_inside_single_quotes_gets_a_backslash:
        "'say \"hi\"'", NoteId::SingleQuotes => "\"say \\\"hi\\\"\"";
    an_escaped_apostrophe_becomes_a_plain_one:
        "'it\\'s'", NoteId::SingleQuotes => "\"it's\"";
    an_escaped_double_quote_stays_escaped:
        "'a\\\"b'", NoteId::SingleQuotes => "\"a\\\"b\"";
    a_backtick_interpolation_stays_a_value:
        "`a ${b} c`", NoteId::Backticks => "\"a @{b} c\"";
}

/// "In single quotes it can be the value or text. So the fix … changes only the quotes, … and the `${` has
/// rule 2's error, as between double quotes" (Lexical structure → Literals → Strings).
#[test]
fn a_dollar_and_a_brace_in_single_quotes_are_an_error_beside_the_one_of_the_quotes() {
    let input = "'${x}'";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(items, vec![tok(SyntaxKind::BAD_STRING, input, false)]);
    let quotes = converted(input, NoteId::SingleQuotes, "\"${x}\"");
    let expected = [quotes, dollar_sign(1)];
    assert_eq!(lex_diags(input, &errors), expected);
}

#[test]
fn an_unclosed_single_quoted_string_gets_advice_and_no_rewrite() {
    let input = "'open";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(items, vec![tok(SyntaxKind::BAD_STRING, input, false)]);
    assert_eq!(
        lex_diags(input, &errors),
        [ldiag(
            S043 {
                found: "'open",
                words: NoteId::SingleQuotes,
                or: ""
            },
            0..5,
            "'open"
        )]
    );
}

#[test]
fn a_backtick_string_nested_in_a_backtick_interpolation_is_one_error_with_no_rewrite() {
    // The inner string is JavaScript too, so no one double-quoted string says the same thing.
    let input = "`a ${`b`} c`";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(items, vec![tok(SyntaxKind::BAD_STRING, input, false)]);
    assert_eq!(
        lex_diags(input, &errors),
        [ldiag(
            S045 {
                found: "`a ${`b`} c`",
                words: NoteId::Backticks
            },
            0..input.len(),
            input
        )]
    );
}

/// Every invisible character no token takes is one error that names it by its code point, as
/// diagnostics print it (Lexical structure → Source text: "An invisible one is named by its code
/// point"): a space other than the ordinary one, a NUL, a control character, and one that prints
/// as nothing or reorders the line. The character is skipped as error trivia, so the names on
/// either side are read as they are.
#[test]
fn every_invisible_character_is_one_error_naming_its_code_point() {
    let space = |code| {
        Message::from(S039 {
            code,
            what: NoteId::SpaceCharacter,
        })
    };
    let not_shown = |code, what| Message::from(S038 { code, what });
    let invisible = |code| not_shown(code, NoteId::InvisibleCharacter);
    for (ch, message) in [
        ('\u{2003}', space("2003")),
        ('\u{3000}', space("3000")),
        ('\0', not_shown("0000", NoteId::NulCharacter)),
        ('\u{7}', not_shown("0007", NoteId::ControlCharacter)),
        ('\u{200B}', invisible("200B")),
        ('\u{00AD}', invisible("00AD")),
        ('\u{202E}', invisible("202E")),
        ('\u{061C}', invisible("061C")),
        ('\u{FFF9}', invisible("FFF9")),
        ('\u{E0041}', invisible("E0041")),
    ] {
        let input = format!("a{ch}b");
        let ch_text = ch.to_string();
        let (items, errors) = lex_all_in_mode(Mode::Code, &input);
        assert_eq!(
            items,
            vec![
                tok(SyntaxKind::NAME, "a", false),
                triv(SyntaxKind::ERROR_CHAR, &ch_text),
                tok(SyntaxKind::NAME, "b", false),
            ],
            "{ch:?}"
        );
        assert_eq!(
            lex_diags(&input, &errors),
            [ldiag(message, 1..1 + ch.len_utf8(), &ch_text)],
            "{ch:?}"
        );
    }
}
