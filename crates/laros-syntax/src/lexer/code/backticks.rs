//! A string in backticks, which in JavaScript may go on over several lines.
//!
//! One closed on its line is read as [any refused string](super::js_string). For one that isn't, the
//! backtick that closes it is looked for on the lines below: cut at its line, the text it holds would
//! be read as code, with an error for every other word. But a backtick can also be one too many, or
//! have lost the one that closes it, and the next backtick then *opens* a string of the code below.
//! So each one found is [judged by what stands around it](judge), and where that says nothing, by the
//! one after it: they open and close in turn.
//!
//! A search stops at a `${` that no `}` closes, and at [`MOST_LINES`], [`MOST_UNDECIDED`] and [`MOST_IN_HOLES`].
//! Without the last two, code with a backtick on every line would take time that grows with the square of its
//! length.

use crate::lexer::code::js_string::scan_js_string;
use crate::lexer::code::tagging_value::{before_named_value, type_args_start};

/// How many lines below its own the backtick may stand that closes a string.
const MOST_LINES: usize = 500;

/// How many backticks in a row may leave open what they do.
const MOST_UNDECIDED: usize = 8;

/// How many strings in backticks the code in its `${…}` may hold.
const MOST_IN_HOLES: usize = 64;

/// Where the string whose backtick stands at byte `start` ends, and whether a backtick ends it. One
/// that nothing closes ends at its line's end.
pub(super) fn string_end(text: &str, start: usize) -> (usize, bool) {
    let on_its_line = scan_js_string(text.as_bytes(), start);
    if on_its_line.1 {
        return on_its_line;
    }
    let before = &text[..start];
    let on_line = before.trim_end_matches([' ', '\t', '\u{feff}']);
    let is_first_on_line = on_line.is_empty() || on_line.ends_with('\n');
    // A call tags one too, as in styled(Link)`, and so do type arguments. Behind a call, a backtick may
    // also be one too many, so only one with its text on the next line goes on below.
    let is_behind_call = before.ends_with([')', ']']);
    let may_go_on_below = is_first_on_line
        || may_start_value(before)
        || before_named_value(before).is_some()
        || type_args_start(before).is_some()
        || (is_behind_call && ends_line(&text[start + 1..]));
    let close = if may_go_on_below {
        close_below(text, start)
    } else {
        None
    };
    close.map_or(on_its_line, |close| (close + 1, true))
}

/// Whether nothing but spaces stands in `behind` before its first line break.
fn ends_line(behind: &str) -> bool {
    let after_blanks = behind.trim_start_matches([' ', '\t']);
    after_blanks.is_empty() || after_blanks.starts_with(['\n', '\r'])
}

/// The backtick below that closes the string whose own stands at byte `start`.
fn close_below(text: &str, start: usize) -> Option<usize> {
    let mut search = Search::new(text);
    let mut first = None;
    let mut at = start + 1;
    for nth in 0..MOST_UNDECIDED {
        // Whether this one closes a string if the first one closes the one at `start`.
        let closes = nth % 2 == 0;
        let Some(backtick) = search.next_backtick(at) else {
            // Nothing said what one of them does. An odd number of them closes this string and leaves
            // none of the others open.
            return first.filter(|_| !closes && !search.gave_up);
        };
        first = first.or(Some(backtick));
        match judge(text, backtick) {
            Some(Role::Closes) => return first.filter(|_| closes),
            Some(Role::Opens) => return first.filter(|_| !closes),
            None => at = backtick + 1,
        }
    }
    None
}

/// What a backtick does.
#[derive(Clone, Copy)]
enum Role {
    Opens,
    Closes,
}

/// What the backtick at byte `at` does, by the text around it. `None` where it may do either, as in
/// `sql(` with a backtick and a line break behind it.
fn judge(text: &str, at: usize) -> Option<Role> {
    let behind = &text[at + 1..];
    let after_blanks = behind.trim_start_matches([' ', '\t']);
    let code_goes_on = after_blanks.is_empty()
        || after_blanks.starts_with([
            '\n', '\r', ')', ']', '}', ',', ';', '.', '+', '?', ':', '=', '!', '|', '&', '>',
        ])
        || after_blanks.starts_with("//")
        || after_blanks.starts_with("<!--");
    let is_word_apart = !code_goes_on && after_blanks.len() < behind.len();
    let before = &text[..at];
    // The text of a tagged string most often starts on the next line: sql`.
    let is_tagged = ends_line(behind) && before_named_value(before).is_some_and(may_start_value);
    match (code_goes_on, is_tagged || may_start_value(before)) {
        (true, false) => Some(Role::Closes),
        // A word may go on after a closed string too: `a` as string.
        (false, false) if is_word_apart => None,
        (true, true) => None,
        (false, _) => Some(Role::Opens),
    }
}

/// Whether a value may start behind `before`: after an operator, an opening bracket or a word like
/// `return`, and a space after a `)`, which may be an `if`'s. The end of a text may look the same.
fn may_start_value(before: &str) -> bool {
    const WORDS: [&str; 14] = [
        "return", "raise", "throw", "else", "case", "default", "in", "of", "is", "and", "or",
        "not", "await", "yield",
    ];
    let code = before.trim_end();
    if code.ends_with(['=', '(', '[', '{', ',', ':', '?', '+', '&', '|'])
        || code.ends_with("=>")
        || code.ends_with("->")
    {
        return true;
    }
    let word = &code[code.trim_end_matches(is_in_name).len()..];
    code.len() < before.len() && (WORDS.contains(&word) || code.ends_with(')'))
}

const fn is_in_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '$')
}

/// A search for backticks over the lines of a text, up to its bounds.
struct Search<'a> {
    text: &'a str,
    lines: usize,
    in_holes: usize,
    /// Whether it reached a bound, or a `${` with no `}`.
    gave_up: bool,
}

impl<'a> Search<'a> {
    const fn new(text: &'a str) -> Self {
        Self {
            text,
            lines: MOST_LINES,
            in_holes: MOST_IN_HOLES,
            gave_up: false,
        }
    }

    /// The first backtick at or after byte `at`, outside each `${…}`.
    fn next_backtick(&mut self, mut at: usize) -> Option<usize> {
        let bytes = self.text.as_bytes();
        while at < bytes.len() {
            match bytes[at] {
                b'`' => return Some(at),
                b'$' if bytes.get(at + 1) == Some(&b'{') => {
                    let end = self.past_code(at + 2);
                    self.gave_up |= end.is_none();
                    at = end?;
                }
                _ => at = self.past(at)?,
            }
        }
        None
    }

    /// Past the `}` that closes the code at byte `at`, over as many lines as it has.
    fn past_code(&mut self, mut at: usize) -> Option<usize> {
        let bytes = self.text.as_bytes();
        let mut depth = 0usize;
        while at < bytes.len() {
            match bytes[at] {
                b'}' if depth == 0 => return Some(at + 1),
                b'}' => {
                    depth -= 1;
                    at += 1;
                }
                b'{' => {
                    depth += 1;
                    at += 1;
                }
                b'\'' | b'"' => at = scan_js_string(bytes, at).0,
                b'`' => at = self.past_string(at)?,
                _ => at = self.past(at)?,
            }
        }
        None
    }

    /// Past the string in the code of a `${…}` whose backtick stands at byte `start`. There, a
    /// backtick opens one for certain.
    fn past_string(&mut self, start: usize) -> Option<usize> {
        let bytes = self.text.as_bytes();
        let mut at = start + 1;
        self.in_holes = self.in_holes.checked_sub(1)?;
        while at < bytes.len() {
            match bytes[at] {
                b'`' => return Some(at + 1),
                b'$' if bytes.get(at + 1) == Some(&b'{') => at = self.past_code(at + 2)?,
                _ => at = self.past(at)?,
            }
        }
        None
    }

    /// Past the character at byte `at`, or the escape there.
    fn past(&mut self, at: usize) -> Option<usize> {
        let bytes = self.text.as_bytes();
        let at = at + usize::from(bytes[at] == b'\\');
        if bytes.get(at) == Some(&b'\n') {
            self.gave_up = self.lines == 0;
            self.lines = self.lines.checked_sub(1)?;
        }
        Some(at + 1)
    }
}
