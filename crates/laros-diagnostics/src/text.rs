//! How a message's text is put together from its row and its arguments (Compiler →
//! 12. Diagnostics → How a message's text is put together).

use laros_base::is_invisible_char;

use crate::note::{List, NoteId};
use crate::{Anchor, Arg};

/// What printing reads from the project's current text: the code an anchor quotes, and the
/// place an anchor names.
///
/// [`crate::Locate`] extends it with the source maps that place an anchor, and
/// [`crate::place_text`] prints a place through them. [`NoSource`] is for printing with no
/// tree at hand, where a quote and a place print as `…`.
pub trait Source {
    /// The code at `anchor`, printed from the tree with its trivia left out, or `None` when
    /// the anchor names nothing in the current text.
    fn quote(&self, anchor: &Anchor) -> Option<String>;

    /// The place `anchor` names, printed `path:line` (a whole file as its path), or `None`
    /// when it names no place in the current text.
    ///
    /// `None` unless overridden: a source of one text, like a parse's, knows no project paths
    /// or line maps. A [`crate::Locate`] prints places with [`crate::place_text`].
    fn place(&self, anchor: &Anchor) -> Option<String> {
        let _ = anchor;
        None
    }
}

/// A [`Source`] with no text: every quote and every place prints as `…`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoSource;

impl Source for NoSource {
    fn quote(&self, _anchor: &Anchor) -> Option<String> {
        None
    }
}

/// What an unprintable quote or place prints as.
const UNPRINTED: &str = "…";

impl Arg {
    /// Prints this argument into a hole: a name as written (a missing one as `<missing>`), a
    /// type and plain text as they are, a count as a number, a duration in seconds or
    /// milliseconds, quoted code and a place from `source`, and a note from the catalogue with
    /// its own holes filled, or its items joined as its list says.
    #[must_use]
    pub fn print(&self, source: &dyn Source) -> String {
        match self {
            Self::Name(name) => name.to_string(),
            Self::Ty(text) | Self::Text(text) => text.to_string(),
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
                .quote(anchor)
                .map_or_else(|| UNPRINTED.to_owned(), |code| visible(&code)),
            Self::At(anchor) => source
                .place(anchor)
                .map_or_else(|| UNPRINTED.to_owned(), |place| visible(&place)),
            Self::Note(note, args) => match note.list() {
                Some(list) => print_list(list, args, source),
                None => fill(note.text(), args, source),
            },
        }
    }
}

/// `text` from the project, with every character that would print as nothing, or would move
/// or break the message's line ([`is_invisible_char`]), named by its code point the way the
/// lexer and the spec name an invisible character (Lexical structure: "An invisible one is
/// named by its code point", like `U+00A0`): a lone CR prints as `U+000D`, a tab as `U+0009`,
/// a NUL as `U+0000`.
fn visible(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if is_invisible_char(ch) {
            out.push_str(&format!("U+{:04X}", u32::from(ch)));
        } else {
            out.push(ch);
        }
    }
    out
}

/// A list's items, joined as `list` says; an empty list prints "nothing", and one cut short ends
/// with how many more there are.
fn print_list(list: List, items: &[Arg], source: &dyn Source) -> String {
    let (items, more) = match items {
        [items @ .., more @ Arg::Note(NoteId::More, _)] => (items, Some(more)),
        _ => (items, None),
    };
    let printed: Vec<String> = items
        .iter()
        .map(|item| match list {
            List::Quoted => format!("`{}`", item.print(source)),
            List::Bare | List::Commas | List::Calls => item.print(source),
        })
        .collect();
    if let Some(more) = more {
        return format!("{} and {}", printed.join(", "), more.print(source));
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
        self.print(&NoSource)
    }
}

/// Fills each `{N}` hole of `template` with `args[N]`, printed through `source`. `{{` and `}}`
/// print as `{` and `}`; a hole with no argument is left as written.
pub(crate) fn fill(template: &str, args: &[Arg], source: &dyn Source) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find(['{', '}']) {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        if let Some(after) = tail.strip_prefix("{{") {
            out.push('{');
            rest = after;
        } else if let Some(after) = tail.strip_prefix("}}") {
            out.push('}');
            rest = after;
        } else if let Some(hole) = hole_at(tail)
            && let Some(arg) = args.get(hole.index)
        {
            out.push_str(&arg.print(source));
            rest = &tail[hole.len..];
        } else {
            let ch = tail.chars().next().expect("found a brace");
            out.push(ch);
            rest = &tail[ch.len_utf8()..];
        }
    }
    out.push_str(rest);
    out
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
    fill(template, args, &crate::NoSource)
}
