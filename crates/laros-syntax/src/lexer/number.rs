//! Number-like token splitting and unit validation (Language specification → Lexical structure →
//! Literals → Numbers; Language specification → Lexical structure → Literals → Unit literals;
//! Compiler → 10. The front end → The lexers → How one mode is built).

use laros_diagnostics::{
    Diagnostic, Message, NoteId,
    messages::{S010, S011, S012, S048, S049, S050, S051, S052, S053, S054},
};

use crate::SyntaxKind;
use crate::lexer::Src;
use crate::lexer::units::Unit;

/// Result of classifying a `NumberLike` or `DotDigit` raw slice.
pub(crate) struct NumberResult {
    pub(crate) kind: SyntaxKind,
    pub(crate) len: usize,
    pub(crate) error: Option<Diagnostic>,
}

/// Classifies a leading-dot number like `.5` (error `S012`, read as `0.5`).
pub(crate) fn classify_dot_digit(src: Src<'_>, raw: &str, start: usize) -> NumberResult {
    let end = start + raw.len();
    let fixed = Decimal::of(&format!("0{raw}")).written_right();
    let message = S012 {
        found: src.quote(start, end),
        right: fixed,
    };
    NumberResult {
        kind: SyntaxKind::NUMBER,
        len: raw.len(),
        error: Some(src.error(message, start, end)),
    }
}

/// Classifies a `NumberLike` run starting with an ASCII digit (`0..=9`).
///
/// May shorten `len` (for example, `5.max` consumes only `5`, leaving `.max` for
/// the next `lex` call).
pub(crate) fn classify_number(src: Src<'_>, raw: &str, start: usize) -> NumberResult {
    // 1. Cut before `.name` (member access on a number, e.g. `5.max(x)` or `1_000.toString()`).
    let effective = cut_before_member_dot(raw);
    let len = effective.len();
    let number = || src.quote(start, start + len);

    // 2. Check prefixed radices: `0x`, `0b`, `0o` (and uppercase mistakes `0X`, `0B` when >2 chars,
    //    `0O`).
    // Special rule from Language specification → Lexical structure → Literals → Numbers: `0B` alone
    // is a Size literal (zero bytes)!
    if effective == "0B" {
        return NumberResult {
            kind: SyntaxKind::SIZE_LIT,
            len,
            error: None,
        };
    }
    if let Some(res) = check_radix_prefix(src, effective, start) {
        return res;
    }

    // 3. A decimal number, with a unit after it or without one.
    let decimal = Decimal::of(effective);
    let error = |message: Message| number_error(len, src.error(message, start, start + len));
    // What can't follow the number is the one error, and its fix writes the number right too.
    if !decimal.suffix.is_empty() && Unit::from_suffix(decimal.suffix).is_none() {
        return refuse_suffix(src, start, &decimal, len);
    }
    // `5.`
    if let Some("") = decimal.fraction {
        let whole = decimal.whole_written_right();
        let right = format!("{whole}.0` or `{whole}");
        return error(
            S054 {
                found: number(),
                right,
            }
            .into(),
        );
    }
    if decimal.has_bad_underscores() {
        return error(
            S011 {
                found: number(),
                right: decimal.written_right(),
            }
            .into(),
        );
    }
    // `007`, `010` and `00.5`; `0` and `0.5` are valid.
    if decimal.whole.len() > 1 && decimal.whole.starts_with('0') {
        let fixed = decimal.written_right();
        // An octal number has no point, no exponent and no unit, and no 8 or 9.
        let is_octal = fixed != "0" && fixed.bytes().all(|b| matches!(b, b'0'..=b'7' | b'_'));
        let fix = if is_octal {
            NoteId::WriteItOrOctal
        } else {
            NoteId::WriteTheNumber
        };
        let message = S051 {
            found: number(),
            fix: fix.with([fixed]),
        };
        return number_error(len, src.error(message, start, start + len));
    }
    NumberResult {
        kind: Unit::from_suffix(decimal.suffix).map_or(SyntaxKind::NUMBER, Unit::token_kind),
        len,
        error: None,
    }
}

/// The parts of a decimal number as written, whether they're right or not.
struct Decimal<'a> {
    /// The digits and `_`s before the point.
    whole: &'a str,
    /// Those after it, when there's a point.
    fraction: Option<&'a str>,
    /// Its `e`, with the sign after it.
    exponent_mark: &'a str,
    /// The digits and `_`s after that.
    exponent: &'a str,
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
        let exponent = &text[mark_end..exponent_end];
        let has_exponent = mark_end > end && exponent.bytes().any(|b| b.is_ascii_digit());
        let (mark_end, exponent_end) = if has_exponent {
            (mark_end, exponent_end)
        } else {
            (end, end)
        };
        Self {
            whole: &text[..whole_end],
            fraction,
            exponent_mark: &text[end..mark_end],
            exponent: &text[mark_end..exponent_end],
            suffix: &text[exponent_end..],
        }
    }

    fn has_bad_underscores(&self) -> bool {
        [self.whole, self.fraction.unwrap_or_default(), self.exponent]
            .into_iter()
            .any(has_bad_underscores)
    }

    /// The whole part with each `_` between two digits and no leading zero.
    fn whole_written_right(&self) -> String {
        let whole = clean_underscores(self.whole);
        let digits = whole.trim_start_matches(['0', '_']);
        if digits.is_empty() { "0" } else { digits }.to_owned()
    }

    /// The number as it's written right, without what follows it.
    fn number_written_right(&self) -> String {
        let mut out = self.whole_written_right();
        let fraction = clean_underscores(self.fraction.unwrap_or_default());
        if !fraction.is_empty() {
            out.push('.');
            out.push_str(&fraction);
        }
        out.push_str(self.exponent_mark);
        out.push_str(&clean_underscores(self.exponent));
        out
    }

    /// The same, with its unit.
    fn written_right(&self) -> String {
        self.number_written_right() + self.suffix
    }
}

fn cut_before_member_dot(raw: &str) -> &str {
    let bytes = raw.as_bytes();
    let mut dot_count = 0usize;
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'.' {
            let next = bytes.get(idx + 1).copied();
            if let Some(n) = next
                && (n.is_ascii_alphabetic() || n == b'_')
            {
                return &raw[..idx];
            }
            // A second `.` (e.g. `1.2.max` or `1..2`) also cuts at the second dot.
            if dot_count >= 1 {
                return &raw[..idx];
            }
            dot_count += 1;
        }
    }
    raw
}

/// A number token of `len` bytes with its one error: its value is `Unknown`.
fn number_error(len: usize, error: Diagnostic) -> NumberResult {
    NumberResult {
        kind: SyntaxKind::NUMBER,
        len,
        error: Some(error),
    }
}

fn check_radix_prefix(src: Src<'_>, effective: &str, start: usize) -> Option<NumberResult> {
    let bytes = effective.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'0' {
        return None;
    }
    let len = effective.len();
    let end = start + len;
    let number = || src.quote(start, end);
    let error = |message: Message| Some(number_error(len, src.error(message, start, end)));
    let prefix = bytes[1].to_ascii_lowercase();
    if !matches!(prefix, b'x' | b'b' | b'o') {
        return None;
    }
    let base = Base::of(prefix);
    let digits = &effective[2..];
    let bad_digit = digits
        .char_indices()
        .find(|&(_, c)| !(c.is_ascii() && base.takes(c as u8)) && c != '_');
    if let Some((at, c)) = bad_digit {
        let at = start + 2 + at;
        let wrong = src.quote(at, at + c.len_utf8());
        let message = S053 {
            found: number(),
            wrong,
            what: base.a_digit,
            kind: base.a_number,
            digits: base.digits,
        };
        return error(message.into());
    }
    if digits.bytes().all(|b| b == b'_') {
        return error(
            S052 {
                found: number(),
                example: base.example,
            }
            .into(),
        );
    }
    let fixed = format!("0{}{}", char::from(prefix), clean_underscores(digits));
    if bytes[1] != prefix {
        return error(
            S050 {
                found: number(),
                right: fixed,
            }
            .into(),
        );
    }
    if has_bad_underscores(digits) {
        return error(
            S011 {
                found: number(),
                right: fixed,
            }
            .into(),
        );
    }
    Some(NumberResult {
        kind: SyntaxKind::NUMBER,
        len,
        error: None,
    })
}

/// A prefixed number's base: the digits it takes, and how its errors name it (Language
/// specification → Lexical structure → Literals → Numbers).
struct Base {
    takes: fn(u8) -> bool,
    /// "a hex digit".
    a_digit: NoteId,
    /// "a hex" (number).
    a_number: NoteId,
    /// The digits it takes, as the fix lists them.
    digits: NoteId,
    /// A number written in it.
    example: &'static str,
}

impl Base {
    /// The base of the prefix letter `0x`, `0b` or `0o` holds.
    fn of(prefix: u8) -> Self {
        match prefix {
            b'x' => Self {
                takes: |b| b.is_ascii_hexdigit(),
                a_digit: NoteId::AHexDigit,
                a_number: NoteId::AHexNumber,
                digits: NoteId::HexDigits,
                example: "0xFF",
            },
            b'b' => Self {
                takes: |b| b == b'0' || b == b'1',
                a_digit: NoteId::ABinaryDigit,
                a_number: NoteId::ABinaryNumber,
                digits: NoteId::BinaryDigits,
                example: "0b1010",
            },
            _ => Self {
                takes: |b| (b'0'..=b'7').contains(&b),
                a_digit: NoteId::AnOctalDigit,
                a_number: NoteId::AnOctalNumber,
                digits: NoteId::OctalDigits,
                example: "0o17",
            },
        }
    }

    fn takes(&self, digit: u8) -> bool {
        (self.takes)(digit)
    }
}

/// The error for `decimal`, `len` bytes at byte `start`, whose suffix is no unit: a unit in the
/// wrong letter case (`S049`), a word for a duration's unit (`S048`), or a letter or `_` that can't
/// follow a number (`S010`).
fn refuse_suffix(src: Src<'_>, start: usize, decimal: &Decimal<'_>, len: usize) -> NumberResult {
    let (suffix, end) = (decimal.suffix, start + len);
    let written = src.quote(start, end);
    let number = decimal.number_written_right();
    let error = |message: Message| number_error(len, src.error(message, start, end));
    let quoted_suffix = src.quote(end - suffix.len(), end);
    // `10KB` for `10kB`.
    if let Some(unit) = Unit::from_suffix_ignoring_case(suffix) {
        let right = format!("{number}{}", unit.suffix());
        return error(
            S049 {
                found: written,
                unit: quoted_suffix,
                right,
            }
            .into(),
        );
    }
    let duration_unit = match suffix {
        "min" | "mins" => Some("m"),
        "sec" | "secs" => Some("s"),
        "hr" | "hrs" => Some("h"),
        "day" | "days" => Some("d"),
        _ => None,
    };
    if let Some(unit) = duration_unit {
        let right = format!("{number}{unit}");
        return error(
            S048 {
                found: written,
                unit: quoted_suffix,
                right,
            }
            .into(),
        );
    }
    // The `_`s before the word are the word's: `1_x` is `1` and `_x`.
    let last_digit = src.text[start..end - suffix.len()].trim_end_matches('_');
    let word = src.quote(start + last_digit.len(), end);
    error(
        S010 {
            found: written,
            digits: number,
            rest: word,
        }
        .into(),
    )
}

fn has_bad_underscores(part: &str) -> bool {
    part.starts_with('_') || part.ends_with('_') || part.contains("__")
}

/// `digits` with only the `_`s that stand between two of them, one at a time.
fn clean_underscores(digits: &str) -> String {
    let runs: Vec<&str> = digits.split('_').filter(|run| !run.is_empty()).collect();
    runs.join("_")
}
