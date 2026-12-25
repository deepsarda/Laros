//! How a message's text is put together from its row and its arguments (Compiler →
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
    /// as its list says, and a word's row as the whole message or fix.
    #[must_use]
    pub fn print(&self, source: &dyn Source, line: MessageLine) -> String {
        match self {
            Self::Name(name) => shown(ShownCode::of(name.as_str(), line), line),
            Self::Ty(text) | Self::Text(text) => shown(ShownCode::of(text, line), line),
            Self::Count(count) => count.to_string(),
            Self::Duration(duration) => {
                let millis = duration.as_millis();
                if millis % 1000 == 0 {
                    format!("{} s", millis / 1000)
                } else {
                    format!("{millis} ms")
                }
            }
            Self::Quote(anchor) => source
                .quote(anchor, line)
                .map_or_else(|| UNPRINTED.to_owned(), |code| visible(&shown(code, line))),
            Self::At(anchor) => source
                .place(anchor)
                .map_or_else(|| UNPRINTED.to_owned(), |place| visible(&place)),
            Self::Line(anchor) => source
                .line(anchor)
                .map_or_else(|| UNPRINTED.to_owned(), |line| line.to_string()),
            Self::Note(note, args) => match note.list() {
                Some(list) => print_list(list, args, source, line),
                None => fill(note.text(), args, source, line),
            },
            Self::Word(row, word) => match line {
                MessageLine::First => row.row().message(word),
                MessageLine::Fix => row.row().fix(word),
            },
        }
    }
}

/// `code` as `line` shows it. It never has a line break in the help, where nothing of the reader's code
/// may look like a line of its own.
fn shown(code: ShownCode, line: MessageLine) -> String {
    match line {
        MessageLine::First => code.into_text(),
        MessageLine::Fix => code.into_one_line(),
    }
}

/// `text` from the project, with every character that would print as nothing, or would move
/// or break the message's line ([`is_invisible_char`]), named by its code point the way the
/// lexer and the spec name an invisible character (Lexical structure: "An invisible one is
/// named by its code point", like `U+00A0`): a lone CR prints as `U+000D`, a tab as `U+0009`,
/// a NUL as `U+0000`.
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
            List::Bare | List::Commas | List::Calls => item.print(source, line),
        })
        .collect();
    if let Some(more) = more {
        return format!("{} and {}", printed.join(", "), more.print(source, line));
    }
    match (list, printed.as_slice()) {
        (_, []) => String::from("nothing"),
        (_, [only]) => only.clone(),
        (List::Quoted | List::Bare, [init @ .., last]) => {
            format!("{} and {last}", init.join(", "))
        }
        (List::Commas, all) => all.join(", "),
        (List::Calls, all) => all.join(", which calls "),
    }
}

impl Arg {
    /// This argument printed with no tree at hand, a quote as `…`: [`Arg::print`] with
    /// [`NoSource`]. Kept for callers on the old path until they print through a source.
    #[must_use]
    pub fn format_value(&self) -> String {
        self.print(&NoSource, MessageLine::First)
    }
}

/// A row's or a note's text as its holes are filled.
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

/// Fills each `{N}` hole of `template`, a text of `line`, with `args[N]`, printed through `source`.
/// `{{` and `}}` print as `{` and `}`; a hole with no argument is left as written.
pub(crate) fn fill(template: &str, args: &[Arg], source: &dyn Source, line: MessageLine) -> String {
    let mut out = Filled {
        line,
        text: String::with_capacity(template.len()),
        code: None,
    };
    let mut rest = template;
    while let Some(at) = rest.find(['{', '}']) {
        out.push_own(&rest[..at]);
        let tail = &rest[at..];
        if let Some(after) = tail.strip_prefix("{{") {
            out.push("{");
            rest = after;
        } else if let Some(after) = tail.strip_prefix("}}") {
            out.push("}");
            rest = after;
        } else if let Some(hole) = hole_at(tail)
            && let Some(arg) = args.get(hole.index)
        {
            out.push(&arg.print(source, line));
            rest = &tail[hole.len..];
        } else {
            // A brace is one byte.
            out.push(&tail[..1]);
            rest = &tail[1..];
        }
    }
    out.push_own(rest);
    out.finish()
}

/// A hole `{N}` at the start of a template's tail.
struct Hole {
    index: usize,
    len: usize,
}

fn hole_at(tail: &str) -> Option<Hole> {
    let digits = tail
        .strip_prefix('{')?
        .bytes()
        .take_while(u8::is_ascii_digit)
        .count();
    if digits == 0 || tail.as_bytes().get(digits + 1) != Some(&b'}') {
        return None;
    }
    let index = tail[1..=digits].parse().ok()?;
    Some(Hole {
        index,
        len: digits + 2,
    })
}

/// Fills a code row's template with `args`, quotes printing as `…`.
///
/// Prefer [`crate::Code::message`] and [`crate::Code::fix`]; this stays public for callers that
/// print a row's template by hand until they move to those.
#[must_use]
pub fn render_text(template: &str, args: &[Arg]) -> String {
    fill(template, args, &NoSource, MessageLine::First)
}
