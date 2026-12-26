//! `::` between two names, as Rust and C++ write it: `Plan::Free` (Language specification → Lexical
//! structure → Operators and punctuation). It's the token of a `.`, and two colons anywhere else are two.

use laros_diagnostics::words::Place::Between;
use laros_syntax::{Mode, SyntaxKind};

use crate::{at, lex_all_in_mode, lex_diags, of_word, tok, triv};

#[test]
fn two_colons_between_names_are_one_dot() {
    let input = "Plan::Free(ui::Todo)\na::_b std::string";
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
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "std", false),
            tok(SyntaxKind::DOT, "::", false),
            tok(SyntaxKind::KW_STRING, "string", false),
        ]
    );
    // Behind the name of a type, a `.` is what's meant.
    let error = |nth: usize| of_word("::", Between, at(input, "::", nth));
    assert_eq!(
        lex_diags(input, &errors),
        [error(0).not_safe("."), error(1), error(2), error(3)]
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
