//! What code refuses: JavaScript's operators, single quotes and backticks, non-ASCII names
//! and characters no token takes (Language specification → Lexical structure → Comments, Names, Literals → Strings, and
//! Operators and punctuation).

use laros_diagnostics::Code;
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
            Code::S014,
            at(input, "===", 0),
            "===",
            "`===` is JavaScript's. Laros's `==` always compares values",
            "Write … == ….",
        )
        .safe("=="),
        ldiag(
            Code::S014,
            at(input, "!==", 0),
            "!==",
            "`!==` is JavaScript's. Laros's `!=` always compares values",
            "Write … != ….",
        )
        .safe("!="),
        ldiag(
            Code::S056,
            at(input, "**", 0),
            "**",
            "`**` is JavaScript's, and Laros has no exponent operator",
            "Write math.pow(…, …).",
        ),
        ldiag(
            Code::S055,
            at(input, "++", 0),
            "++",
            "`++` is JavaScript's, and Laros has no increment",
            "Write … += 1.",
        ),
        ldiag(
            Code::S055,
            at(input, "--", 0),
            "--",
            "`--` is JavaScript's, and Laros has no decrement",
            "Write … -= 1.",
        ),
        ldiag(
            Code::S058,
            at(input, "&", 0),
            "&",
            "`&` is JavaScript's bitwise AND operator, which Laros doesn't have",
            "Write math.bitAnd(…, …) for whole numbers, or … && … for booleans.",
        ),
        ldiag(
            Code::S057,
            at(input, "^", 0),
            "^",
            "`^` is JavaScript's bitwise XOR operator, which Laros doesn't have",
            "Write math.bitXor(…, …).",
        ),
        ldiag(
            Code::S057,
            at(input, "~", 0),
            "~",
            "`~` is JavaScript's bitwise NOT operator, which Laros doesn't have",
            "Write math.bitNot(…).",
        ),
        ldiag(
            Code::S006,
            at(input, "'hi'", 0),
            "'hi'",
            "strings use double quotes, and 'hi' uses single ones",
            "Write \"hi\". laros fix writes it.",
        )
        .safe("\"hi\""),
        ldiag(
            Code::S006,
            at(input, "`yo`", 0),
            "`yo`",
            "strings use double quotes, and `yo` uses backticks",
            "Write \"yo\". laros fix writes it.",
        )
        .safe("\"yo\""),
        ldiag(
            Code::S013,
            at(input, "größe", 0),
            "größe",
            "`größe` isn't a name: a name's letters are a to z and A to Z",
            "Rename it with the letters a to z and A to Z.",
        ),
        ldiag(
            Code::S037,
            at(input, "“", 0),
            "“",
            "`“` can't stand in code: it's a typographic quote, and strings use `\"`",
            "Write \"…\", with straight quotes.",
        ),
        ldiag(
            Code::S039,
            at(input, "\u{00a0}", 0),
            "\u{00a0}",
            "U+00A0, a non-breaking space, can't stand in code",
            "Replace it with an ordinary space.",
        ),
    ];
    // A byte-order mark anywhere but the very start is a stray character (Lexical structure → Source text),
    // named by its code point since it's invisible.
    let last_bom = input.len() - '\u{feff}'.len_utf8();
    expected.push(ldiag(
        Code::S038,
        last_bom..input.len(),
        "\u{feff}",
        "U+FEFF, a byte-order mark that isn't the file's first character, can't stand in code",
        "Remove it.",
    ));
    assert_eq!(lex_diags(input, &errors), expected);
}

/// `laros fix` turns every closed single-quoted or backtick string into the double-quoted
/// string with the same text (Lexical structure → Literals → Strings, rule 1): JavaScript's escapes are rewritten,
/// a `"` gets its backslash, and a backtick's `${` becomes the sign of Laros's own values.
pub(super) fn converted(input: &str, quotes: &str, laros: &str) -> LexDiag {
    ldiag(
        Code::S006,
        0..input.len(),
        input,
        &format!("strings use double quotes, and {input} uses {quotes}"),
        &format!("Write {laros}. laros fix writes it."),
    )
    .safe(laros)
}

macro_rules! closed_js_string {
    ($($name:ident: $input:literal, $quotes:literal => $laros:literal;)*) => {$(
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
        "'say \"hi\"'", "single ones" => "\"say \\\"hi\\\"\"";
    an_escaped_apostrophe_becomes_a_plain_one:
        "'it\\'s'", "single ones" => "\"it's\"";
    an_escaped_double_quote_stays_escaped:
        "'a\\\"b'", "single ones" => "\"a\\\"b\"";
    a_backtick_interpolation_stays_a_value:
        "`a ${b} c`", "backticks" => "\"a @{b} c\"";
}

/// "In single quotes it can be the value or text. So the fix … changes only the quotes, … and the `${` has
/// rule 2's error, as between double quotes" (Lexical structure → Literals → Strings).
#[test]
fn a_dollar_and_a_brace_in_single_quotes_are_an_error_beside_the_one_of_the_quotes() {
    let input = "'${x}'";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(items, vec![tok(SyntaxKind::BAD_STRING, input, false)]);
    let expected = [converted(input, "single ones", "\"${x}\""), dollar_sign(1)];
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
            Code::S043,
            0..5,
            "'open",
            "strings use double quotes, and 'open uses single ones",
            "Write it between double quotes, closed where the string ends.",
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
            Code::S045,
            0..input.len(),
            input,
            "strings use double quotes, and `a ${`b`} c` uses backticks",
            "Write it between double quotes, and the code in it as Laros code, in @{…}.",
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
    let space = "a space that isn't an ordinary one";
    let invisible = "an invisible character";
    for (ch, code, what, fix) in [
        (
            '\u{2003}',
            Code::S039,
            space,
            "Replace it with an ordinary space.",
        ),
        (
            '\u{3000}',
            Code::S039,
            space,
            "Replace it with an ordinary space.",
        ),
        ('\0', Code::S038, "a NUL character", "Remove it."),
        ('\u{7}', Code::S038, "a control character", "Remove it."),
        ('\u{200B}', Code::S038, invisible, "Remove it."),
        ('\u{00AD}', Code::S038, invisible, "Remove it."),
        ('\u{202E}', Code::S038, invisible, "Remove it."),
        ('\u{061C}', Code::S038, invisible, "Remove it."),
        ('\u{FFF9}', Code::S038, invisible, "Remove it."),
        ('\u{E0041}', Code::S038, invisible, "Remove it."),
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
            [ldiag(
                code,
                1..1 + ch.len_utf8(),
                &ch_text,
                &format!("U+{:04X}, {what}, can't stand in code", u32::from(ch)),
                fix,
            )],
            "{ch:?}"
        );
    }
}
