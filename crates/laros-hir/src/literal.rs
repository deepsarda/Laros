//! Literal values in HIR, number decoding, the line breaks of a text, and markup whitespace
//! normalization. A literal's kind and unit, and a string's value, are read by the syntax tree's
//! typed views (`laros_syntax::ast::{LiteralToken, StringExpr::value}`), with the lexer's one unit
//! table.

use std::borrow::Cow;
use std::fmt;
use std::time::Duration;

use laros_syntax::lexer::Unit;
pub use laros_syntax::lexer::{DurationUnit, SizeUnit};

/// A number literal's value, as HIR holds it: an `f64`, or unknown for one the lexer refused
/// (`007`, `3x`, `5min`), whose error says what's wrong with it and which stands for no number
/// (Compiler → 10. The front end → The lexers → Errors the lexer finds). It's kept as bits, with
/// one pattern for each zero and `NaN`, so a [`Literal`] is `Eq` and `Hash`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumberBits(Option<u64>);

impl NumberBits {
    /// The value of a literal that stands for no number.
    pub const UNKNOWN: Self = Self(None);

    /// Creates a [`NumberBits`] from an `f64`, canonicalizing `-0.0` to `+0.0` and NaN to a single
    /// bit pattern.
    #[must_use]
    pub fn from_f64(value: f64) -> Self {
        let canonical = if value == 0.0 {
            0.0_f64.to_bits()
        } else if value.is_nan() {
            f64::NAN.to_bits()
        } else {
            value.to_bits()
        };
        Self(Some(canonical))
    }

    /// The value, or `None` when it isn't known: what reads it says what an unknown number does.
    #[must_use]
    pub fn to_f64(self) -> Option<f64> {
        self.0.map(f64::from_bits)
    }

    /// The value with `-` before it. An unknown value stays unknown.
    #[must_use]
    pub(crate) fn negated(self) -> Self {
        self.to_f64()
            .map_or(Self::UNKNOWN, |value| Self::from_f64(-value))
    }
}

impl fmt::Debug for NumberBits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.to_f64() {
            Some(value) => write!(f, "{value}"),
            None => f.write_str("Unknown"),
        }
    }
}

pub(crate) const fn milliseconds(unit: DurationUnit) -> f64 {
    match unit {
        DurationUnit::Ms => 1.0,
        DurationUnit::S => 1000.0,
        DurationUnit::M => 60_000.0,
        DurationUnit::H => 3_600_000.0,
        DurationUnit::D => 86_400_000.0,
    }
}

/// Decoded literal value stored in HIR (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Literal {
    Number(NumberBits),
    Bool(bool),
    String(String),
    Duration {
        value: NumberBits,
        unit: DurationUnit,
    },
    Size {
        value: NumberBits,
        unit: SizeUnit,
    },
    Percent(NumberBits),
    Rate {
        count: NumberBits,
        per: NumberBits,
        unit: DurationUnit,
    },
}

impl Literal {
    /// The time that `10m` stands for. `None` for a literal of another kind, and one whose number has an error.
    #[must_use]
    pub fn duration(&self) -> Option<Duration> {
        let Self::Duration { value, unit } = self else {
            return None;
        };
        Duration::try_from_secs_f64(value.to_f64()? * milliseconds(*unit) / 1000.0).ok()
    }

    /// `value` of `unit`.
    pub(crate) const fn with_unit(value: NumberBits, unit: Unit) -> Self {
        match unit {
            Unit::Duration(unit) => Self::Duration { value, unit },
            Unit::Size(unit) => Self::Size { value, unit },
            Unit::Percent => Self::Percent(value),
        }
    }

    /// The value of a text that writes one with its unit, just as code does without the quotes: `30s`, `5MB`,
    /// `12.5pct`.
    #[must_use]
    pub fn from_text_with_unit(text: &str) -> Option<Self> {
        let (number, unit) = Unit::split(text)?;
        let is_digits = |it: &str| !it.is_empty() && it.bytes().all(|b| b.is_ascii_digit());
        let is_decimal = number.split(['.', '_']).all(is_digits);
        let value = decode_number_token(number);
        (is_decimal && value.to_f64().is_some()).then(|| Self::with_unit(value, unit))
    }
}

/// The value of a number literal's digits: decimal, or hex, binary or octal after its lowercase
/// prefix, each `_` left out, as the nearest `f64` (Language specification → Lexical structure →
/// Literals → Numbers). A number the lexer refused has a value only where its mistake leaves one
/// to read: a misplaced `_` (`1__000`), or a digit missing beside its point (`.5`, `5.`).
#[must_use]
pub(crate) fn decode_number_token(raw: &str) -> NumberBits {
    let digits: String = raw.chars().filter(|&c| c != '_').collect();
    let prefixed = [("0x", 4), ("0b", 1), ("0o", 3)]
        .into_iter()
        .find_map(|(prefix, bits)| Some((digits.strip_prefix(prefix)?, bits)));
    let value = match prefixed {
        Some((digits, bits_per_digit)) => prefixed_value(digits, bits_per_digit),
        None => decimal_value(&digits),
    };
    value.map_or(NumberBits::UNKNOWN, NumberBits::from_f64)
}

/// The nearest `f64` to a decimal number. `None` when the text isn't one: it has a leading zero
/// (`007`), or runs into a name (`3x`, `5min`, `0XFF`).
fn decimal_value(text: &str) -> Option<f64> {
    if matches!(text.as_bytes(), [b'0', b'0'..=b'9', ..]) {
        return None;
    }
    // Rust's parser also reads a sign, `inf` and `nan`, which start no number of Laros.
    if !text.starts_with(|c: char| c == '.' || c.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// The nearest `f64`, ties to even, to the whole number `digits` writes in a base whose digits
/// are `bits_per_digit` bits each, however many digits there are. `None` when there's no digit,
/// or one the base doesn't have (`0b12`).
fn prefixed_value(digits: &str, bits_per_digit: u32) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    // The number's first bits, as many as fit, and how many bits follow them. Once some do, the
    // first bits fill all but at most 3 of the 64, so an `f64`'s 53 round off more than one of
    // them: a 1 anywhere in what follows counts as a 1 in the last, and rounds the same.
    let mut first_bits: u64 = 0;
    let mut bits_after: u64 = 0;
    for c in digits.chars() {
        let digit = u64::from(c.to_digit(1 << bits_per_digit)?);
        if first_bits.leading_zeros() >= bits_per_digit {
            first_bits = (first_bits << bits_per_digit) | digit;
        } else {
            first_bits |= u64::from(digit != 0);
            bits_after += u64::from(bits_per_digit);
        }
    }
    // 2 to the `bits_after`, by its exponent. Past the largest one, so is the number.
    let scale = match bits_after {
        0..=1023 => f64::from_bits((1023 + bits_after) << 52),
        _ => f64::INFINITY,
    };
    Some(first_bits as f64 * scale)
}

/// The text `written` of a file, each line break in it as `\n`: "line endings may be `\n` or
/// `\r\n`, and mean the same" wherever one is part of a text (Language specification → Lexical
/// structure → Source text). A `\r` with no `\n` after it is a character of the text. For a piece of
/// the file, once: the text this gives may hold such a `\r` before a `\n`.
pub(crate) fn with_line_feeds(written: &str) -> Cow<'_, str> {
    if written.contains("\r\n") {
        Cow::Owned(written.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(written)
    }
}

/// Normalizes a single markup text run according to Laros's 4 whitespace rules
/// (Language specification → Markup → Text → Whitespace in text):
/// - Inside `<pre>` or `<textarea>` (`preserve_ws == true`): text is kept verbatim,
///   except one leading line break immediately after the opening tag is stripped.
/// - Otherwise:
///   - A leading whitespace run at the start of element content (`at_start`) is stripped if it
///     contains a line break, or collapsed to `" "` if not.
///   - A trailing whitespace run at the end of element content (`at_end`) is stripped if it
///     contains a line break, or collapsed to `" "` if not.
///   - Every internal whitespace run becomes a single `" "`.
/// - Returns `None` if the normalized text is empty.
///
/// White space is spaces, tabs and line breaks. Each line break in `raw` is a `\n`, whatever line
/// endings the file uses, so a `\r` is a character of the text.
#[must_use]
pub fn normalize_markup_text(
    raw: &str,
    at_start: bool,
    at_end: bool,
    preserve_ws: bool,
) -> Option<String> {
    if preserve_ws {
        let first_break = if at_start {
            raw.strip_prefix('\n')
        } else {
            None
        };
        let kept = first_break.unwrap_or(raw);
        return (!kept.is_empty()).then(|| kept.to_owned());
    }

    let is_white_space = |c: char| matches!(c, ' ' | '\t' | '\n');
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while !rest.is_empty() {
        let after_run = rest.trim_start_matches(is_white_space);
        let run = &rest[..rest.len() - after_run.len()];
        if run.is_empty() {
            let text_len = rest.find(is_white_space).unwrap_or(rest.len());
            out.push_str(&rest[..text_len]);
            rest = &rest[text_len..];
            continue;
        }
        // A run at the start or the end of an element's content that holds a line break is
        // indentation, and becomes nothing; every other run becomes one space.
        let at_content_edge =
            (at_start && rest.len() == raw.len()) || (at_end && after_run.is_empty());
        if !(at_content_edge && run.contains('\n')) {
            out.push(' ');
        }
        rest = after_run;
    }

    (!out.is_empty()).then_some(out)
}
