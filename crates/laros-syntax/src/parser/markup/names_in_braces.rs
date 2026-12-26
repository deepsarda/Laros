//! Names in braces that lack their `@`, `{name}` or `{{ user.name }}`, in page text and in an attribute's value.
//!
//! **In a value they're the only braces that are a mistake**: any other brace between its quotes is text, as in
//! JSON or in `[0-9]{4}` (Language specification → Markup → Text, rule 1).

use laros_base::TextRange;
use laros_diagnostics::messages::{S120, S191};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;

use super::refused_value::takes_only_code;

/// The name in `text`, which a value has in its quotes, when that's nothing but a name in braces, as in
/// `value="{count}"`: what's meant is the name's value. In any other, braces are text.
pub(super) fn name_as_value(text: &str) -> Option<&str> {
    let (name, len) = name_in_braces(text)?;
    (len == text.len()).then_some(name)
}

/// A name in braces, in the text of a value.
#[derive(Debug, Clone, Copy)]
pub(super) struct NameInBraces<'a> {
    pub(super) name: &'a str,
    /// Where the braces start and end.
    pub(super) start: usize,
    pub(super) end: usize,
}

/// The names in braces in `text`, of a quoted value, from byte `from` to byte `to`. A `{` behind an `@` or a
/// `\` of its own belongs to a hole or an escape, so it's none of them. Of two `\`, the first escapes the
/// second.
pub(super) fn names_in(
    text: &str,
    from: usize,
    to: usize,
) -> impl Iterator<Item = NameInBraces<'_>> {
    let mut at = from;
    std::iter::from_fn(move || {
        while let Some(brace) = text[at..to].find('{') {
            let start = at + brace;
            at = start + 1;
            let before = &text[..start];
            let escapes = before.len() - before.trim_end_matches('\\').len();
            if escapes.is_multiple_of(2)
                && !before.ends_with('@')
                && let Some((name, len)) = name_in_braces(&text[start..to])
            {
                at = start + len;
                let end = at;
                return Some(NameInBraces { name, start, end });
            }
        }
        None
    })
}

/// Reports the `names` in braces in the value at `value`, its double quotes included, of the attribute at
/// `attribute`. **Where the attribute takes only code, the quotes are the mistake**, so that's one error,
/// however many names there are.
pub(super) fn report_names_in_value(
    p: &mut Parser<'_>,
    attribute: TextRange,
    value: TextRange,
    names: &[NameInBraces<'_>],
) {
    let attribute = &p.text()[attribute];
    // What to write in place of a value that's nothing but this name.
    let as_value = |it: &NameInBraces<'_>| {
        let is_alone = value == range_usize(it.start - 1, it.end + 1);
        is_alone.then(|| format!("@{{{}}}", it.name))
    };
    if takes_only_code(attribute) {
        let (name, words) = (attribute, "double quotes");
        let message = S120::CodeInQuotes { name, words };
        match names.first().map(as_value) {
            Some(Some(right)) => p.error_with_unsafe_fix(message, value, value, right),
            Some(None) => p.error_at(message, value),
            None => {}
        }
        return;
    }
    for it in names {
        let (name, braces) = (it.name, range_usize(it.start, it.end));
        if let Some(right) = as_value(it) {
            p.error_with_unsafe_fix(S191::WholeValue { name }, braces, value, right);
        } else {
            let right = format!("@{{{name}}}");
            p.error_with_unsafe_fix(S191::Name { name }, braces, braces, right);
        }
    }
}

/// The name, or the path of names, that's alone in the braces at the start of `text`, one pair or two, and
/// the length of it all: `{user.name}`, `{{ name }}`.
pub(super) fn name_in_braces(text: &str) -> Option<(&str, usize)> {
    let (open, close) = if text.starts_with("{{") {
        ("{{", "}}")
    } else {
        ("{", "}")
    };
    let blanks = [' ', '\t'];
    let inner = text.strip_prefix(open)?.trim_start_matches(blanks);
    let is_in_path = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
    let len = inner.find(|c| !is_in_path(c))?;
    let (path, after) = inner.split_at(len);
    let rest = after.trim_start_matches(blanks).strip_prefix(close)?;
    let is_name = |part: &str| {
        !part.is_empty()
            && !part.starts_with(|c: char| c.is_ascii_digit())
            && !SyntaxKind::from_keyword(part).is_reserved_keyword()
    };
    let is_path = path.split('.').all(is_name);
    is_path.then_some((path, text.len() - rest.len()))
}
