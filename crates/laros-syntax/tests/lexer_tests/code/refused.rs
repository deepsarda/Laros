//! What code refuses: JavaScript's operators, single quotes and backticks, non-ASCII names
//! and characters no token takes (Language specification → Lexical structure → Comments, Names, Literals → Strings, and
//! Operators and punctuation).

use laros_diagnostics::words::Place::{Before, Behind, Between};
use laros_diagnostics::{
    NoteId,
    messages::{S006, S013, S037, S038},
};
use laros_syntax::{Mode, SyntaxKind};

use crate::{at, ldiag, lex_all_in_mode, lex_diags, of_word, tok, triv};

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

    let sign = |op: &str, place| of_word(op, place, at(input, op, 0));
    let mut expected = vec![
        sign("===", Between).safe("=="),
        sign("!==", Between).safe("!="),
        sign("**", Between),
        sign("++", Behind),
        sign("--", Behind),
        sign("&", Between),
        sign("^", Between),
        sign("~", Before),
        ldiag(
            S006::Quotes {
                words: NoteId::SingleQuotes,
            },
            at(input, "'hi'", 0),
            "'hi'",
        )
        .safe("\"hi\""),
        ldiag(
            S006::Quotes {
                words: NoteId::Backticks,
            },
            at(input, "`yo`", 0),
            "`yo`",
        )
        .safe("\"yo\""),
        ldiag(
            S013::OtherLetters { found: "größe" },
            at(input, "größe", 0),
            "größe",
        ),
        ldiag(S037 { found: "“" }, at(input, "“", 0), "“"),
        ldiag(
            S038::Space { code: "U+00A0" },
            at(input, "\u{00a0}", 0),
            "\u{00a0}",
        )
        .safe(" "),
    ];
    // A byte-order mark anywhere but the very start is a stray character (Lexical structure → Source text),
    // named by its code point since it's invisible.
    let last_bom = input.len() - '\u{feff}'.len_utf8();
    let mark = S038::Invisible { code: "U+FEFF" };
    expected.push(ldiag(mark, last_bom..input.len(), "\u{feff}").safe(""));
    assert_eq!(lex_diags(input, &errors), expected);
}
