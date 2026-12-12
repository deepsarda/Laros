//! Number-like token splitting and unit validation (`docs/design.md:7525-7583, 7715-7735, 28266`).

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::{LexError, range_usize};

/// Result of classifying a `NumberLike` or `DotDigit` raw slice.
pub(crate) struct NumberResult {
    pub(crate) kind: SyntaxKind,
    pub(crate) len: usize,
    pub(crate) error: Option<LexError>,
}

/// Classifies a leading-dot number like `.5` (error `S012`, read as `0.5`).
pub(crate) fn classify_dot_digit(raw: &str, start: usize) -> NumberResult {
    let suggested = format!("0{raw}");
    NumberResult {
        kind: SyntaxKind::NUMBER,
        len: raw.len(),
        error: Some(LexError {
            code: Code::S012,
            range: range_usize(start, start + raw.len()),
            args: Box::new([
                Arg::Text(raw.into()),
                Arg::Text("before".into()),
                Arg::Text(suggested.into()),
            ]),
            safe_replacement: None,
        }),
    }
}

/// Classifies a `NumberLike` run starting with an ASCII digit (`0..=9`).
///
/// May shorten `len` (for example, `5.max` consumes only `5`, leaving `.max` for
/// the next `lex` call).
pub(crate) fn classify_number(raw: &str, start: usize) -> NumberResult {
    // 1. Cut before `.name` (member access on a number, e.g. `5.max(x)` or `1_000.toString()`).
    let effective = cut_before_member_dot(raw);
    let len = effective.len();

    // 2. Check prefixed radices: `0x`, `0b`, `0o` (and uppercase mistakes `0X`, `0B` when >2 chars, `0O`).
    // Special rule from docs/design.md:7541: `0B` alone is a Size literal (zero bytes)!
    if effective == "0B" {
        return NumberResult {
            kind: SyntaxKind::SIZE_LIT,
            len,
            error: None,
        };
    }
    if let Some(res) = check_radix_prefix(effective, start) {
        return res;
    }

    // 3. Parse decimal structure: digits [ "." digits ] [ exponent ] [ trailing suffix ].
    let bytes = effective.as_bytes();
    let mut i = 0usize;

    // Integer part (digits and underscores).
    let int_start = i;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        i += 1;
    }
    let int_part = &effective[int_start..i];

    // Optional fractional part.
    let mut frac_part: Option<&str> = None;
    let mut trailing_dot = false;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let frac_start = i;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            i += 1;
        }
        let frac = &effective[frac_start..i];
        if frac.is_empty() {
            trailing_dot = true;
        } else {
            frac_part = Some(frac);
        }
    }

    // Optional exponent (`e` / `E` followed by optional `+`/`-` and digits).
    // Note: distinguish `1e3ms` (exponent + unit) from `1em` (unit, not exponent).
    let mut exp_part: Option<&str> = None;
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_digits_start = j;
        while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'_') {
            j += 1;
        }
        if j > exp_digits_start {
            exp_part = Some(&effective[exp_digits_start..j]);
            i = j;
        }
    }

    let suffix = &effective[i..];

    // Validate trailing decimal point (e.g. `5.`).
    if trailing_dot {
        let fixed = format!("{int_part}.0");
        return NumberResult {
            kind: SyntaxKind::NUMBER,
            len,
            error: Some(LexError {
                code: Code::S012,
                range: range_usize(start, start + len),
                args: Box::new([
                    Arg::Text(effective.into()),
                    Arg::Text("after".into()),
                    Arg::Text(fixed.into()),
                ]),
                safe_replacement: None,
            }),
        };
    }

    // Validate underscore placement in int, frac, exp parts.
    if has_bad_underscores(int_part)
        || frac_part.is_some_and(has_bad_underscores)
        || exp_part.is_some_and(has_bad_underscores)
    {
        let fixed = clean_underscores(effective);
        return NumberResult {
            kind: SyntaxKind::NUMBER,
            len,
            error: Some(LexError {
                code: Code::S011,
                range: range_usize(start, start + len),
                args: Box::new([Arg::Text(effective.into()), Arg::Text(fixed.into())]),
                safe_replacement: None,
            }),
        };
    }

    // Validate leading zeros (`007`, `010`, `00.5`; `0` and `0.5` are valid).
    if int_part.len() > 1 && int_part.starts_with('0') {
        let trimmed = int_part.trim_start_matches(['0', '_']);
        let clean = if trimmed.is_empty() { "0" } else { trimmed };
        let msg = format!("`{effective}` has a leading zero, which older JavaScript read as octal");
        let fix = format!("Write `{clean}`, or `0o{clean}` for an octal number.");
        return NumberResult {
            kind: SyntaxKind::NUMBER,
            len,
            error: Some(LexError {
                code: Code::S010,
                range: range_usize(start, start + len),
                args: Box::new([Arg::Text(msg.into()), Arg::Text(fix.into())]),
                safe_replacement: None,
            }),
        };
    }

    // Validate optional unit suffix.
    if suffix.is_empty() {
        return NumberResult {
            kind: SyntaxKind::NUMBER,
            len,
            error: None,
        };
    }

    classify_unit_suffix(effective, &effective[..i], suffix, start, len)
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

fn check_radix_prefix(effective: &str, start: usize) -> Option<NumberResult> {
    let bytes = effective.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'0' {
        return None;
    }
    let len = effective.len();
    match bytes[1] {
        b'X' | b'B' | b'O' => {
            let lower = bytes[1].to_ascii_lowercase() as char;
            let fixed = format!("0{lower}{}", &effective[2..]);
            Some(NumberResult {
                kind: SyntaxKind::NUMBER,
                len,
                error: Some(LexError {
                    code: Code::S010,
                    range: range_usize(start, start + len),
                    args: Box::new([
                        Arg::Text(
                            format!("`{effective}` isn't a number: the prefix is lowercase").into(),
                        ),
                        Arg::Text(format!("Write `{fixed}`.").into()),
                    ]),
                    safe_replacement: None,
                }),
            })
        }
        b'x' | b'b' | b'o' => {
            let digits = &effective[2..];
            let valid_digit: fn(u8) -> bool = match bytes[1] {
                b'x' => |b| b.is_ascii_hexdigit(),
                b'b' => |b| b == b'0' || b == b'1',
                _ => |b| (b'0'..=b'7').contains(&b),
            };
            if digits.is_empty() || !digits.bytes().all(|b| valid_digit(b) || b == b'_') {
                return Some(NumberResult {
                    kind: SyntaxKind::NUMBER,
                    len,
                    error: Some(LexError {
                        code: Code::S010,
                        range: range_usize(start, start + len),
                        args: Box::new([
                            Arg::Text(format!("`{effective}` isn't a valid number literal").into()),
                            Arg::Text("Check the base prefix and digits (prefixed numbers take no unit suffix).".into()),
                        ]),
                        safe_replacement: None,
                    }),
                });
            }
            if has_bad_underscores(digits) {
                let fixed = clean_underscores(effective);
                return Some(NumberResult {
                    kind: SyntaxKind::NUMBER,
                    len,
                    error: Some(LexError {
                        code: Code::S011,
                        range: range_usize(start, start + len),
                        args: Box::new([Arg::Text(effective.into()), Arg::Text(fixed.into())]),
                        safe_replacement: None,
                    }),
                });
            }
            Some(NumberResult {
                kind: SyntaxKind::NUMBER,
                len,
                error: None,
            })
        }
        _ => None,
    }
}

fn classify_unit_suffix(
    effective: &str,
    num_part: &str,
    suffix: &str,
    start: usize,
    len: usize,
) -> NumberResult {
    match suffix {
        "ms" | "s" | "m" | "h" | "d" => NumberResult {
            kind: SyntaxKind::DURATION_LIT,
            len,
            error: None,
        },
        "B" | "kB" | "MB" | "GB" => NumberResult {
            kind: SyntaxKind::SIZE_LIT,
            len,
            error: None,
        },
        "pct" => NumberResult {
            kind: SyntaxKind::PERCENT_LIT,
            len,
            error: None,
        },
        // Case-mismatched valid units (e.g. `10KB` -> `10kB`).
        "MS" | "Ms" | "S" | "M" | "H" | "D" | "b" | "KB" | "kb" | "Kb" | "mb" | "Mb" | "mB"
        | "gb" | "Gb" | "gB" | "PCT" | "Pct" => {
            let suggested_unit = match suffix.to_ascii_lowercase().as_str() {
                "ms" => "ms",
                "s" => "s",
                "m" => "m",
                "h" => "h",
                "d" => "d",
                "b" => "B",
                "kb" => "kB",
                "mb" => "MB",
                "gb" => "GB",
                _ => "pct",
            };
            let msg = format!(
                "`{effective}` isn't a number. Units are case-sensitive, and `{suffix}` isn't one"
            );
            let fix = format!("Write `{num_part}{suggested_unit}`.");
            NumberResult {
                kind: SyntaxKind::NUMBER,
                len,
                error: Some(LexError {
                    code: Code::S010,
                    range: range_usize(start, start + len),
                    args: Box::new([Arg::Text(msg.into()), Arg::Text(fix.into())]),
                    safe_replacement: None,
                }),
            }
        }
        // Common duration unit aliases (`5min`, `3sec`, `2hr`, `1day`).
        "min" | "mins" | "sec" | "secs" | "hr" | "hrs" | "day" | "days" => {
            let suggested_unit = if suffix.starts_with("min") {
                "m"
            } else if suffix.starts_with("sec") {
                "s"
            } else if suffix.starts_with("hr") {
                "h"
            } else {
                "d"
            };
            let msg = format!("`{effective}` isn't a number. `{suffix}` isn't a unit");
            let fix = format!(
                "A duration ends in `ms`, `s`, `m`, `h` or `d`. Write `{num_part}{suggested_unit}`."
            );
            NumberResult {
                kind: SyntaxKind::NUMBER,
                len,
                error: Some(LexError {
                    code: Code::S010,
                    range: range_usize(start, start + len),
                    args: Box::new([Arg::Text(msg.into()), Arg::Text(fix.into())]),
                    safe_replacement: None,
                }),
            }
        }
        _ => {
            let msg = format!(
                "`{effective}` isn't a number: a letter or `_` can't follow its last digit"
            );
            let fix =
                format!("Put a space or an operator between them, like `{num_part} * {suffix}`.");
            NumberResult {
                kind: SyntaxKind::NUMBER,
                len,
                error: Some(LexError {
                    code: Code::S010,
                    range: range_usize(start, start + len),
                    args: Box::new([Arg::Text(msg.into()), Arg::Text(fix.into())]),
                    safe_replacement: None,
                }),
            }
        }
    }
}

fn has_bad_underscores(part: &str) -> bool {
    part.starts_with('_') || part.ends_with('_') || part.contains("__")
}

fn clean_underscores(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_underscore = false;
    for ch in raw.chars() {
        if ch == '_' {
            if !prev_underscore && !out.is_empty() {
                out.push('_');
            }
            prev_underscore = true;
        } else {
            out.push(ch);
            prev_underscore = false;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}
