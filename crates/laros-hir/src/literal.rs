//! Literal value decoding, multi-line `"""` string dedent (`S030`), and markup
//! whitespace normalization (`docs/design.md:7523-7730, 10949-10980`).

use std::fmt;
use std::hash::{Hash, Hasher};

/// Deterministic, total-equality wrapper around an `f64` number literal value
/// so HIR `Literal` derives `Eq` and `Hash` cleanly for Salsa backdating.
#[derive(Clone, Copy)]
pub struct NumberBits(u64);

impl NumberBits {
    /// Creates a [`NumberBits`] from an `f64`, canonicalizing `-0.0` to `+0.0` and NaN to a single bit pattern.
    #[must_use]
    pub fn from_f64(value: f64) -> Self {
        let canonical = if value == 0.0 {
            0.0_f64.to_bits()
        } else if value.is_nan() {
            f64::NAN.to_bits()
        } else {
            value.to_bits()
        };
        Self(canonical)
    }

    /// Returns the underlying `f64`.
    #[must_use]
    pub fn to_f64(self) -> f64 {
        f64::from_bits(self.0)
    }
}

impl PartialEq for NumberBits {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for NumberBits {}

impl Hash for NumberBits {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl fmt::Debug for NumberBits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_f64())
    }
}

/// Duration literal unit (`docs/design.md:7719`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DurationUnit {
    Ms,
    S,
    M,
    H,
    D,
}

/// Size literal unit (`docs/design.md:7720`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SizeUnit {
    B,
    KB,
    MB,
    GB,
}

/// Decoded literal value stored in HIR (`docs/design.md:28821, 28848`).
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

/// Decodes a `NUMBER` token text (decimal, hex, binary, octal, with `_` separators).
#[must_use]
pub fn decode_number_token(raw: &str) -> NumberBits {
    let cleaned: String = raw.chars().filter(|&c| c != '_').collect();
    if let Some(hex) = cleaned.strip_prefix("0x") {
        let v = u64::from_str_radix(hex, 16)
            .map(|n| n as f64)
            .unwrap_or(0.0);
        return NumberBits::from_f64(v);
    }
    if let Some(bin) = cleaned.strip_prefix("0b") {
        let v = u64::from_str_radix(bin, 2).map(|n| n as f64).unwrap_or(0.0);
        return NumberBits::from_f64(v);
    }
    if let Some(oct) = cleaned.strip_prefix("0o") {
        let v = u64::from_str_radix(oct, 8).map(|n| n as f64).unwrap_or(0.0);
        return NumberBits::from_f64(v);
    }
    let v = cleaned.parse::<f64>().unwrap_or(0.0);
    NumberBits::from_f64(v)
}

/// Decodes a `DURATION_LIT` token text (e.g., `500ms`, `30s`, `5m`, `24h`, `7d`).
#[must_use]
pub fn decode_duration_token(raw: &str) -> (NumberBits, DurationUnit) {
    let (num_str, unit) = if let Some(n) = raw.strip_suffix("ms") {
        (n, DurationUnit::Ms)
    } else if let Some(n) = raw.strip_suffix('s') {
        (n, DurationUnit::S)
    } else if let Some(n) = raw.strip_suffix('m') {
        (n, DurationUnit::M)
    } else if let Some(n) = raw.strip_suffix('h') {
        (n, DurationUnit::H)
    } else if let Some(n) = raw.strip_suffix('d') {
        (n, DurationUnit::D)
    } else {
        (raw, DurationUnit::Ms)
    };
    (decode_number_token(num_str), unit)
}

/// Decodes a `SIZE_LIT` token text (e.g., `512B`, `2kB`, `150MB`, `1GB`).
#[must_use]
pub fn decode_size_token(raw: &str) -> (NumberBits, SizeUnit) {
    let (num_str, unit) = if let Some(n) = raw.strip_suffix("kB") {
        (n, SizeUnit::KB)
    } else if let Some(n) = raw.strip_suffix("MB") {
        (n, SizeUnit::MB)
    } else if let Some(n) = raw.strip_suffix("GB") {
        (n, SizeUnit::GB)
    } else if let Some(n) = raw.strip_suffix('B') {
        (n, SizeUnit::B)
    } else {
        (raw, SizeUnit::B)
    };
    (decode_number_token(num_str), unit)
}

/// Decodes a `PERCENT_LIT` token text (e.g., `40pct`, `12.5pct`).
#[must_use]
pub fn decode_percent_token(raw: &str) -> NumberBits {
    let num_str = raw
        .strip_suffix("pct")
        .or_else(|| raw.strip_suffix('%'))
        .unwrap_or(raw);
    decode_number_token(num_str)
}

/// Decodes one `STRING_ESCAPE` token text (`\\`, `\"`, `\$`, `\n`, `\r`, `\t`, `\0`, `\u{...}`).
#[must_use]
pub fn decode_escape(raw: &str) -> String {
    match raw {
        r"\\" => String::from("\\"),
        r#"\""# => String::from("\""),
        r"\$" => String::from("$"),
        r"\n" => String::from("\n"),
        r"\r" => String::from("\r"),
        r"\t" => String::from("\t"),
        r"\0" => String::from("\0"),
        other => {
            if let Some(hex) = other.strip_prefix(r"\u{").and_then(|s| s.strip_suffix('}'))
                && (1..=6).contains(&hex.len())
                && let Ok(code) = u32::from_str_radix(hex, 16)
                && let Some(ch) = char::from_u32(code)
            {
                return ch.to_string();
            }
            // Invalid escape was already diagnosed by the lexer (`S008`/`S009`); preserve raw text.
            other.to_owned()
        }
    }
}

/// One raw piece of a string before multi-line dedenting.
///
/// Escapes are kept separate from raw text during multi-line dedenting so
/// `\n`, `\r`, and `\t` escapes never split lines or affect shared indentation
/// (`docs/design.md:7635-7676`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawStrPart<E> {
    Text(String),
    Escape(String),
    Expr(E),
}

/// Error produced when validating/dedenting a multi-line `"""` string (`S030`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MultilineStringError {
    pub message: String,
    pub fix: String,
}

/// Applies all 6 Laros multi-line `"""` string rules (`docs/design.md:7635-7676`):
/// 1. Opening `"""` ends its line (only spaces/tabs may follow before the first newline).
/// 2. Closing `"""` starts its line (only spaces/tabs may precede it) and counts toward shared indent.
/// 3. Lines containing only spaces/tabs are blank: ignored for shared indent, emitted as empty lines.
/// 4. Indentation is compared character by character; mixing tabs and spaces in shared prefix is `S030`.
/// 5. Line break before closing `"""` is dropped; all other line breaks normalize to `\n`.
/// 6. Trailing spaces/tabs on non-blank lines are preserved.
pub fn dedent_multiline_parts<E>(
    parts: Vec<RawStrPart<E>>,
) -> (Vec<RawStrPart<E>>, Vec<MultilineStringError>) {
    let mut errors = Vec::new();

    // Split into logical lines, normalizing `\r\n` and `\r` to `\n`.
    // Each logical line is a sequence of `RawStrPart<E>` with no `\n` inside `Text`.
    let mut lines: Vec<Vec<RawStrPart<E>>> = vec![Vec::new()];
    for part in parts {
        match part {
            RawStrPart::Text(s) => {
                let normalized = s.replace("\r\n", "\n").replace('\r', "\n");
                let mut iter = normalized.split('\n').peekable();
                if let Some(first) = iter.next()
                    && !first.is_empty()
                {
                    push_text_segment(lines.last_mut().expect("non-empty lines"), first);
                }
                for next_seg in iter {
                    lines.push(Vec::new());
                    if !next_seg.is_empty() {
                        push_text_segment(lines.last_mut().expect("non-empty lines"), next_seg);
                    }
                }
            }
            RawStrPart::Escape(raw_esc) => {
                lines
                    .last_mut()
                    .expect("non-empty lines")
                    .push(RawStrPart::Escape(raw_esc));
            }
            RawStrPart::Expr(e) => {
                lines
                    .last_mut()
                    .expect("non-empty lines")
                    .push(RawStrPart::Expr(e));
            }
        }
    }

    // Rule 1: opening `"""` must end its line (only spaces/tabs allowed on line 0).
    if lines.len() <= 1 {
        errors.push(MultilineStringError {
            message: String::from(
                "text follows the opening \"\"\" on its line, and a \"\"\" string starts on the next line",
            ),
            fix: String::from("Move the text to the line below the \"\"\"."),
        });
        return (
            lines
                .into_iter()
                .flatten()
                .map(|p| match p {
                    RawStrPart::Escape(raw) => RawStrPart::Text(decode_escape(&raw)),
                    other @ (RawStrPart::Text(_) | RawStrPart::Expr(_)) => other,
                })
                .collect(),
            errors,
        );
    }

    let first_line = lines.remove(0);
    if !line_is_spaces_and_tabs_only(&first_line) {
        errors.push(MultilineStringError {
            message: String::from(
                "text follows the opening \"\"\" on its line, and a \"\"\" string starts on the next line",
            ),
            fix: String::from("Move the text to the line below the \"\"\"."),
        });
    }

    // Rule 2: closing `"""` starts its line (last line holds only spaces/tabs = closing indent).
    let closing_line = lines.pop().unwrap_or_default();
    let closing_indent = if line_is_spaces_and_tabs_only(&closing_line) {
        leading_indent_of(&closing_line)
    } else {
        errors.push(MultilineStringError {
            message: String::from(
                "text precedes the closing \"\"\" on its line, and a \"\"\" closing delimiter starts its line",
            ),
            fix: String::from("Put the closing \"\"\" on its own line."),
        });
        String::new()
    };

    // Collect indentations of all non-blank content lines plus the closing line.
    let mut non_blank_indents: Vec<(usize, String)> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if !line_is_spaces_and_tabs_only(line) {
            non_blank_indents.push((idx + 2, leading_indent_of(line)));
        }
    }
    let closing_line_no = lines.len() + 2;
    non_blank_indents.push((closing_line_no, closing_indent));

    // Rule 4: compute shared prefix character-by-character; detect tab/space mismatch.
    let shared_indent = if let Some((first_no, first_ind)) = non_blank_indents.first() {
        let mut prefix: Vec<char> = first_ind.chars().collect();
        let mut reported_mismatch = false;

        for &(line_no, ref ind) in &non_blank_indents[1..] {
            let chars: Vec<char> = ind.chars().collect();
            let min_len = prefix.len().min(chars.len());
            let mut matched = 0usize;
            while matched < min_len {
                if prefix[matched] == chars[matched] {
                    matched += 1;
                } else {
                    if !reported_mismatch {
                        let this_kind = if chars[matched] == '\t' {
                            "a tab"
                        } else {
                            "spaces"
                        };
                        let other_kind = if prefix[matched] == '\t' {
                            "a tab"
                        } else {
                            "spaces"
                        };
                        errors.push(MultilineStringError {
                            message: format!(
                                "line {line_no} of this string is indented with {this_kind}, and line {first_no} with {other_kind}, so they share no indentation"
                            ),
                            fix: String::from(
                                "Indent every line of the string the same way: all tabs, or all spaces.",
                            ),
                        });
                        reported_mismatch = true;
                    }
                    break;
                }
            }
            prefix.truncate(matched);
        }
        prefix.len()
    } else {
        0
    };

    // Strip `shared_indent` characters from each non-blank line; blank lines become empty.
    let mut out: Vec<RawStrPart<E>> = Vec::new();
    let total_lines = lines.len();
    for (idx, mut line) in lines.into_iter().enumerate() {
        if line_is_spaces_and_tabs_only(&line) {
            // Rule 3: blank line becomes empty.
        } else {
            strip_leading_chars(&mut line, shared_indent);
            for part in line {
                match part {
                    RawStrPart::Text(t) => push_text_segment(&mut out, &t),
                    RawStrPart::Escape(raw_esc) => {
                        let decoded = decode_escape(&raw_esc);
                        push_text_segment(&mut out, &decoded);
                    }
                    RawStrPart::Expr(e) => out.push(RawStrPart::Expr(e)),
                }
            }
        }
        if idx + 1 < total_lines {
            push_text_segment(&mut out, "\n");
        }
    }

    (out, errors)
}

fn push_text_segment<E>(out: &mut Vec<RawStrPart<E>>, s: &str) {
    if s.is_empty() {
        return;
    }
    if let Some(RawStrPart::Text(last)) = out.last_mut() {
        last.push_str(s);
    } else {
        out.push(RawStrPart::Text(s.to_owned()));
    }
}

fn line_is_spaces_and_tabs_only<E>(line: &[RawStrPart<E>]) -> bool {
    line.iter().all(|part| match part {
        RawStrPart::Text(s) => s.bytes().all(|b| b == b' ' || b == b'\t'),
        RawStrPart::Escape(_) | RawStrPart::Expr(_) => false,
    })
}

fn leading_indent_of<E>(line: &[RawStrPart<E>]) -> String {
    let mut out = String::new();
    for part in line {
        match part {
            RawStrPart::Text(s) => {
                for ch in s.chars() {
                    if ch == ' ' || ch == '\t' {
                        out.push(ch);
                    } else {
                        return out;
                    }
                }
            }
            RawStrPart::Escape(_) | RawStrPart::Expr(_) => return out,
        }
    }
    out
}

fn strip_leading_chars<E>(line: &mut Vec<RawStrPart<E>>, mut count: usize) {
    if count == 0 {
        return;
    }
    for part in line.iter_mut() {
        if count == 0 {
            break;
        }
        if let RawStrPart::Text(s) = part {
            let mut cut_byte = 0usize;
            for (byte_idx, ch) in s.char_indices() {
                if count == 0 {
                    break;
                }
                cut_byte = byte_idx + ch.len_utf8();
                count -= 1;
            }
            if cut_byte > 0 {
                s.drain(..cut_byte);
            }
        } else {
            break;
        }
    }
    line.retain(|p| !matches!(p, RawStrPart::Text(s) if s.is_empty()));
}

/// Normalizes a single markup text run according to Laros's 4 whitespace rules
/// (`docs/design.md:10949-10980`):
/// - Inside `<pre>` or `<textarea>` (`preserve_ws == true`): text is kept verbatim,
///   except one leading line break immediately after the opening tag is stripped.
/// - Otherwise:
///   - A leading whitespace run at the start of element content (`at_start`) is stripped if it contains a line break, or collapsed to `" "` if not.
///   - A trailing whitespace run at the end of element content (`at_end`) is stripped if it contains a line break, or collapsed to `" "` if not.
///   - Every internal whitespace run becomes a single `" "`.
/// - Returns `None` if the normalized text is empty.
#[must_use]
pub fn normalize_markup_text(
    raw: &str,
    at_start: bool,
    at_end: bool,
    preserve_ws: bool,
) -> Option<String> {
    if preserve_ws {
        let mut s = raw;
        if at_start {
            if let Some(rest) = s.strip_prefix("\r\n") {
                s = rest;
            } else if let Some(rest) = s.strip_prefix('\n') {
                s = rest;
            } else if let Some(rest) = s.strip_prefix('\r') {
                s = rest;
            }
        }
        if s.is_empty() {
            return None;
        }
        return Some(s.to_owned());
    }

    // Handle pure-whitespace run explicitly so at_start / at_end line-break edge rule is exact.
    if raw.chars().all(is_markup_ws) {
        if raw.is_empty() {
            return None;
        }
        let has_newline = raw.contains('\n') || raw.contains('\r');
        if (at_start || at_end) && has_newline {
            return None;
        }
        return Some(String::from(" "));
    }

    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.char_indices().peekable();

    // Leading whitespace run.
    let mut lead_has_nl = false;
    let mut has_lead = false;
    while let Some(&(_, ch)) = chars.peek() {
        if is_markup_ws(ch) {
            has_lead = true;
            if ch == '\n' || ch == '\r' {
                lead_has_nl = true;
            }
            chars.next();
        } else {
            break;
        }
    }
    if has_lead && !(at_start && lead_has_nl) {
        out.push(' ');
    }

    // Middle + trailing runs.
    let mut pending_ws = false;
    let mut pending_has_nl = false;
    for (_, ch) in chars {
        if is_markup_ws(ch) {
            pending_ws = true;
            if ch == '\n' || ch == '\r' {
                pending_has_nl = true;
            }
        } else {
            if pending_ws {
                out.push(' ');
                pending_ws = false;
                pending_has_nl = false;
            }
            out.push(ch);
        }
    }

    if pending_ws && !(at_end && pending_has_nl) {
        out.push(' ');
    }

    if out.is_empty() { None } else { Some(out) }
}

fn is_markup_ws(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r')
}
