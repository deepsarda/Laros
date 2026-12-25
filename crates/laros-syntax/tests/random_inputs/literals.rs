//! Whether a literal's own text fits its grammar, written from the spec alone (Language
//! specification → Lexical structure → Literals): a token of the right kind with the wrong text
//! in it is a mistake the shape of the tree doesn't show.

use laros_syntax::SyntaxKind as K;

const DURATION_UNITS: &[&str] = &["ms", "s", "m", "h", "d"];
const SIZE_UNITS: &[&str] = &["B", "kB", "MB", "GB"];
const PERCENT_UNITS: &[&str] = &["pct"];

/// Whether `text` is what a token of `kind` may hold; true of every kind that isn't a number's,
/// an escape's or a sign's. A value has one sign, `@{`, in every text (Markup → Modes → Back to code
/// with @).
pub(crate) fn is_well_formed(kind: K, text: &str) -> bool {
    if kind == K::NUMBER {
        is_number(text)
    } else if kind == K::DURATION_LIT {
        is_decimal_with(text, DURATION_UNITS)
    } else if kind == K::SIZE_LIT {
        is_decimal_with(text, SIZE_UNITS)
    } else if kind == K::PERCENT_LIT {
        is_decimal_with(text, PERCENT_UNITS)
    } else if kind == K::STRING_ESCAPE {
        is_escape(text)
    } else if kind == K::AT_BRACE {
        text == "@{"
    } else {
        true
    }
}

/// `number_lit`, without the leading zeros its rule 4 refuses.
fn is_number(text: &str) -> bool {
    for (prefix, radix) in [("0x", 16), ("0b", 2), ("0o", 8)] {
        if let Some(digits) = text.strip_prefix(prefix) {
            return are_digits(digits, radix);
        }
    }
    is_decimal(text)
}

/// `decimal_lit`: digits, a fraction and an exponent.
fn is_decimal(text: &str) -> bool {
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (text, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (mantissa, None),
    };
    let exponent = exponent.map(|digits| digits.strip_prefix(['+', '-']).unwrap_or(digits));
    are_digits(whole, 10)
        && (whole == "0" || !whole.starts_with('0'))
        && fraction.is_none_or(|digits| are_digits(digits, 10))
        && exponent.is_none_or(|digits| are_digits(digits, 10))
}

fn is_decimal_with(text: &str, units: &[&str]) -> bool {
    units
        .iter()
        .any(|unit| text.strip_suffix(unit).is_some_and(is_decimal))
}

/// Digits, with one `_` at most between two of them.
fn are_digits(text: &str, radix: u32) -> bool {
    text.split('_')
        .all(|run| !run.is_empty() && run.chars().all(|c| c.is_digit(radix)))
}

/// `escape`, whose code point is a character's, written with 1 to 6 digits (rule 4).
fn is_escape(text: &str) -> bool {
    let Some(name) = text.strip_prefix('\\') else {
        return false;
    };
    if let Some(code_point) = name.strip_prefix("u{") {
        return code_point.strip_suffix('}').is_some_and(|digits| {
            (1..=6).contains(&digits.len())
                && digits.chars().all(|c| c.is_ascii_hexdigit())
                && u32::from_str_radix(digits, 16).is_ok_and(|n| char::from_u32(n).is_some())
        });
    }
    matches!(name, "\\" | "\"" | "@" | "{" | "}" | "n" | "r" | "t" | "0")
}

/// The spec's own examples of each literal, right and wrong.
#[test]
fn the_specs_example_literals_are_told_apart() {
    let right = [
        (
            K::NUMBER,
            "42 3.14 1_000_000 1.5e3 0xFF 0b1010 0o17 0 0.5 10 0o10",
        ),
        (K::DURATION_LIT, "500ms 30s 5m 24h 7d 1.5e3ms"),
        (K::SIZE_LIT, "512B 2kB 150kB 0B"),
        (K::PERCENT_LIT, "40pct 12.5pct"),
        (
            K::STRING_ESCAPE,
            "\\\\ \\\" \\@ \\{ \\} \\n \\r \\t \\0 \\u{1F600} \\u{10FFFF}",
        ),
        (K::AT_BRACE, "@{"),
    ];
    let wrong = [
        (
            K::NUMBER,
            "1__000 _1 1_ .5 5. 007 010 3x 0b12 0XFF 5min 10KB 1e 1._5",
        ),
        (K::DURATION_LIT, "5min 05m 5"),
        (K::SIZE_LIT, "10KB 10kb"),
        (K::PERCENT_LIT, "40% pct"),
        (
            K::STRING_ESCAPE,
            "\\q \\$ \\ \\x41 \\u{} \\u{D800} \\u{110000} \\u{0000041} \\u{41 \\u41",
        ),
        (K::AT_BRACE, "${"),
    ];
    for (kind, texts) in right {
        for text in texts.split(' ') {
            assert!(is_well_formed(kind, text), "{text} is a {kind:?}");
        }
    }
    for (kind, texts) in wrong {
        for text in texts.split(' ') {
            assert!(!is_well_formed(kind, text), "{text} is no {kind:?}");
        }
    }
}
