//! A number where a value goes: alone, as the count of a rate, `10 per 1m`, or with its unit behind a
//! blank.
//!
//! **A unit apart from its number, or in words, is one error that writes the literal** (Language
//! specification → Lexical structure → Literals → Unit literals, rule 1): `30 s` and `30 seconds` are
//! `30s`, and `5 per minute` is `5 per 1m`. A rate that ends with its `per`, or whose duration has no
//! unit, is one error too, and there only the reader knows what's meant.

use std::num::IntErrorKind;

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::{SaidUnit, Unit};
use crate::parser::expr::foreign_infix::is_infix_word;
use crate::parser::expr::pratt::is_infix_op;
use crate::parser::{CompletedMarker, Parser};

/// Reads the number at the cursor, with its unit or the rest of its rate.
pub(super) fn parse_number(p: &mut Parser<'_>) -> CompletedMarker {
    if let Some(after_per) = rate_at(p) {
        return parse_rate(p, after_per);
    }
    if let Some(unit) = unit_after_blank(p) {
        return parse_number_apart_from_unit(p, unit);
    }
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::LITERAL_EXPR)
}

/// What stands behind the `per` of a rate.
#[derive(Debug)]
enum AfterPer {
    /// A duration: `1m`.
    Duration,
    /// A duration as it's said, in so many tokens: `minute`, or `10 minutes`. `literal` is the same in
    /// Laros.
    Said { tokens: usize, literal: String },
    /// Something in place of one, in so many tokens, that tells no unit: `1`, or `window`. `like` is a
    /// duration as it may be meant.
    NoUnit { tokens: usize, like: String },
    /// Nothing.
    Nothing,
}

/// What the rate at the cursor's number has behind its `per`, if a rate stands there. `per` is a name
/// anywhere else, so on the line below a whole statement it starts another one (Language specification →
/// Lexical structure → Statements and line breaks).
fn rate_at(p: &mut Parser<'_>) -> Option<AfterPer> {
    if !p.nth_is_contextual_kw(1, "per") {
        return None;
    }
    let over_lines = p.goes_on_over_lines();
    if p.nth_break_before(1) && !over_lines {
        return None;
    }
    if p.nth(2) == SyntaxKind::DURATION_LIT {
        return Some(AfterPer::Duration);
    }
    if p.nth_break_before(1) {
        return None;
    }
    if p.nth_break_before(2) && !over_lines {
        return Some(AfterPer::Nothing);
    }
    let no_unit = |tokens, like: &str| AfterPer::NoUnit {
        tokens,
        like: like.to_owned(),
    };
    Some(match p.nth(2) {
        SyntaxKind::COMMA
        | SyntaxKind::SEMI
        | SyntaxKind::R_PAREN
        | SyntaxKind::R_BRACKET
        | SyntaxKind::R_BRACE
        | SyntaxKind::EOF => AfterPer::Nothing,
        SyntaxKind::NAME if is_infix_word(p, 2) => return None,
        SyntaxKind::NAME => match duration_unit_at(p, 2) {
            Some(unit) => AfterPer::Said {
                tokens: 3,
                literal: unit.literal("1"),
            },
            None => no_unit(3, "1m"),
        },
        SyntaxKind::NUMBER if is_decimal(p.nth_text(2)) => {
            let has_word =
                p.nth(3) == SyntaxKind::NAME && !p.nth_break_before(3) && !is_infix_word(p, 3);
            let tokens = if has_word { 4 } else { 3 };
            match duration_unit_at(p, 3).filter(|_| has_word) {
                Some(unit) => AfterPer::Said {
                    tokens,
                    literal: unit.literal(p.nth_text(2)),
                },
                None => no_unit(tokens, &format!("{}m", p.nth_text(2))),
            }
        }
        SyntaxKind::NUMBER | SyntaxKind::SIZE_LIT | SyntaxKind::PERCENT_LIT => no_unit(3, "1m"),
        _ => return None,
    })
}

/// The unit of a duration that the name at lookahead token `n` stands for.
fn duration_unit_at(p: &mut Parser<'_>, n: usize) -> Option<SaidUnit> {
    SaidUnit::from_word(p.nth_text(n)).filter(|said| matches!(said.unit, Unit::Duration(_)))
}

/// Reads the rate at the cursor's number. One that isn't written as in Laros is an error node, as it's
/// no value.
fn parse_rate(p: &mut Parser<'_>, after_per: AfterPer) -> CompletedMarker {
    let count = Count::of(p.current_text());
    let (tokens, kind) = match after_per {
        AfterPer::Duration => {
            if let Count::Prefixed(decimal) = count {
                let duration = p.nth_range(2);
                let duration = p.quote(duration);
                report_prefixed_count(p, decimal, duration);
            }
            (3, SyntaxKind::RATE_EXPR)
        }
        AfterPer::Said { tokens, literal } => {
            match count {
                Count::Decimal(count) => {
                    let whole = p.current_range().cover(p.nth_range(tokens - 1));
                    let rate = format!("{count} per {literal}");
                    let args = [
                        no_duration(p, whole),
                        write(NoteId::WriteTheWholeRate, &rate),
                    ];
                    p.error_with_fix(Code::S141, whole, args, rate);
                }
                Count::Prefixed(decimal) => {
                    let duration = Arg::Text(enough_to_show(&literal).into());
                    report_prefixed_count(p, decimal, duration);
                }
                Count::Broken => {}
            }
            (tokens, SyntaxKind::ERROR)
        }
        AfterPer::NoUnit { tokens, like } => {
            let whole = p.current_range().cover(p.nth_range(tokens - 1));
            let count = match count {
                Count::Decimal(count) => count.to_owned(),
                Count::Prefixed(decimal) => decimal,
                Count::Broken => "…".to_owned(),
            };
            let rate = format!("{count} per {like}");
            let args = [
                no_duration(p, whole),
                write(NoteId::GiveTheDurationAUnit, &rate),
            ];
            p.error_at(Code::S141, whole, args);
            (tokens, SyntaxKind::ERROR)
        }
        AfterPer::Nothing => (2, SyntaxKind::ERROR),
    };
    let m = p.start();
    for _ in 0..tokens {
        p.bump();
    }
    let rate = m.complete(p, kind);
    if tokens == 2 {
        report_missing_duration(p);
    }
    rate
}

/// What `S141` says of `rate`, which has no duration behind its `per`.
fn no_duration(p: &Parser<'_>, rate: TextRange) -> Arg {
    Arg::Note(NoteId::NoRateWithoutDuration, [p.quote(rate)].into())
}

/// The advice `id`, with the code to write.
fn write(id: NoteId, code: &str) -> Arg {
    Arg::Note(id, [Arg::Text(enough_to_show(code).into())].into())
}

/// Reports that a duration is missing behind the `per` before the cursor: at the token there, or at the
/// line's end.
fn report_missing_duration(p: &mut Parser<'_>) {
    if p.report_stray_close() {
        return;
    }
    let line_end = p
        .last_token_range()
        .filter(|_| p.current_break_before() || p.at(SyntaxKind::EOF))
        .map(|per| TextRange::empty(per.end()));
    let here = line_end.unwrap_or_else(|| p.current_range());
    p.error_missing_duration(here, "per");
}

/// What a rate counts to. It's written in decimal (Language specification → Lexical structure → Literals →
/// Unit literals).
#[derive(Debug)]
enum Count<'t> {
    Decimal(&'t str),
    /// In hex, binary or octal: the same number in decimal.
    Prefixed(String),
    /// Its digits are wrong, and the lexer reported it.
    Broken,
}

impl<'t> Count<'t> {
    fn of(number: &'t str) -> Self {
        let radix = match number.get(..2) {
            Some("0x") => 16,
            Some("0b") => 2,
            Some("0o") => 8,
            _ => return Self::Decimal(number),
        };
        match u128::from_str_radix(&number[2..].replace('_', ""), radix) {
            Ok(value) => Self::Prefixed(value.to_string()),
            Err(error) if *error.kind() == IntErrorKind::PosOverflow => {
                Self::Prefixed("…".to_owned())
            }
            Err(_) => Self::Broken,
        }
    }
}

/// Reports the count at the cursor, which isn't written in `decimal`, with its rate's `duration`.
fn report_prefixed_count(p: &mut Parser<'_>, decimal: String, duration: Arg) {
    let count = p.current_range();
    let args = [
        Arg::Note(NoteId::ARateCountsInDecimal, [p.quote(count)].into()),
        Arg::Note(
            NoteId::WriteTheRate,
            [Arg::Text(decimal.into()), duration].into(),
        ),
    ];
    p.error_at(Code::S141, count, args);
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
    let literal = unit.literal(p.current_text());
    let args = [p.quote(whole), Arg::Text(enough_to_show(&literal).into())];
    p.error_with_fix(Code::S171, whole, args, literal);
    let m = p.start();
    p.bump(); // number
    p.bump(); // unit
    m.complete(p, SyntaxKind::ERROR)
}
