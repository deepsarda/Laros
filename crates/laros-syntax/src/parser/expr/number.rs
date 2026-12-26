//! A number where a value goes: alone, as the count of a rate, `10 per 1m`, or with its unit behind a
//! blank.
//!
//! **A unit apart from its number, or in words, is one error that writes the literal** (Language
//! specification → Lexical structure → Literals → Unit literals, rule 1): `30 s` and `30 seconds` are
//! `30s`. A rate whose `per` has anything but a duration behind it is one error too.

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S141, S171},
};

use crate::SyntaxKind;
use crate::lexer::{SaidUnit, Unit};
use crate::parser::expr::foreign_infix::is_infix_word;
use crate::parser::expr::operators::is_infix_op;
use crate::parser::{CompletedMarker, Parser};

/// Reads the number at the cursor, with its unit or the rest of its rate.
pub(super) fn parse_number(p: &mut Parser<'_>) -> CompletedMarker {
    if let Some(tokens) = rate_at(p) {
        return parse_rate(p, tokens);
    }
    if let Some(unit) = unit_after_blank(p) {
        return parse_number_apart_from_unit(p, unit);
    }
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::LITERAL_EXPR)
}

/// How many tokens the rate at the cursor's number has, if one stands there: the number, its `per`, and
/// what stands in place of the duration, which may be missing. `per` is a name anywhere else, so on the line
/// below a whole statement it starts another one (Language specification → Lexical structure → Statements
/// and line breaks).
fn rate_at(p: &mut Parser<'_>) -> Option<usize> {
    if !p.nth_is_contextual_kw(1, "per") {
        return None;
    }
    let over_lines = p.goes_on_over_lines();
    let is_below = p.nth_break_before(1);
    if p.nth(2) == SyntaxKind::DURATION_LIT && (over_lines || !is_below) {
        return Some(3);
    }
    if is_below {
        return None;
    }
    if p.nth_break_before(2) && !over_lines {
        return Some(2);
    }
    match p.nth(2) {
        SyntaxKind::COMMA
        | SyntaxKind::SEMI
        | SyntaxKind::R_PAREN
        | SyntaxKind::R_BRACKET
        | SyntaxKind::R_BRACE
        | SyntaxKind::EOF => Some(2),
        SyntaxKind::NAME if is_infix_word(p, 2) => None,
        SyntaxKind::NUMBER => {
            let has_word =
                p.nth(3) == SyntaxKind::NAME && !p.nth_break_before(3) && !is_infix_word(p, 3);
            Some(if has_word { 4 } else { 3 })
        }
        SyntaxKind::NAME | SyntaxKind::SIZE_LIT | SyntaxKind::PERCENT_LIT => Some(3),
        _ => None,
    }
}

/// Reads the rate at the cursor's number, of so many `tokens`. One that isn't written as in Laros is an
/// error node, as it's no value.
fn parse_rate(p: &mut Parser<'_>, tokens: usize) -> CompletedMarker {
    let is_rate = p.nth(2) == SyntaxKind::DURATION_LIT;
    if tokens > 2 && !(is_rate && !has_prefix(p.current_text())) {
        let whole = p.current_range().cover(p.nth_range(tokens - 1));
        let word = p.nth_text(2);
        let is_unit = matches!(Unit::from_suffix(word), Some(Unit::Duration(_)));
        if is_unit {
            let before = TextRange::empty(p.nth_range(2).start());
            p.error_with_changes(S141 {}, whole, [(before, "1".to_owned())]);
        } else {
            p.error_at(S141 {}, whole);
        }
    }
    let m = p.start();
    for _ in 0..tokens {
        p.bump();
    }
    let kind = if is_rate {
        SyntaxKind::RATE_EXPR
    } else {
        SyntaxKind::ERROR
    };
    let rate = m.complete(p, kind);
    if tokens == 2 {
        report_missing_duration(p);
    }
    rate
}

/// Reports that a duration is missing behind the `per` before the cursor.
fn report_missing_duration(p: &mut Parser<'_>) {
    if p.report_stray_close() {
        return;
    }
    if p.current_break_before() || p.at(SyntaxKind::EOF) {
        p.error_missing_above("per", NoteId::MissingDuration);
    } else {
        p.error_missing("per", NoteId::MissingDuration);
    }
}

/// Whether a number's `text` is in hex, binary or octal, which a rate doesn't count in.
fn has_prefix(text: &str) -> bool {
    matches!(text.get(..2), Some("0x" | "0b" | "0o"))
}

/// Whether a number's `text` has no prefix like `0x`, so a unit may follow it.
fn is_decimal(text: &str) -> bool {
    !text.contains(|c: char| c.is_ascii_alphabetic())
}

/// The unit that the word after the decimal number at the cursor stands for, with nothing but a blank
/// between them, as in `after(5 s)` and `x = 5 seconds`. The value ends there, or goes on with an
/// operator: a word that starts something of its own, as in `x = 5 d.y = 1`, is no unit.
fn unit_after_blank(p: &mut Parser<'_>) -> Option<SaidUnit> {
    if p.nth(1) != SyntaxKind::NAME {
        return None;
    }
    let unit = SaidUnit::from_word(p.nth_text(1))?;
    let (number, word) = (p.current_range(), p.nth_range(1));
    let between = &p.text()[TextRange::new(number.end(), word.start())];
    let is_apart = is_decimal(p.current_text())
        && !between.is_empty()
        && between.trim_start_matches([' ', '\t']).is_empty();
    (is_apart && is_value_over_at(p, 2)).then_some(unit)
}

/// Whether what stands at lookahead token `n` ends the value before it, or goes on with it as an
/// operator.
fn is_value_over_at(p: &mut Parser<'_>, n: usize) -> bool {
    let next = p.nth(n);
    p.nth_break_before(n)
        || is_infix_op(next)
        || is_infix_word(p, n)
        || matches!(
            next,
            SyntaxKind::COMMA
                | SyntaxKind::SEMI
                | SyntaxKind::COLON
                | SyntaxKind::R_PAREN
                | SyntaxKind::R_BRACKET
                | SyntaxKind::R_BRACE
                | SyntaxKind::KW_IF
                | SyntaxKind::KW_ELSE
                | SyntaxKind::EOF
        )
}

/// The number at the cursor and the word for its `unit`, with a blank between them, as one error node:
/// neither is a value of its own.
fn parse_number_apart_from_unit(p: &mut Parser<'_>, unit: SaidUnit) -> CompletedMarker {
    let whole = p.current_range().cover(p.nth_range(1));
    let right = unit.literal(p.current_text());
    p.error_with_fix(S171 { right: &*right }, whole, &*right);
    let m = p.start();
    p.bump(); // number
    p.bump(); // unit
    m.complete(p, SyntaxKind::ERROR)
}
