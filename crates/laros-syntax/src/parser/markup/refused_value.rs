//! What the error of an attribute's refused value says (`S120`; Language specification → Markup →
//! Attributes), by how the value is written: in braces with no `@`, in other quotes than Laros's, or in
//! none.

use laros_base::TextRange;
use laros_diagnostics::{Message, messages::S120};

use crate::lexer::range_usize;
use crate::parser::Parser;

use super::is_component;
use super::names_in_braces::{name_as_value, names_in};

/// A refused value as the parser read it.
#[derive(Debug)]
pub(super) struct RefusedValue<'a> {
    /// The file's text.
    text: &'a str,
    pub(super) start: usize,
    pub(super) end: usize,
    /// Where each `{…}` or `@{…}` in it starts and ends, its braces included.
    pub(super) braces: Vec<(usize, usize)>,
    /// Something in it isn't closed on its line, or it starts with a comment, so what was meant isn't all
    /// there.
    pub(super) is_broken: bool,
}

/// What a quick fix writes in the place of a refused value.
#[derive(Debug)]
enum Fix {
    Safe(String),
    /// Something else may have been meant.
    NotSafe(String),
}

impl<'a> RefusedValue<'a> {
    pub(super) const fn new(text: &'a str, start: usize) -> Self {
        Self {
            text,
            start,
            end: start,
            braces: Vec::new(),
            is_broken: false,
        }
    }

    pub(super) fn range(&self) -> TextRange {
        range_usize(self.start, self.end)
    }

    pub(super) fn written(&self) -> &'a str {
        &self.text[self.start..self.end]
    }

    /// The value in its braces with an `@` in front, `@{name}`, if it's in braces that lack that, closed or
    /// not: `{name}`, or with another language's sign in front, `${name}`.
    fn with_at_sign(&self) -> Option<String> {
        let braces = self.written().trim_start_matches(['$', '#']);
        let is_all = self.braces.first().is_none_or(|&(_, end)| end == self.end);
        (is_all && braces.starts_with('{')).then(|| format!("@{braces}"))
    }

    /// [`Self::with_at_sign`] where all of the value is there. What it holds may have a mistake of its own,
    /// which comes next.
    pub(super) fn as_insertion(&self) -> Option<String> {
        let is_whole = |right: &String| !self.is_broken && right != "@{}";
        self.with_at_sign().filter(is_whole)
    }

    /// Whether it was most likely meant as a text on the tag named `tag`, as `/blog/@{name}` is: code has
    /// other signs, and one for a component is no number.
    fn looks_like_text(&self, tag: &str) -> bool {
        let written = self.written();
        let is_sign = |c| "-_./:#%?&=@{}".contains(c);
        !matches!(written, "true" | "false" | "null")
            && !(is_component(tag) && written.parse::<f64>().is_ok())
            && !written.starts_with(['=', '@'])
            && written.chars().all(|c| c.is_alphanumeric() || is_sign(c))
    }
}

/// Reports `value`, of the attribute `name` on the tag named `tag`.
pub(super) fn report_refused_value(
    p: &mut Parser<'_>,
    tag: &str,
    name: TextRange,
    value: &RefusedValue<'_>,
) {
    let name = &p.text()[name];
    let written = value.written();
    let (message, fix) = if let Some(words) = words_for_quotes(written) {
        in_other_quotes(name, words, written)
    } else if value.with_at_sign().is_some() {
        // No attribute of HTML takes a list or a map, so an `@` in front wouldn't mend it.
        let is_in_vain = |right: &String| {
            !is_component(tag) && (right.starts_with("@{[") || right.starts_with("@{{"))
        };
        let right = value.as_insertion().filter(|right| !is_in_vain(right));
        (S120::Braces {}.into(), right.map(Fix::Safe))
    } else if !value.braces.is_empty() && names_in(written, 0, written.len()).next().is_some() {
        (S120::ValueInAText {}.into(), text_with_values(written))
    } else {
        let is_text = !takes_only_code(name) && value.looks_like_text(tag);
        let fix = is_text.then(|| Fix::NotSafe(format!("\"{written}\"")));
        (S120::NoQuotes {}.into(), fix)
    };
    let range = value.range();
    match fix.filter(|_| !value.is_broken) {
        Some(Fix::Safe(right)) => p.error_with_fix(message, range, right),
        Some(Fix::NotSafe(right)) => p.error_with_unsafe_fix(message, range, range, right),
        None => p.error_at(message, range),
    }
}

/// What the error of a value `written` in other quotes, which its message calls `words`, says, and what its
/// quick fix writes. **Double quotes alone would be the next mistake where the value holds a name in
/// braces**, or where the attribute `name` takes only code.
fn in_other_quotes(name: &str, words: &'static str, written: &str) -> (Message, Option<Fix>) {
    // Without its closing quote, there's nothing to be sure of.
    let closes = ['\'', '`', '“', '”', '‘', '’', '"'];
    let mut inside = written.chars();
    inside.next();
    let Some(inside) = inside.as_str().strip_suffix(closes) else {
        let message = if takes_only_code(name) {
            S120::CodeInQuotes { name, words }.into()
        } else {
            S120::SingleQuotes { words }.into()
        };
        return (message, None);
    };
    let value = name_as_value(inside);
    let as_value = value.map(|name| Fix::NotSafe(format!("@{{{name}}}")));
    if takes_only_code(name) {
        (S120::CodeInQuotes { name, words }.into(), as_value)
    } else if let Some(name) = value {
        (S120::NameInSingleQuotes { words, name }.into(), as_value)
    } else if inside.contains("${") || names_in(inside, 0, inside.len()).next().is_some() {
        (S120::ValueInAText {}.into(), text_with_values(inside))
    } else {
        let right = in_double_quotes(inside).map(Fix::Safe);
        (S120::SingleQuotes { words }.into(), right)
    }
}

/// What a message calls the quotes that `written` starts with, when Laros has none of them.
fn words_for_quotes(written: &str) -> Option<&'static str> {
    match written.chars().next()? {
        '\'' => Some("single quotes"),
        '`' => Some("backticks"),
        '“' | '”' | '‘' | '’' => Some("curly quotes"),
        _ => None,
    }
}

/// `text` in double quotes, with each name in braces in it as the name's value, `@{name}`. JavaScript's
/// template string may hold any code, so there's none for that.
fn text_with_values(text: &str) -> Option<Fix> {
    let mut out = String::new();
    let mut at = 0;
    for name in names_in(text, 0, text.len()) {
        out += &format!("{}@{{{}}}", &text[at..name.start], name.name);
        at = name.end;
    }
    let right = in_double_quotes(&(out + &text[at..]));
    right.filter(|_| !text.contains("${")).map(Fix::NotSafe)
}

/// `text` in double quotes. None for one that has a `"` itself, which would end it there.
fn in_double_quotes(text: &str) -> Option<String> {
    (!text.contains('"')).then(|| format!("\"{text}\""))
}

/// Whether the attribute `name` takes a value of the code, never a text: an event, or a binding (Language
/// specification → Markup → Bindings).
pub(super) fn takes_only_code(name: &str) -> bool {
    name.starts_with("on:") || name.starts_with("class:") || matches!(name, "field" | "ref" | "key")
}
