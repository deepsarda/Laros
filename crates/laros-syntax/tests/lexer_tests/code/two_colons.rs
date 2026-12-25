//! `::` between two names, as Rust and C++ write it: "`Plan.Free`", and `std::string` is "`string`"
//! (Language specification → Lexical structure → Operators and punctuation). It's the token of a `.`,
//! and two colons anywhere else are two.

use laros_diagnostics::{NoteId, messages::S149};
use laros_syntax::{Mode, SyntaxKind};

use crate::{at, ldiag, lex_all_in_mode, lex_diags, tok, triv};

#[test]
fn two_colons_between_names_are_one_dot() {
    let input = "Plan::Free(ui::Todo)\na::_b";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NAME, "Plan", false),
            tok(SyntaxKind::DOT, "::", false),
            tok(SyntaxKind::NAME, "Free", false),
            tok(SyntaxKind::L_PAREN, "(", false),
            tok(SyntaxKind::NAME, "ui", false),
            tok(SyntaxKind::DOT, "::", false),
            tok(SyntaxKind::NAME, "Todo", false),
            tok(SyntaxKind::R_PAREN, ")", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::NAME, "a", true),
            tok(SyntaxKind::DOT, "::", false),
            tok(SyntaxKind::NAME, "_b", false),
        ]
    );
    let error = |nth: usize, laros: &str| {
        ldiag(
            S149 {
                word: "::",
                fix: NoteId::WriteInstead.with([laros]),
            },
            at(input, "::", nth),
            "::",
        )
        .safe(".")
    };
    assert_eq!(
        lex_diags(input, &errors),
        vec![error(0, "Plan.Free"), error(1, "ui.Todo"), error(2, "a._b")]
    );
}

/// The namespace is no part of the type, and `std::vector` is no type of Laros's.
#[test]
fn a_namespace_before_a_built_in_type_is_no_token() {
    let input = "std::string a std::strings";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(
        items,
        vec![
            triv(SyntaxKind::ERROR_CHAR, "std::"),
            tok(SyntaxKind::KW_STRING, "string", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "a", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "std", false),
            tok(SyntaxKind::DOT, "::", false),
            tok(SyntaxKind::NAME, "strings", false),
        ]
    );
    assert_eq!(
        lex_diags(input, &errors),
        vec![
            ldiag(
                S149 {
                    word: "std::",
                    fix: NoteId::WriteInstead.with(["string"])
                },
                at(input, "std::", 0),
                "std::"
            )
            .safe(""),
            ldiag(
                S149 {
                    word: "::",
                    fix: NoteId::WriteInstead.with(["std.strings"])
                },
                at(input, "::", 1),
                "::"
            )
            .safe("."),
        ]
    );
}

#[test]
fn colons_that_touch_no_name_on_one_side_stay_colons() {
    let input = "a:b a: :b a:: b a ::b 1::c";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(errors, vec![]);
    let colon = || tok(SyntaxKind::COLON, ":", false);
    let name = |name| tok(SyntaxKind::NAME, name, false);
    let blank = || triv(SyntaxKind::WHITESPACE, " ");
    assert_eq!(
        items,
        vec![
            name("a"),
            colon(),
            name("b"),
            blank(),
            name("a"),
            colon(),
            blank(),
            colon(),
            name("b"),
            blank(),
            name("a"),
            colon(),
            colon(),
            blank(),
            name("b"),
            blank(),
            name("a"),
            blank(),
            colon(),
            colon(),
            name("b"),
            blank(),
            tok(SyntaxKind::NUMBER, "1", false),
            colon(),
            colon(),
            name("c"),
        ]
    );
}
