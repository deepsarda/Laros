//! Number-like token splitting and unit validation (Language specification → Lexical structure →
//! Literals → Numbers; Language specification → Lexical structure → Literals → Unit literals;
//! Compiler → 10. The front end → The lexers → How one mode is built).

use std::ops::Range;

use laros_diagnostics::{
    Diagnostic, Edit, NoteId,
    messages::{S010, S012, S048, S051},
};

use crate::SyntaxKind;
use crate::lexer::Src;
use crate::lexer::units::{Unit, is_css_unit, is_unit_of_others};

/// Result of classifying a `NumberLike` or `DotDigit` raw slice.
pub(crate) struct NumberResult {
    pub(crate) kind: SyntaxKind,
    pub(crate) len: usize,
    pub(crate) error: Option<Diagnostic>,
}

/// Classifies a leading-dot number like `.5` (error `S012`, read as `0.5`). The second point of `1..5` is
/// no number's.
pub(crate) fn classify_dot_digit(src: Src<'_>, raw: &str, start: usize) -> NumberResult {
    if src.text[..start].ends_with('.') {
        return NumberResult {
            kind: SyntaxKind::DOT,
            len: 1,
            error: None,
        };
    }
    let end = start + raw.len();
    let found = src.quote(start, end);
    let error = src.fixable_error(
        S012::NoDigitInFront { found },
        (start, end),
        format!("0{raw}"),
    );
    number_error(raw.len(), error)
}

/// Classifies a `NumberLike` run starting with an ASCII digit (`0..=9`).
///
/// May shorten `len` (for example, `5.max` consumes only `5`, leaving `.max` for
/// the next `lex` call).
pub(crate) fn classify_number(src: Src<'_>, raw: &str, start: usize) -> NumberResult {
    let text = without_member(src, raw, start);
    let len = text.len();
    // `0B` alone is no binary number, but a size: zero bytes.
    let base = Some(text).filter(|&text| text != "0B").and_then(Base::of);
    let (error, unit) = match base {
        Some(base) => (error_of_prefixed(src, text, start, &base), None),
        None => {
            let decimal = Decimal::of(text);
            let error = error_of_decimal(src, start, &decimal);
            (error, Unit::from_suffix(decimal.suffix))
        }
    };
    match error {
        Some(error) => number_error(len, error),
        None => NumberResult {
            kind: unit.map_or(SyntaxKind::NUMBER, Unit::token_kind),
            len,
            error: None,
        },
    }
}

/// The parts of a decimal number as written, whether they're right or not.
struct Decimal<'a> {
    /// All of it.
    text: &'a str,
    /// The digits and `_`s before the point.
    whole: &'a str,
    /// Those after it, when there's a point.
    fraction: Option<&'a str>,
    /// What follows the number: its unit, or what can't be one.
    suffix: &'a str,
}

impl<'a> Decimal<'a> {
    /// The parts of `text`, which starts with a digit.
    fn of(text: &'a str) -> Self {
        let digits_end = |from: usize| {
            let digits = text[from..].bytes();
            from + digits
                .take_while(|b| b.is_ascii_digit() || *b == b'_')
                .count()
        };
        let whole_end = digits_end(0);
        let mut end = whole_end;
        let fraction = text[end..].starts_with('.').then(|| {
            end = digits_end(whole_end + 1);
            &text[whole_end + 1..end]
        });
        // `1e3ms` has an exponent and a unit, and the `e` of `1em` or `1e_` is no exponent's.
        let mark_end = end
            + match text.as_bytes()[end..] {
                [b'e' | b'E', b'+' | b'-', ..] => 2,
                [b'e' | b'E', ..] => 1,
                _ => 0,
            };
        let exponent_end = digits_end(mark_end);
        let exponent = text[mark_end..exponent_end].bytes();
        if mark_end > end && exponent.into_iter().any(|b| b.is_ascii_digit()) {
            end = exponent_end;
        }
        Self {
            text,
            whole: &text[..whole_end],
            fraction,
            suffix: &text[end..],
        }
    }

    /// The number without what follows it.
    fn number(&self) -> &'a str {
        &self.text[..self.text.len() - self.suffix.len()]
    }
}

/// `raw` without a point that isn't the number's own: that of `5.max(x)`, and those of `1..5`.
fn without_member<'a>(src: Src<'_>, raw: &'a str, start: usize) -> &'a str {
    let Some(point) = raw.find('.') else {
        return raw;
    };
    match src.text.as_bytes().get(start + point + 1) {
        Some(b'.' | b'_' | b'a'..=b'z' | b'A'..=b'Z') => &raw[..point],
        _ => raw,
    }
}

/// A number token of `len` bytes with its one error: its value is `Unknown`.
fn number_error(len: usize, error: Diagnostic) -> NumberResult {
    NumberResult {
        kind: SyntaxKind::NUMBER,
        len,
        error: Some(error),
    }
}

/// The error of the `decimal` at byte `start`, if it has one. What can't follow the number comes first.
fn error_of_decimal(src: Src<'_>, start: usize, decimal: &Decimal<'_>) -> Option<Diagnostic> {
    if !decimal.suffix.is_empty() && Unit::from_suffix(decimal.suffix).is_none() {
        return Some(error_of_suffix(src, start, decimal));
    }
    let end = start + decimal.text.len();
    // `5.`
    if decimal.fraction == Some("") {
        let digits = decimal.whole;
        let error = S012::NoDigitAfter { digits };
        return Some(src.fixable_error(error, (start, end), digits));
    }
    if let Some(stray) = stray_underscores(decimal.number(), |b| b.is_ascii_digit()) {
        return Some(underscore_error(src, start, stray));
    }
    // `007`, `010` and `00.5`; `0` and `0.5` are valid.
    if decimal.whole.len() == 1 || !decimal.whole.starts_with('0') {
        return None;
    }
    let digits = decimal.whole.trim_start_matches(['0', '_']);
    let digits = if digits.is_empty() { "0" } else { digits };
    let right = format!("{digits}{}", &decimal.text[decimal.whole.len()..]);
    let found = src.quote(start, end);
    let error = S051 {
        found,
        right: &right,
    };
    let error = src.error(error, start, end);
    // A longer one is likely a phone number or a postcode, which is a text.
    let is_short = decimal.whole.len() <= 4;
    Some(if is_short {
        error.with_edit(Edit::unsafe_replace(src.at(start, end), right))
    } else {
        error
    })
}

/// The error for the letters behind the `decimal` at byte `start`, which make no unit of Laros's.
fn error_of_suffix(src: Src<'_>, start: usize, decimal: &Decimal<'_>) -> Diagnostic {
    let (number, suffix) = (decimal.number(), decimal.suffix);
    let (unit_at, end) = (start + number.len(), start + decimal.text.len());
    let unit = src.quote(unit_at, end);
    // `10KB` for `10kB`.
    if let Some(right) = Unit::from_suffix_ignoring_case(suffix) {
        let right = right.suffix();
        let error = S048::LetterCase { found: unit, right };
        return src.fixable_error(error, (unit_at, end), right);
    }
    if let Some(right) = Unit::of_duration(suffix) {
        return src.fixable_error(S048::Time { unit }, (unit_at, end), right.suffix());
    }
    if Unit::from_word(suffix).is_some() || is_unit_of_others(suffix) {
        return src.error(S048::Other { unit }, unit_at, end);
    }
    let found = src.quote(start, end);
    if is_css_unit(suffix) {
        let error = src.error(S010::CssUnit { found, number }, start, end);
        let text = format!("\"{}\"", decimal.text);
        return error.with_edit(Edit::unsafe_replace(src.at(start, end), text));
    }
    // The `_`s before the word are the word's: `1_x` is `1` and `_x`.
    let digits = number.trim_end_matches('_');
    let rest = &decimal.text[digits.len()..];
    let error = S010::Letters {
        found,
        digits,
        rest,
    };
    src.error(error, start, end)
}

/// The error of the hex, binary or octal number `text` at byte `start`, whose prefix is that of `base`, if it has
/// one.
fn error_of_prefixed(src: Src<'_>, text: &str, start: usize, base: &Base) -> Option<Diagnostic> {
    let (prefix, digits) = text.split_at("0x".len());
    let end = start + text.len();
    let are_digits = digits.bytes().all(|b| (base.takes)(b) || b == b'_');
    if !are_digits || digits.bytes().all(|b| b == b'_') {
        let error = S010::OtherDigits {
            found: src.quote(start, end),
            kind: base.kind,
            digits: base.digits,
            example: base.example,
        };
        return Some(src.error(error, start, end));
    }
    let digits_at = start + prefix.len();
    let right = prefix.to_ascii_lowercase();
    if right != prefix {
        let error = S010::BigPrefix { right: &right };
        return Some(src.fixable_error(error, (start, digits_at), &*right));
    }
    let stray = stray_underscores(digits, base.takes)?;
    Some(underscore_error(src, digits_at, stray))
}

/// Whether a number's `text` has no prefix like `0x`, so it can count units and the runs of a rate.
pub(crate) fn is_decimal(text: &str) -> bool {
    Base::of(text).is_none()
}

/// A prefixed number's base: the digits it takes, and how its errors name it (Language
/// specification → Lexical structure → Literals → Numbers).
struct Base {
    takes: fn(u8) -> bool,
    /// "a hex" (number).
    kind: NoteId,
    digits: NoteId,
    /// A number written in it.
    example: &'static str,
}

impl Base {
    /// The base that the number `text` starts with the prefix of, `0x`, `0b` or `0o`, in either letter case.
    fn of(text: &str) -> Option<Self> {
        Some(match text.as_bytes() {
            [b'0', b'x' | b'X', ..] => Self {
                takes: |b| b.is_ascii_hexdigit(),
                kind: NoteId::AHexNumber,
                digits: NoteId::HexDigits,
                example: "0xFF",
            },
            [b'0', b'b' | b'B', ..] => Self {
                takes: |b| matches!(b, b'0' | b'1'),
                kind: NoteId::ABinaryNumber,
                digits: NoteId::BinaryDigits,
                example: "0b1010",
            },
            [b'0', b'o' | b'O', ..] => Self {
                takes: |b| matches!(b, b'0'..=b'7'),
                kind: NoteId::AnOctalNumber,
                digits: NoteId::OctalDigits,
                example: "0o17",
            },
            _ => return None,
        })
    }
}

/// Where the first `_`s of `number` stand that aren't one between two of the digits it `takes`: all that stand
/// together, but for one with a digit on each side.
fn stray_underscores(number: &str, takes: impl Fn(u8) -> bool) -> Option<Range<usize>> {
    let bytes = number.as_bytes();
    let mut at = 0;
    while let Some(start) = number[at..].find('_').map(|found| at + found) {
        let end = start + bytes[start..].iter().take_while(|&&b| b == b'_').count();
        let is_digit =
            |at: Option<usize>| at.and_then(|at| bytes.get(at)).is_some_and(|&b| takes(b));
        let is_between = is_digit(start.checked_sub(1)) && is_digit(Some(end));
        let stray = start + usize::from(is_between)..end;
        if !stray.is_empty() {
            return Some(stray);
        }
        at = end;
    }
    None
}

/// The error of the [`stray_underscores`] of a number whose text starts at byte `start`.
fn underscore_error(src: Src<'_>, start: usize, stray: Range<usize>) -> Diagnostic {
    let at = (start + stray.start, start + stray.end);
    src.fixable_error(S010::Underscore {}, at, "")
}
