//! How a message's text is put together from its sentences and its words (Compiler →
//! 12. Diagnostics → How a message's text is put together).
//!
//! Whatever an argument holds of someone's code prints through a [`ShownCode`], so no message shows
//! more of it than its line does.

use laros_base::is_invisible_char;

use crate::note::{List, NoteId};
use crate::{Anchor, Arg, MessageLine, ShownCode};

/// What printing reads from the project's current text: the code an anchor quotes, and the
/// place an anchor names.
///
/// [`crate::Locate`] extends it with the source maps that place an anchor, and
/// [`crate::place_text`] prints a place through them. [`NoSource`] is for printing with no
/// tree at hand, where a quote and a place print as `…`.
pub trait Source {
    /// The code at `anchor`, printed from the tree with its trivia left out, as `line` shows it, or
    /// `None` when the anchor names nothing in the current text.
    fn quote(&self, anchor: &Anchor, line: MessageLine) -> Option<ShownCode>;

    /// The place `anchor` names, printed `path:line` (a whole file as its path), or `None`
    /// when it names no place in the current text.
    ///
    /// `None` unless overridden: a source of one text, like a parse's, knows no project paths
    /// or line maps. A [`crate::Locate`] prints places with [`crate::place_text`].
    fn place(&self, anchor: &Anchor) -> Option<String> {
        let _ = anchor;
        None
    }

    /// The line `anchor` starts on, counted from 1, or `None` when it names no place in the current
    /// text, or this source knows no line maps, as for [`Self::place`]. A [`crate::Locate`] finds it
    /// with [`crate::line_number`].
    fn line(&self, anchor: &Anchor) -> Option<u32> {
        let _ = anchor;
        None
    }
}

/// A [`Source`] with no text: every quote and every place prints as `…`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoSource;

impl Source for NoSource {
    fn quote(&self, _anchor: &Anchor, _line: MessageLine) -> Option<ShownCode> {
        None
    }
}

/// What an unprintable quote or place prints as.
const UNPRINTED: &str = "…";

impl Arg {
    /// Prints this argument into a hole of `line`: a name as written (a missing one as
    /// `<missing>`), a type and other text as they are, and quoted code from `source`, each as far
    /// as the line shows code; a count as a number, a duration in seconds or milliseconds, a place
    /// or its line from `source`, a note from the catalogue with its own holes filled, or its items joined
    /// as its list says.
    #[must_use]
    pub fn print(&self, source: &dyn Source, line: MessageLine) -> String {
        match self {
            Self::Name(name) => ShownCode::of(name.as_str(), line).into_one_line(),
            Self::Ty(text) | Self::Text(text) => ShownCode::of(text, line).into_one_line(),
            Self::Count(count) => count.to_string(),
            Self::Duration(duration) => {
                let millis = duration.as_millis();
                if millis % 1000 == 0 {
                    format!("{} s", millis / 1000)
                } else {
                    format!("{millis} ms")
                }
            }
            Self::Quote(anchor) => source.quote(anchor, line).map_or_else(
                || UNPRINTED.to_owned(),
                |code| visible(&code.into_one_line()),
            ),
            Self::At(anchor) => source
                .place(anchor)
                .map_or_else(|| UNPRINTED.to_owned(), |place| visible(&place)),
            Self::Line(anchor) => source
                .line(anchor)
                .map_or_else(|| UNPRINTED.to_owned(), |line| line.to_string()),
            Self::Note(note, args) => match note.list() {
                Some(list) => print_list(list, args, source, line),
                None => {
                    let arg = |number: &str| args.get(number.parse::<usize>().ok()?);
                    fill(note.text(), arg, source, line)
                }
            },
        }
    }
}

/// `text` from the project, with every character that would print as nothing, or would move
/// or break the message's line ([`is_invisible_char`]), named by its code point the way the
/// lexer and the spec name an invisible character (Lexical structure: "An invisible one is
/// named by its code point", like `U+00A0`): a tab prints as `U+0009`, a NUL as `U+0000`.
pub(crate) fn visible(text: &str) -> String {
    name_chars(text, is_invisible_char)
}

/// `text`, a message's or a chain's, as the terminal gets it. An argument may hold the project's
/// text as it's written, so what [`is_kept_from_terminal`] is named here, as [`visible`] names it.
pub(crate) fn for_terminal(text: &str) -> String {
    name_chars(text, is_kept_from_terminal)
}

/// Whether the terminal gets a stand-in for `ch`: every invisible character may hide something or
/// change what's around it, but the two joiners, U+200C and U+200D. Hindi, Persian and others are
/// spelled with them.
pub(crate) fn is_kept_from_terminal(ch: char) -> bool {
    is_invisible_char(ch) && !matches!(ch, '\u{200C}' | '\u{200D}')
}

/// `text` with each character that `is_named` as its code point.
fn name_chars(text: &str, is_named: fn(char) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if is_named(ch) {
            out.push_str(&format!("U+{:04X}", u32::from(ch)));
        } else {
            out.push(ch);
        }
    }
    out
}

/// A list's items, joined as `list` says; an empty list prints "nothing", and one cut short ends
/// with how many more there are.
fn print_list(list: List, items: &[Arg], source: &dyn Source, line: MessageLine) -> String {
    let (items, more) = match items {
        [items @ .., more @ Arg::Note(NoteId::More, _)] => (items, Some(more)),
        _ => (items, None),
    };
    let printed: Vec<String> = items
        .iter()
        .map(|item| match list {
            List::Quoted => format!("`{}`", item.print(source, line)),
            List::Lines => item.print(source, line),
        })
        .collect();
    if let Some(more) = more {
        return format!("{} and {}", printed.join(", "), more.print(source, line));
    }
    match (list, printed.as_slice()) {
        (_, []) => String::from("nothing"),
        (_, [only]) => only.clone(),
        (List::Quoted, [init @ .., last]) => {
            format!("{} and {last}", init.join(", "))
        }
        (List::Lines, all) => all.join("\n"),
    }
}

/// A sentence as its holes are filled.
///
/// In a fix line, what stands between two backticks is one piece of code to write, whatever parts
/// it's put together from, so the line's limit is for all of it. A quote is one hole's.
struct Filled {
    line: MessageLine,
    text: String,
    /// The code since the backtick that opened it.
    code: Option<ShownCode>,
}

impl Filled {
    /// Adds `text` of the template.
    fn push_own(&mut self, text: &str) {
        for (nth, part) in text.split('`').enumerate() {
            if nth > 0 {
                self.pass_backtick();
            }
            self.push(part);
        }
    }

    fn pass_backtick(&mut self) {
        match self.code.take() {
            Some(code) => {
                self.text += &code.into_text();
                self.text.push('`');
            }
            None => {
                self.text.push('`');
                self.code = (self.line == MessageLine::Fix).then(|| ShownCode::new(self.line));
            }
        }
    }

    /// Adds `text`, whose backticks are its own.
    fn push(&mut self, text: &str) {
        match &mut self.code {
            Some(code) => {
                let _ = code.push(text);
            }
            None => self.text += text,
        }
    }

    fn finish(mut self) -> String {
        if let Some(code) = self.code.take() {
            self.text += &code.into_text();
        }
        self.text
    }
}

/// Fills each hole of `sentence`, a text of `line`, with the argument that `arg` has for its name, printed
/// through `source`. One with none is left as written. An `a` in front of it becomes `an` where the word
/// [needs it](takes_an), since the table doesn't know the word.
pub(crate) fn fill<'a>(
    sentence: &str,
    arg: impl Fn(&str) -> Option<&'a Arg>,
    source: &dyn Source,
    line: MessageLine,
) -> String {
    let mut out = Filled {
        line,
        text: String::with_capacity(sentence.len()),
        code: None,
    };
    let mut rest = sentence;
    while let Some((before, hole)) = rest.split_once(OPENS_HOLE)
        && let Some((name, after)) = hole.split_once(CLOSES_HOLE)
    {
        let word = match arg(name) {
            Some(arg) => arg.print(source, line),
            None => format!("{OPENS_HOLE}{name}{CLOSES_HOLE}"),
        };
        match before.strip_suffix(" `") {
            Some(own) if matches!(own.rsplit(' ').next(), Some("a" | "A")) && takes_an(&word) => {
                out.push_own(&format!("{own}n `"));
            }
            _ => out.push_own(before),
        }
        out.push(&word);
        rest = after;
    }
    out.push_own(rest);
    out.finish()
}

/// Whether `word` sounds as if it starts with a vowel: an `Action` and an `Upload`, but a `Url` and a `Unit`.
fn takes_an(word: &str) -> bool {
    let start = word.chars().take(3).collect::<String>().to_lowercase();
    start.starts_with(['a', 'e', 'i', 'o'])
        || (start.starts_with("un") && start != "uni")
        || start.starts_with("up")
}

/// What stands around a hole's name in a sentence of a table: `«name»`. No code of Laros or of another
/// language has them, so code in a sentence stands there as it's printed.
const OPENS_HOLE: char = '«';
const CLOSES_HOLE: char = '»';

/// The name of the hole that a message's table writes as `hole`: Rust's own words, like `type`, have an
/// `r#` there.
pub(crate) fn hole_name(hole: &str) -> &str {
    hole.strip_prefix("r#").unwrap_or(hole)
}

/// Which of `holes` stand in `sentence`, a bit for each. Read as the table is built, where one that isn't
/// among them stops the build.
pub(crate) const fn holes_used(sentence: &str, holes: &[&str]) -> u32 {
    let (text, mut used) = (sentence.as_bytes(), 0);
    let mut at = 0;
    while at + 1 < text.len() {
        // `«` and `»` are two bytes each.
        if text[at] != 0xC2 || text[at + 1] != 0xAB {
            at += 1;
            continue;
        }
        let start = at + 2;
        let mut end = start;
        while text[end] != 0xC2 || text[end + 1] != 0xBB {
            end += 1;
        }
        let mut hole = 0;
        while !is_name(holes[hole].as_bytes(), text, start, end) {
            hole += 1;
            assert!(
                hole < holes.len(),
                "a hole that isn't in the message's list"
            );
        }
        used |= 1 << hole;
        at = end + 2;
    }
    used
}

/// Whether `text` has the name of `hole` from `start` to `end`.
const fn is_name(hole: &[u8], text: &[u8], start: usize, end: usize) -> bool {
    let is_raw = hole.len() > 2 && hole[0] == b'r' && hole[1] == b'#';
    let skipped = if is_raw { 2 } else { 0 };
    if hole.len() - skipped != end - start {
        return false;
    }
    let mut at = 0;
    while at < end - start {
        if hole[skipped + at] != text[start + at] {
            return false;
        }
        at += 1;
    }
    true
}
