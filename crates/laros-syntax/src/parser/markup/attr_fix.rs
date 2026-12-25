//! How an attribute's refused value (`S120`) is written in Laros: the fix line's code, written
//! out from the person's own.
//!
//! **What the fix line shows can be written as it stands**: code in it has been read back
//! (`parser/read_back.rs`). Where the value isn't whole, or its code has a mistake of its own, a `…`
//! stands for it, and the line shows the form alone: `items=@{…}`.

use crate::SyntaxKind;
use crate::lexer::{holds_hole, quoted_word_end};
use crate::parser::Parser;

use super::attr_list::list_or_map;
use super::braces::{as_text, name_as_value, names_in};
use super::quoted_value::follows_a_value;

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
    /// Each `{` in it closes on its line.
    pub(super) whole: bool,
    /// It has white space inside brackets, as `[a, b]` has: a list or a call.
    pub(super) spaced: bool,
    /// It has a `(` or a `[` that doesn't close on its line: what stands after it there is no part
    /// of it.
    pub(super) left_open: bool,
    /// That bracket closes on a later line of the tag, so there's more of the value.
    pub(super) goes_on: bool,
    /// It starts with a comment, `/* … */` or one left open, which holds no value.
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
            whole: true,
            spaced: false,
            left_open: false,
            goes_on: false,
            comment: false,
        }
    }

    fn written(&self) -> &'a str {
        &self.text[self.start..self.end]
    }

    /// Whether it's the parameters of a handler with spaces in it, `on:click=() => save()`, which
    /// goes on after them.
    fn is_before_arrow(&self) -> bool {
        let rest = self.text[self.end..].trim_start_matches(' ');
        rest.starts_with("=>")
    }

    /// The code it holds when it's one pair of braces: JSX's `{x}`, or `${x}` or `#{x}`.
    fn in_one_pair(&self) -> Option<&'a str> {
        let &[(open, close)] = self.braces.as_slice() else {
            return None;
        };
        let is_alone = close == self.end && matches!(&self.text[self.start..open], "" | "$" | "#");
        is_alone.then(|| held(self.text, (open, close)))
    }

    /// Whether brackets in it make it code: a list, `[a, b]`, or a call, `f(a, b)`. In
    /// `color:rgb(1, 2, 3)` they're text.
    fn brackets_hold_code(&self) -> bool {
        let before = self.written().split(['(', '[']).next().unwrap_or_default();
        (self.spaced || self.left_open) && is_path(before)
    }

    /// Whether the code it was meant to be goes on after it, so nobody can write it out.
    fn is_cut(&self) -> bool {
        !self.whole || (self.left_open && self.brackets_hold_code()) || self.is_before_arrow()
    }
}

/// The attribute as Laros writes it.
#[derive(Debug)]
pub(super) struct Right {
    /// The whole attribute, `alt="Logo"`, with `…` for a value that can't be shown.
    pub(super) text: String,
    /// The value alone, when a quick fix can write it.
    pub(super) edit: Option<Edit>,
}

/// What a quick fix writes in the place of a refused value.
#[derive(Debug)]
pub(super) struct Edit {
    pub(super) value: String,
    /// Whether it's certain that this was meant, so that `laros fix` may write it.
    pub(super) is_safe: bool,
}

/// Stands in the fix line for a value, or a part of one, that can't be shown.
pub(super) const LEFT_OUT: &str = "…";

/// What a refused value was most likely meant to be.
#[derive(Debug, PartialEq, Eq)]
enum Meant {
    /// Text, as it goes between the double quotes.
    Text(String),
    /// Code, as it goes in `@{ }`.
    Code(String),
    /// What an event does: a function, or the code of one.
    Handler(String),
}

/// Whether the tag named `tag` shows a component, whose attributes set its props.
pub(super) fn is_component(tag: &str) -> bool {
    tag.starts_with(|c: char| c.is_ascii_uppercase())
}

/// How `value`, of the attribute `name` on the tag `tag`, is written in Laros.
pub(super) fn written_right(p: &Parser<'_>, tag: &str, name: &str, value: &Value<'_>) -> Right {
    let on_component = is_component(tag);
    let event = event_attribute(name).filter(|_| !on_component);
    let written_name = name;
    let name = match event.as_deref().unwrap_or(name) {
        // React's names, which no HTML attribute has.
        "className" if !on_component => "class",
        "htmlFor" if !on_component => "for",
        name => name,
    };
    let meant = meant_by(p, value, name, on_component);
    if let Meant::Code(code) = &meant
        && !on_component
        && let Some(text) = list_or_map(p, name, code, !value.is_cut())
    {
        return Right { text, edit: None };
    }
    // A quick fix changes the value alone, which isn't all there is to do for `className`.
    let certain = certain_text(p, value).filter(|_| name == written_name);
    let mut edit = None;
    let written = match meant {
        Meant::Text(text) => {
            let is_whole = value.whole && !value.goes_on;
            let shown = shown(&text).filter(|_| is_whole).unwrap_or(LEFT_OUT);
            edit = certain.map(|text| {
                let right = with_values(text);
                Edit {
                    value: format!("\"{right}\""),
                    // A name in braces may be text as well.
                    is_safe: right == text,
                }
            });
            format!("\"{shown}\"")
        }
        Meant::Code(code) => {
            let whole = shown(&code).filter(|_| !value.is_cut());
            let right = whole.filter(|code| p.kind_of_inserted(code).is_some());
            let written = format!("@{{{}}}", right.unwrap_or(LEFT_OUT));
            // In quotes, a name in braces may be text as well.
            edit = certain.filter(|_| right.is_some()).map(|_| Edit {
                value: written.clone(),
                is_safe: false,
            });
            written
        }
        Meant::Handler(code) => {
            let whole = shown(&code).filter(|_| !value.is_cut());
            let right = whole.and_then(|code| as_handler(p, code));
            let form = if takes_parameters(&code, value.is_before_arrow()) {
                LEFT_OUT
            } else {
                "() => …"
            };
            format!("@{{{}}}", right.as_deref().unwrap_or(form))
        }
    };
    Right {
        text: format!("{name}={written}"),
        edit,
    }
}

/// `written` when the fix line has room for it.
fn shown(written: &str) -> Option<&str> {
    const MAX_SHOWN_CHARS: usize = 60;
    let fits = !written.contains(['\n', '\r']) && written.chars().count() <= MAX_SHOWN_CHARS;
    fits.then_some(written)
}

/// The text in the quotes of `value`, when that's certain to be what was meant, and to read as itself
/// in double ones there. A `"`, an `@{` or a `${` in it would read as something else. A `=` before the
/// closing `"` would make that the quote of another value, where an attribute follows with no space.
/// And in the hole of a string, the `"` that a `“` is closed by may be the string's own.
fn certain_text<'a>(p: &Parser<'_>, value: &Value<'a>) -> Option<&'a str> {
    let written = value.written();
    let text = unquoted(written);
    let is_certain = value.quoted
        && !written.starts_with('`')
        && !text.contains('"')
        && !holds_hole(text)
        && (!text.ends_with('=') || follows_a_value(&value.text[value.end..]))
        && !(written.ends_with('"') && p.in_one_line_hole());
    is_certain.then_some(text)
}

/// `code` as an `on:` attribute takes it: a function as it is, and what one does, like a call,
/// inside a function. `None` when it has an error either way.
fn as_handler(p: &Parser<'_>, code: &str) -> Option<String> {
    let is_function = matches!(
        p.kind_of_inserted(code),
        Some(
            SyntaxKind::LAMBDA_EXPR
                | SyntaxKind::PATH_EXPR
                | SyntaxKind::FIELD_EXPR
                | SyntaxKind::INDEX_EXPR
                | SyntaxKind::PAREN_EXPR
                | SyntaxKind::IF_EXPR
                | SyntaxKind::MATCH_EXPR
        )
    );
    if is_function {
        return Some(code.to_owned());
    }
    let in_function = format!("() => {code}");
    p.kind_of_inserted(&in_function).map(|_| in_function)
}

/// Whether `code` is a function that names a parameter: `(e) => save(e)`, or its part before the
/// `=>`. Its form can't be `() => …`, which leaves the parameter out.
fn takes_parameters(code: &str, is_before_arrow: bool) -> bool {
    let Some((parameters, _)) = code
        .split_once("=>")
        .or(is_before_arrow.then_some((code, "")))
    else {
        return false;
    };
    let parameters = parameters.trim();
    let inner = parameters
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'));
    match inner {
        Some(inner) => !inner.trim().is_empty() && !inner.contains(['(', ')']),
        None => !parameters.is_empty() && is_path(parameters),
    }
}

/// Whether `value` was meant as text or as code. Braces hold code, and so does what follows an
/// `@`, a handler, a `true`, a `false` or a `null`, a list or a call with spaces in it, and what's
/// given to a binding like `class:done`. On a component, a number, a list and a call are code too,
/// as its props have types, and so is a list of classes. Anything else is text, as HTML reads it.
fn meant_by(p: &Parser<'_>, value: &Value<'_>, name: &str, on_component: bool) -> Meant {
    let written = value.written();
    let is_handler = name.starts_with("on:") || event_attribute(name).is_some();
    // A `//` with nothing after it opens a comment.
    if value.comment || written == "//" {
        return if is_handler {
            Meant::Handler(String::new())
        } else if takes_only_code(name) {
            Meant::Code(String::new())
        } else {
            Meant::Text(LEFT_OUT.to_owned())
        };
    }
    if value.quoted {
        return if is_handler && !on_component {
            let inner = unquoted(written);
            let code = name_as_value(inner).unwrap_or_else(|| statement(inner));
            Meant::Handler(code.to_owned())
        } else {
            meant_in_quotes(p, written)
        };
    }
    if let Some(code) = value.in_one_pair() {
        let is_quoted = quoted_word_end(code, 0) == Some(code.len()) && !code.contains('\\');
        return if is_handler || code.starts_with("()") {
            Meant::Handler(statement(code).to_owned())
        } else if is_quoted {
            meant_in_quotes(p, code)
        } else {
            Meant::Code(statement(code).to_owned())
        };
    }
    if !value.braces.is_empty() && !is_handler {
        return Meant::Text(with_holes(p, value));
    }
    // The `=` of a `==` typed for one is no part of it.
    let bare = written.trim_start_matches(['@', '=']).trim_end_matches('}');
    // A quote with no other: the one that's there is the fix's.
    let bare = bare.trim_matches(['"', '\'', '`', '“', '”']);
    if is_handler || bare.starts_with("()") {
        let code = bare.trim_start_matches(['$', '#', '{']);
        return Meant::Handler(statement(code).to_owned());
    }
    let is_number = bare.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.'))
        && bare.parse::<f64>().is_ok();
    let is_call = bare
        .split_once('(')
        .is_some_and(|(called, _)| !called.is_empty() && is_path(called) && bare.ends_with(')'));
    let is_code = written.starts_with('@')
        // One left open, which is no hole: `{x>hi`.
        || written.trim_start_matches(['$', '#']).starts_with('{')
        || written.ends_with('}')
        || written.contains("=>")
        || written.ends_with("()")
        || value.brackets_hold_code()
        || value.is_before_arrow()
        || matches!(bare, "true" | "false" | "null")
        || takes_only_code(name)
        || (bare.starts_with('[') && (on_component || name == "class"))
        || (on_component && (is_number || is_call));
    if is_code {
        // The code in a `{` that nothing closes.
        let held = bare.trim_start_matches(['$', '#']).strip_prefix('{');
        let code = held.filter(|_| !value.whole).unwrap_or(bare);
        Meant::Code(code.trim().to_owned())
    } else if bare.is_empty() {
        Meant::Text(LEFT_OUT.to_owned())
    } else {
        Meant::Text(escaped(bare))
    }
}

/// What the value `quoted`, in quotes of whatever kind, was meant to be: its text, or the value of the name
/// that's all there is in it, in braces.
fn meant_in_quotes(p: &Parser<'_>, quoted: &str) -> Meant {
    // JavaScript's backticks make a text of a `${name}` too.
    let is_text = quoted.starts_with("`$");
    match name_as_value(unquoted(quoted)).filter(|_| !is_text) {
        Some(name) => Meant::Code(name.to_owned()),
        None => Meant::Text(text_in_quotes(p, quoted)),
    }
}

/// Whether `text` could be the name of what's called: letters, digits, `_` and `.` alone. None is
/// one too, before the `[` of a list.
fn is_path(text: &str) -> bool {
    let is_part = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
    text.chars().all(is_part)
}

/// Whether the attribute `name` is a binding that takes a value of the code, never a text
/// (Language specification → Markup → Bindings).
pub(super) fn takes_only_code(name: &str) -> bool {
    name.starts_with("class:") || matches!(name, "field" | "ref" | "key")
}

/// `code` without the `;` that ends a JavaScript statement.
fn statement(code: &str) -> &str {
    code.trim_end_matches(';').trim()
}

/// The code in the braces at `braces`: what stands between that one pair, whose own braces, a
/// map's or a handler's, are part of it.
fn held(text: &str, (open, close): (usize, usize)) -> &str {
    let braces = text[open..close].trim_start_matches('@');
    let after_open = braces.strip_prefix('{').unwrap_or(braces);
    after_open.strip_suffix('}').unwrap_or(after_open).trim()
}

/// What stands between the quotes, of whatever kind, that `quoted` starts and ends with.
fn unquoted(quoted: &str) -> &str {
    let mut chars = quoted.chars();
    chars.next();
    chars.next_back();
    chars.as_str()
}

/// The text in the quotes of `quoted`, as it goes between double ones. Left out when it holds an `@{`
/// whose code isn't right.
pub(super) fn text_in_quotes(p: &Parser<'_>, quoted: &str) -> String {
    let inner = unquoted(quoted);
    if !inner.contains("@{") {
        return of_template(p, inner);
    }
    let text = escaped(inner);
    let is_right =
        shown(&text).is_some_and(|text| p.attribute_value(&format!("\"{text}\"")).is_some());
    if is_right { text } else { LEFT_OUT.to_owned() }
}

/// Text as it goes between double quotes, where a `"` would end it.
fn escaped(text: &str) -> String {
    text.replace('"', "&quot;")
}

/// `text`, between other quotes, with each name in braces in it as it goes between double ones: as a value,
/// `@{name}`. Behind a `\` and letters, as in a pattern's `\p{L}`, the braces are most likely text.
fn with_values(text: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    for name in names_in(text, 0, text.len()) {
        out += &text[at..name.start];
        if name.is_likely_text {
            out += &as_text(&text[name.start..name.end]);
        } else {
            out += &format!("@{{{}}}", name.name);
        }
        at = name.end;
    }
    out + &text[at..]
}

/// Text with code in it, `/blog/${slug}`, with each hole written `@{…}`. Left out when a `\` stands before
/// one: it may write the braces as text.
fn with_holes(p: &Parser<'_>, value: &Value<'_>) -> String {
    let mut out = String::new();
    let mut at = value.start;
    for &(open, close) in &value.braces {
        let before = value.text[at..open].trim_end_matches(['$', '#']);
        if before.ends_with('\\') {
            return LEFT_OUT.to_owned();
        }
        out += &escaped(before);
        push_hole(p, &mut out, held(value.text, (open, close)));
        at = close;
    }
    out + &escaped(&value.text[at..value.end])
}

/// The text of a JavaScript template or a string, `a ${x} b`, with each `${…}` written `@{…}`. Left out
/// when one is never closed, or has a `\` in front: what was meant is a guess.
fn of_template(p: &Parser<'_>, inner: &str) -> String {
    let mut out = String::new();
    let mut rest = inner;
    while let Some((before, code)) = rest.split_once("${") {
        if before.ends_with('\\') {
            return LEFT_OUT.to_owned();
        }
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
            return LEFT_OUT.to_owned();
        };
        out += &escaped(&with_values(before));
        push_hole(p, &mut out, code[..close].trim());
        rest = &code[close + 1..];
    }
    out + &escaped(&with_values(rest))
}

/// Adds the insertion of `code` to `out`, with a `…` for code that can't be shown.
fn push_hole(p: &Parser<'_>, out: &mut String, code: &str) {
    let right = shown(code).filter(|code| p.kind_of_inserted(code).is_some());
    out.push_str("@{");
    out.push_str(right.unwrap_or(LEFT_OUT));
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
