//! A design token's number, `css_number = decimal_lit [ css_unit ]`: a decimal number, as code
//! writes one, and the CSS unit that touches it, letters or `%`.

/// Why a value is no such number, each with the text to write instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Wrong {
    /// A `_` that isn't between two digits: `1__0px`.
    Underscore(String),
    /// `.5rem`.
    NoDigitBeforePoint(String),
    /// `5.`.
    NoDigitAfterPoint(String),
    /// Any other text: `red`, `4 px`, `007px`, `0x1F`.
    NoValue(String),
}

/// Checks `value`, which holds no space at either end.
pub(super) fn check(value: &str) -> Result<(), Wrong> {
    if let Some(spaced) = number_and_unit(value) {
        return Err(Wrong::NoValue(spaced));
    }
    if let Some(number) = hex_binary_or_octal(value) {
        return Err(Wrong::NoValue(number));
    }
    let number = Number::read(value);
    if !number.is_whole() {
        return Err(Wrong::NoValue(as_string(value)));
    }
    let digits_wrong = [
        number.int,
        number.frac.unwrap_or_default(),
        number.exp_digits,
    ]
    .into_iter()
    .any(has_stray_underscore);
    if digits_wrong {
        return Err(Wrong::Underscore(number.written_right()));
    }
    if number.int.is_empty() {
        return Err(Wrong::NoDigitBeforePoint(number.written_right()));
    }
    if number.frac == Some("") {
        return Err(Wrong::NoDigitAfterPoint(number.written_right()));
    }
    if number.int.len() > 1 && number.int.starts_with('0') {
        return Err(Wrong::NoValue(number.written_right()));
    }
    Ok(())
}

/// A value read as a number and its unit.
struct Number<'a> {
    int: &'a str,
    /// What follows the `.`, if there is one.
    frac: Option<&'a str>,
    /// `e`, its sign and its digits.
    exp: &'a str,
    exp_digits: &'a str,
    /// What follows the number.
    unit: &'a str,
}

impl<'a> Number<'a> {
    fn read(value: &'a str) -> Self {
        let (int, rest) = split_digits(value);
        let (frac, rest) = match rest.strip_prefix('.') {
            Some(after) => {
                let (frac, rest) = split_digits(after);
                (Some(frac), rest)
            }
            None => (None, rest),
        };
        let (exp, exp_digits) = exponent(rest);
        Self {
            int,
            frac,
            exp,
            exp_digits,
            unit: &rest[exp.len()..],
        }
    }

    /// Whether the whole value is a number, however its digits are written, and a unit.
    fn is_whole(&self) -> bool {
        let digits = [self.int, self.frac.unwrap_or_default()];
        digits
            .iter()
            .any(|part| part.contains(|c: char| c.is_ascii_digit()))
            && (self.unit == "%" || self.unit.bytes().all(|b| b.is_ascii_alphabetic()))
    }

    /// The number with its digits written as they should be, and its unit.
    fn written_right(&self) -> String {
        let int = digits_written_right(self.int);
        let int = match int.trim_start_matches(['0', '_']) {
            "" => "0",
            trimmed => trimmed,
        };
        let mut out = int.to_owned();
        if let Some(frac) = self.frac {
            let frac = digits_written_right(frac);
            out.push('.');
            out.push_str(if frac.is_empty() { "0" } else { &frac });
        }
        out.push_str(&self.exp[..self.exp.len() - self.exp_digits.len()]);
        out.push_str(&digits_written_right(self.exp_digits));
        out.push_str(self.unit);
        out
    }
}

/// The digits and `_` that start `text`, and the rest.
fn split_digits(text: &str) -> (&str, &str) {
    let end = text
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b'_')
        .count();
    text.split_at(end)
}

/// The exponent that starts `text`, whole and its digits alone: none in `em`, whose `e` starts a
/// unit.
fn exponent(text: &str) -> (&str, &str) {
    let Some(after_e) = text.strip_prefix(['e', 'E']) else {
        return ("", "");
    };
    let after_sign = after_e.strip_prefix(['+', '-']).unwrap_or(after_e);
    let (digits, rest) = split_digits(after_sign);
    if !digits.starts_with(|c: char| c.is_ascii_digit()) {
        return ("", "");
    }
    (&text[..text.len() - rest.len()], digits)
}

fn has_stray_underscore(digits: &str) -> bool {
    digits.starts_with('_') || digits.ends_with('_') || digits.contains("__")
}

/// `digits` with one `_` at most between two of them.
fn digits_written_right(digits: &str) -> String {
    let groups: Vec<&str> = digits.split('_').filter(|part| !part.is_empty()).collect();
    groups.join("_")
}

/// `4px` for `4 px`: a number and one unit CSS has, with spaces between them.
fn number_and_unit(value: &str) -> Option<String> {
    let (number, unit) = value.split_once([' ', '\t'])?;
    let unit = unit.trim_start();
    let is_number = Number::read(number);
    (is_number.is_whole() && is_number.unit.is_empty() && is_css_unit(unit))
        .then(|| is_number.written_right() + unit)
}

/// The units a design token is written with, which tell `4 px` from two CSS values.
fn is_css_unit(unit: &str) -> bool {
    matches!(
        unit,
        "%" | "px"
            | "rem"
            | "em"
            | "ch"
            | "ex"
            | "lh"
            | "rlh"
            | "cap"
            | "ic"
            | "vw"
            | "vh"
            | "vi"
            | "vb"
            | "vmin"
            | "vmax"
            | "svw"
            | "svh"
            | "lvw"
            | "lvh"
            | "dvw"
            | "dvh"
            | "cqw"
            | "cqh"
            | "cqi"
            | "cqb"
            | "cqmin"
            | "cqmax"
            | "cm"
            | "mm"
            | "in"
            | "pt"
            | "pc"
            | "fr"
            | "deg"
            | "rad"
            | "grad"
            | "turn"
            | "s"
            | "ms"
    )
}

/// The decimal number a `0x1F`, a `0b1` or a `0o7` is, when that's what `value` is.
fn hex_binary_or_octal(value: &str) -> Option<String> {
    let (radix, digits) = if let Some(digits) = value.strip_prefix("0x") {
        (16, digits)
    } else if let Some(digits) = value.strip_prefix("0b") {
        (2, digits)
    } else {
        (8, value.strip_prefix("0o")?)
    };
    let digits = digits.replace('_', "");
    u64::from_str_radix(&digits, radix)
        .ok()
        .map(|number| number.to_string())
}

/// `value` as a string literal, each `(` of it closed.
pub(super) fn as_string(value: &str) -> String {
    let unclosed = value
        .matches('(')
        .count()
        .saturating_sub(value.matches(')').count());
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if matches!(c, '"' | '\\') || (c == '$' && chars.peek() == Some(&'{')) {
            out.push('\\');
        }
        out.push(c);
    }
    out.push_str(&")".repeat(unclosed));
    out.push('"');
    out
}
