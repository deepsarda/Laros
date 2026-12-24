//! The header of a `for` or an `@for` written without its parentheses, which is one error whatever
//! else it lacks. Which of its words is the item and which the list is told here, so the body
//! finds the names it declares, and no word is looked up as a type that was never meant as one.

use crate::SyntaxKind;
use crate::parser::foreign::{is_declaring_word, type_in_code_at};
use crate::parser::stmt::for_loop::skip_rest_of_header;
use crate::parser::stmt::loop_key::{at_key, parse_key};
use crate::parser::{Parser, decls, expr};

/// Reads the header at the cursor, and returns `true`, when it doesn't start with its item: its
/// list comes first ([`at_list`]), or nothing tells which word is which, as in `names n`.
///
/// Otherwise it reads on as one in parentheses does, once a word before the item that's no type,
/// like the `int` of `int x of xs`, is taken.
pub(super) fn parse_other_order(p: &mut Parser<'_>) -> bool {
    if at_list(p) {
        parse_list_first(p);
        return true;
    }
    if !at_word_before_name(p) {
        return false;
    }
    if at_word_before_list(p, 2) {
        let word = p.start();
        p.bump();
        word.complete(p, SyntaxKind::ERROR);
        return false;
    }
    skip_rest_of_header(p);
    true
}

/// Whether the header at the cursor starts with its list: `names`, `names.sorted()`, or `names as
/// name`, as Svelte and PHP write a loop. One word with a capital is the item's type.
fn at_list(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) || at_word_before_item(p) {
        return false;
    }
    let end = type_in_code_at(p, 0).map_or(1, |ty| ty.end);
    match p.nth(end) {
        SyntaxKind::NAME if !p.nth_break_before(end) => {
            p.nth_is_contextual_kw(end, "as") && !at_word_before_list(p, end + 1)
        }
        SyntaxKind::COLON => false,
        SyntaxKind::NAME
        | SyntaxKind::L_BRACE
        | SyntaxKind::R_PAREN
        | SyntaxKind::SEMI
        | SyntaxKind::EOF => !starts_with_capital(p.nth_text(end - 1)),
        _ => true,
    }
}

/// Whether the cursor stands at a word that's no type, with a name after it on its line. A `let`,
/// `const` or `var` is read with the item.
fn at_word_before_name(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && !starts_with_capital(p.current_text())
        && p.nth(1) == SyntaxKind::NAME
        && !p.nth_break_before(1)
        && !at_word_before_list(p, 1)
        && !at_word_before_item(p)
}

/// Whether a word stands at the cursor before the item's type or name that's none of the two:
/// `const`, `let` or `mut`.
fn at_word_before_item(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::KW_MUT) || is_declaring_word(p, 0)
}

/// Whether lookahead token `n` is the header's `of`, or the `in` of other languages.
pub(super) fn at_word_before_list(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_is_contextual_kw(n, "of") || p.nth_is_contextual_kw(n, "in")
}

fn starts_with_capital(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase())
}

/// The list, then the item after an `as`. One taken apart there, as in `names as n, i` or `names
/// as { a, b }`, isn't read, so it's missing, and what the body uses of it is no other mistake.
pub(super) fn parse_list_first(p: &mut Parser<'_>) {
    let _ = expr::parse_expr(p);
    if p.at_contextual_kw("as") && !p.current_break_before() {
        let word = p.start();
        p.bump();
        word.complete(p, SyntaxKind::ERROR);
        if p.is_type_then_value_ident() {
            decls::parse_type(p);
        }
        if p.at(SyntaxKind::NAME) && !matches!(p.nth(1), SyntaxKind::COMMA | SyntaxKind::FAT_ARROW)
        {
            decls::parse_name_def(p);
        } else if at_braces_before_body(p) {
            let parts = p.start();
            p.skip_construct();
            parts.complete(p, SyntaxKind::ERROR);
        }
    }
    if at_key(p) {
        parse_key(p);
    }
    skip_rest_of_header(p);
}

/// Whether a `{ … }` stands at the cursor with the body's `{` after it on its line.
fn at_braces_before_body(p: &mut Parser<'_>) -> bool {
    let open = p.current_token_start();
    p.at(SyntaxKind::L_BRACE)
        && p.closes_on_line(open).is_some_and(|close| {
            let after = &p.text()[close + 1..];
            after.trim_start_matches([' ', '\t']).starts_with('{')
        })
}
