//! How an attribute's refused value (`S120`) is written in Laros: the fix line's code, written
//! out from the person's own.

/// A refused value as the parser read it.
#[derive(Debug)]
pub(super) struct Value<'a> {
    /// The file's text.
    text: &'a str,
    start: usize,
    pub(super) end: usize,
    /// It stands in quotes that aren't Laros's, closed.
    pub(super) quoted: bool,
    /// Where each `{…}` or `@{…}` in it starts and ends, its braces included.
    pub(super) braces: Vec<(usize, usize)>,
    /// It has white space inside brackets, as `[a, b]` has: a list or a call. Where they close on
    /// a later line, it ends at that white space, and the rest of it stands after it, in the tag.
    pub(super) in_brackets: bool,
    /// It starts with a `/* … */`, which holds no value.
    pub(super) comment: bool,
}

impl<'a> Value<'a> {
    pub(super) const fn new(text: &'a str, start: usize) -> Self {
        Self {
            text,
            start,
            end: start,
            quoted: false,
            braces: Vec::new(),
            in_brackets: false,
            comment: false,
        }
    }

    /// Whether it's the parameters of a handler with spaces in it, `on:click=() => save()`, which
    /// goes on after them.
    fn is_before_arrow(&self) -> bool {
        let rest = self.text[self.end..].trim_start_matches(' ');
        rest.starts_with("=>")
    }
}

/// The attribute as Laros writes it.
#[derive(Debug)]
pub(super) struct Right {
    /// The whole attribute, `alt="Logo"`, with `…` for a value too long to print.
    pub(super) text: String,
    /// The value alone, when it's certain what was meant.
    pub(super) value_if_certain: Option<String>,
}

/// What a refused value was most likely meant to be.
#[derive(Debug, PartialEq, Eq)]
enum Meant {
    /// Text, as it goes between the double quotes.
    Text(String),
    /// Code, as it goes in `@{ }`.
    Code(String),
}

/// Whether the tag named `tag` shows a component, whose attributes set its props.
pub(super) fn is_component(tag: &str) -> bool {
    tag.starts_with(|c: char| c.is_ascii_uppercase())
}

/// How `value`, of the attribute `name` on the tag `tag`, is written in Laros. `whole` is false
/// for a value cut at its line's end, whose code nobody can write out.
pub(super) fn written_right(tag: &str, name: &str, value: &Value<'_>, whole: bool) -> Right {
    let on_component = is_component(tag);
    let meant = meant_by(value, name, on_component);
    let certain = match &meant {
        Meant::Text(text) if value.quoted && !value.text[value.start..].starts_with('`') => {
            // A `"` or an `@{` in it would read as something else between the double quotes.
            (!text.contains("&quot;") && !text.contains("@{")).then(|| format!("\"{text}\""))
        }
        Meant::Text(_) | Meant::Code(_) => None,
    };
    let whole = whole && !value.in_brackets && !value.is_before_arrow();
    let shown = |written: &str| {
        const MAX_SHOWN_CHARS: usize = 60;
        let fits = whole
            && !written.is_empty()
            && !written.contains(['\n', '\r'])
            && written.chars().count() <= MAX_SHOWN_CHARS;
        if fits { written } else { "…" }.to_owned()
    };
    let text = match &meant {
        Meant::Text(text) => format!("{name}=\"{}\"", shown(text)),
        Meant::Code(code) => {
            let name = event_attribute(name)
                .filter(|_| !on_component)
                .unwrap_or_else(|| name.to_owned());
            format!("{name}=@{{{}}}", shown(code))
        }
    };
    Right {
        text,
        value_if_certain: certain,
    }
}

/// Whether `value` was meant as text or as code. Braces hold code, and so does what follows an
/// `@`, a handler, a `true` or a `false`, and a number given to a component, whose prop has the
/// number's type. Anything else is text, as HTML reads it.
fn meant_by(value: &Value<'_>, name: &str, on_component: bool) -> Meant {
    let written = &value.text[value.start..value.end];
    if value.comment {
        return Meant::Text(String::new());
    }
    if value.quoted {
        let quote_len = |c: Option<char>| c.map_or(0, char::len_utf8);
        let open = quote_len(written.chars().next());
        let close = quote_len(written.chars().next_back());
        let inner = &written[open..written.len() - close];
        return Meant::Text(if written.starts_with('`') {
            of_template(inner)
        } else {
            escaped(inner)
        });
    }
    if value.in_brackets {
        return Meant::Code(written.to_owned());
    }
    if let &[(open, close)] = value.braces.as_slice()
        && close == value.end
        && matches!(&value.text[value.start..open], "" | "$" | "#")
    {
        return Meant::Code(held(value.text, (open, close)).to_owned());
    }
    if !value.braces.is_empty() {
        return Meant::Text(with_holes(value));
    }
    let bare = written.trim_start_matches('@').trim_end_matches('}');
    // A quote with no other: the one that's there is the fix's.
    let bare = bare.trim_matches(['"', '\'', '`', '“', '”']);
    let number = bare.parse::<f64>().is_ok();
    let is_code = written.starts_with('@')
        // One left open, which is no hole: `{x>hi`.
        || written.trim_start_matches(['$', '#']).starts_with('{')
        || written.ends_with('}')
        || written.contains("=>")
        || written.ends_with("()")
        || value.is_before_arrow()
        || matches!(bare, "true" | "false")
        || (number && on_component)
        || event_attribute(name).is_some();
    if is_code {
        Meant::Code(bare.to_owned())
    } else {
        Meant::Text(escaped(bare))
    }
}

/// The code in the braces at `braces`: what stands between that one pair, whose own braces, a
/// map's or a handler's, are part of it.
fn held(text: &str, (open, close): (usize, usize)) -> &str {
    let braces = text[open..close].trim_start_matches('@');
    let after_open = braces.strip_prefix('{').unwrap_or(braces);
    after_open.strip_suffix('}').unwrap_or(after_open).trim()
}

/// Text as it goes between double quotes, where a `"` would end it.
fn escaped(text: &str) -> String {
    text.replace('"', "&quot;")
}

/// Text with code in it, `/blog/${slug}`, with each hole written `@{…}`.
fn with_holes(value: &Value<'_>) -> String {
    let mut out = String::new();
    let mut at = value.start;
    for &(open, close) in &value.braces {
        out += &escaped(value.text[at..open].trim_end_matches(['$', '#']));
        push_hole(&mut out, held(value.text, (open, close)));
        at = close;
    }
    out + &escaped(&value.text[at..value.end])
}

/// The text of a JavaScript template, `a ${x} b`, with each `${…}` written `@{…}`. Empty when one
/// is never closed: what it was meant to hold is a guess.
fn of_template(inner: &str) -> String {
    let mut out = String::new();
    let mut rest = inner;
    while let Some((before, code)) = rest.split_once("${") {
        let mut depth = 1usize;
        let close = code.char_indices().find(|&(_, c)| {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            depth == 0
        });
        let Some((close, _)) = close else {
            return String::new();
        };
        out += &escaped(before);
        push_hole(&mut out, code[..close].trim());
        rest = &code[close + 1..];
    }
    out + &escaped(rest)
}

/// Adds the insertion of `code` to `out`. One with nothing in it has its place shown: an insertion
/// holds a value.
fn push_hole(out: &mut String, code: &str) {
    out.push_str("@{");
    out.push_str(if code.is_empty() { "…" } else { code });
    out.push('}');
}

/// The binding that handles the event an HTML attribute like `onclick`, or JSX's `onClick`,
/// names: `on:click` (Language specification → Markup → Tags, rule 8).
fn event_attribute(name: &str) -> Option<String> {
    const EVENTS: &[&str] = &[
        "blur", "change", "click", "dblclick", "drag", "drop", "error", "focus", "input", "key",
        "load", "mouse", "pointer", "reset", "scroll", "submit", "touch", "wheel",
    ];
    let event = name.strip_prefix("on")?;
    let camel_case = event.starts_with(|c: char| c.is_ascii_uppercase());
    let is_event = camel_case || EVENTS.iter().any(|known| event.starts_with(known));
    is_event.then(|| format!("on:{}", event.to_ascii_lowercase()))
}
