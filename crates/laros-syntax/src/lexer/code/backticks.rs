//! A string in backticks, which in JavaScript may go on over several lines.
//!
//! One closed on its line is read as [any refused string](super::js_string). For one that isn't, the
//! backtick that closes it is looked for on the lines below: cut at its line, the text it holds would
//! be read as code, with an error for every other word. But a backtick can also be one too many, or
//! have lost the one that closes it, and the next backtick then *opens* a string of the code below.
//! So each one found is [judged by what stands around it](judge), and where that says nothing, by the
//! one after it: they open and close in turn.
//!
//! A `${` left open would take that backtick into its code. So where no `}` closes one, it ends before
//! the first backtick on its line that stands [right after a finished value](backtick_after_code),
//! where a tagged string is all that could start, and [its `}`](hole_left_open) is the one mistake to
//! report.
//!
//! A search stops at [`MOST_LINES`], [`MOST_UNDECIDED`] and [`MOST_IN_HOLES`]. Without the last two,
//! code with a backtick on every line would take time that grows with the square of its length.

use laros_diagnostics::{Arg, Code, Diagnostic, NoteId};

use crate::lexer::Src;
use crate::lexer::code::js_string::{is_code_to_rewrite, scan_js_string, skip_code};
use crate::lexer::code::tagging_value::type_args_start;
use crate::lexer::line_break_at;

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
    // also be one too many, so only one with its text on the next line starts a string.
    let is_tagged_by_value = type_args_start(before).is_some()
        || (before.ends_with([')', ']']) && ends_line(&text[start + 1..]));
    if !is_first_on_line
        && !is_tagged_by_value
        && !may_start_value(before)
        && name_before(before).is_none()
    {
        return on_its_line;
    }
    close_below(text, start).map_or(on_its_line, |close| (close + 1, true))
}

/// Where the `${` stands that takes the end of a string in backticks into its code, by the string's
/// `inner` text: the last one, when no `}` closes it.
pub(super) fn hole_left_open(inner: &str) -> Option<usize> {
    let bytes = inner.as_bytes();
    let mut search = Search::new(inner);
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at..].starts_with(b"${") {
            let (end, closed) = search.hole_end(at + 2);
            if !closed && end == bytes.len() {
                return Some(at);
            }
            at = end;
        } else {
            at += 1 + usize::from(bytes[at] == b'\\');
        }
    }
    None
}

/// The first backtick after a finished value in the code at byte `code`, on its line.
fn backtick_after_code(text: &str, code: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut at = code;
    while at < bytes.len() && !line_break_at(bytes, at) {
        match bytes[at] {
            b'`' if ends_value(&text[..at]) => return Some(at),
            b'\'' | b'"' | b'`' => {
                let (end, closed) = scan_js_string(bytes, at);
                if !closed {
                    return None;
                }
                at = end;
            }
            _ => at += 1,
        }
    }
    None
}

/// Whether a finished value ends `before`: a name, a literal or a closing bracket.
fn ends_value(before: &str) -> bool {
    let ends = |c: char| {
        c.is_alphanumeric() || matches!(c, '_' | '$' | ')' | ']' | '}' | '"' | '\'' | '`')
    };
    !may_start_value(before) && before.trim_end().ends_with(ends)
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
        let role = if search.ends_hole == Some(backtick) {
            Some(Role::Closes)
        } else {
            judge(text, backtick)
        };
        match role {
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
    let is_tagged = ends_line(behind) && name_before(before).is_some_and(may_start_value);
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

/// What stands before the name that `before` ends with, as in `sql` and `styled.button`: straight
/// after one, a string is tagged.
fn name_before(before: &str) -> Option<&str> {
    let rest = before.trim_end_matches(|c| is_in_name(c) || c == '.');
    before[rest.len()..]
        .starts_with(|c: char| !c.is_ascii_digit() && c != '.')
        .then_some(rest)
}

const fn is_in_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '$')
}

/// A search for backticks over the lines of a text, up to its bounds.
struct Search<'a> {
    text: &'a str,
    lines: usize,
    in_holes: usize,
    /// Whether it reached a bound.
    gave_up: bool,
    /// Whether the code of a `${…}` is read over several lines too. Once one is left open, no more:
    /// each would be read to the end of the text.
    long_holes: bool,
    /// The backtick before which the last `${` with no `}` ended.
    ends_hole: Option<usize>,
}

impl<'a> Search<'a> {
    const fn new(text: &'a str) -> Self {
        Self {
            text,
            lines: MOST_LINES,
            in_holes: MOST_IN_HOLES,
            gave_up: false,
            long_holes: true,
            ends_hole: None,
        }
    }

    /// The first backtick at or after byte `at`, outside each `${…}`.
    fn next_backtick(&mut self, mut at: usize) -> Option<usize> {
        let bytes = self.text.as_bytes();
        while at < bytes.len() {
            match bytes[at] {
                b'`' => return Some(at),
                b'$' if bytes.get(at + 1) == Some(&b'{') => at = self.hole_end(at + 2).0,
                _ => at = self.past(at)?,
            }
        }
        None
    }

    /// Past the `}` of the `${…}` whose code starts at byte `code`, and whether it has one. One
    /// without ends before the [backtick after its code](backtick_after_code), or at its line's end.
    fn hole_end(&mut self, code: usize) -> (usize, bool) {
        if self.long_holes {
            let lines = self.lines;
            if let Some(end) = self.past_code(code) {
                return (end, true);
            }
            self.lines = lines;
            self.gave_up = false;
            self.long_holes = false;
        }
        let (end, closed) = skip_code(self.text.as_bytes(), code);
        // With too many strings in it to read them all, its `}` may stand below.
        if closed || self.in_holes == 0 {
            return (end, closed);
        }
        self.ends_hole = backtick_after_code(self.text, code);
        (self.ends_hole.unwrap_or(end), false)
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

/// The one error of the string in backticks from byte `start` to byte `end`, which has several lines.
///
/// It has no edit: a `"""` string leaves out the indentation that its lines share, and the line
/// breaks beside its quotes, so the text would be another. Which one is meant is for the writer to
/// say, and most often it's the one without. Behind a value that tags no string in Laros,
/// `in_a_call`, the advice is a call.
pub(super) fn error_over_lines(
    src: Src<'_>,
    (start, end): (usize, usize),
    in_a_call: bool,
) -> Diagnostic {
    let needs = Needs::of(&src.text[start + 1..end - 1]);
    let also = |is_needed: bool, note| {
        if is_needed {
            Arg::Note(note, [].into())
        } else {
            Arg::Text("".into())
        }
    };
    let quotes = if in_a_call {
        NoteId::TripleQuotesInACall
    } else {
        NoteId::TripleQuotesForBackticks
    };
    let args = [
        Arg::Note(quotes, [].into()),
        also(needs.code, NoteId::AndTheCodeInHoles),
        also(needs.escapes, NoteId::AndItsEscapes),
        also(needs.quotes, NoteId::AndItsTripleQuotes),
    ];
    src.error(Code::S186, start, end, args)
}

/// What else changes in a string in backticks once it stands between `"""`.
#[derive(Default)]
struct Needs {
    /// The code in a `${…}`, by the rule for a string on one line, or because it has several lines.
    code: bool,
    /// An escape that isn't Laros's, or means something else there.
    escapes: bool,
    /// A `"""` in the text.
    quotes: bool,
}

impl Needs {
    fn of(inner: &str) -> Self {
        let mut needs = Self::default();
        let mut search = Search::new(inner);
        let mut at = 0;
        while let Some(found) = inner[at..].find(['\\', '$', '"']) {
            at += found;
            let rest = &inner[at..];
            if let Some(escaped) = rest.strip_prefix('\\') {
                needs.escapes |= !is_escape_of_laros(escaped);
                at += 1 + escaped.chars().next().map_or(0, char::len_utf8);
            } else if rest.starts_with("${") {
                let code = at + 2;
                let closed;
                (at, closed) = search.hole_end(code);
                let code = inner[code..at].strip_suffix('}').filter(|_| closed);
                needs.code |=
                    code.is_none_or(|code| is_code_to_rewrite(code) || code.contains('\n'));
            } else if rest.starts_with("\"\"\"") {
                needs.quotes = true;
                at += 3;
            } else {
                at += 1;
            }
        }
        needs
    }
}

/// Whether the escape whose `\` stands before `escaped` means the same in Laros.
fn is_escape_of_laros(escaped: &str) -> bool {
    let mut chars = escaped.chars();
    match chars.next() {
        Some('\\' | '"' | '$' | 'n' | 'r' | 't') => true,
        // `\0` before a digit is a legacy octal escape.
        Some('0') => !chars.next().is_some_and(|c| c.is_ascii_digit()),
        Some('u') => chars
            .as_str()
            .strip_prefix('{')
            .and_then(|hex| hex.split_once('}'))
            .is_some_and(|(hex, _)| hex.len() <= 6 && is_character(hex)),
        _ => false,
    }
}

/// Whether `hex` is a character's code point.
fn is_character(hex: &str) -> bool {
    hex.bytes().all(|byte| byte.is_ascii_hexdigit())
        && u32::from_str_radix(hex, 16).is_ok_and(|code| char::from_u32(code).is_some())
}
