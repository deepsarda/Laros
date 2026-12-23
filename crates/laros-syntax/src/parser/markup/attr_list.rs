//! How a list or a map given to an attribute of an HTML element is written in Laros, for the fix
//! line of `S120`.
//!
//! **No HTML attribute takes a list or a map** (Language specification → Markup → Attributes), so
//! neither goes into `@{ }` as it stands, which would be the next error. The classes that JSX's
//! libraries and Vue take in a list are one text here, and what they take in a map, classes or
//! styles, is a binding for each of its entries.

use std::ops::Range;

use laros_base::FilePath;

use crate::SyntaxKind;
use crate::lexer::quoted_word_end;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::value_in_laros;
use crate::parser::parts::end_of_brackets;

use super::attr_fix::{LEFT_OUT, takes_only_code, text_in_quotes};

/// The attribute `name`, which was given `code`, as Laros writes it, when `code` is a list or a
/// map. Where it isn't the `whole` value, or what it holds can't be shown, a `…` stands for that.
pub(super) fn list_or_map(p: &Parser<'_>, name: &str, code: &str, whole: bool) -> Option<String> {
    let is_map = code.starts_with('{');
    if !is_map && !code.starts_with('[') {
        return None;
    }
    let mut held = Held::new(p.file(), code);
    if whole && end_of_brackets(&mut held.code, 0).is_some_and(|end| end < code.len()) {
        return None; // `[a, b].join(" ")` is what that call gives
    }
    let shown = match (name, is_map) {
        ("class", false) => held.as_classes(p),
        ("class" | "style", true) => held.as_bindings(p, name),
        _ => None,
    };
    let is_binding = takes_only_code(name);
    Some(
        shown
            .filter(|shown| whole && shown.chars().count() <= MOST_SHOWN_CHARS)
            .unwrap_or_else(|| match name {
                "class" | "style" if is_map => format!("{name}:{LEFT_OUT}=@{{{LEFT_OUT}}}"),
                _ if is_binding => format!("{name}=@{{{LEFT_OUT}}}"),
                _ => format!("{name}=\"{LEFT_OUT}\""),
            }),
    )
}

/// The longest advice with everything in it, in characters.
const MOST_SHOWN_CHARS: usize = 200;

/// A list or a map, from its bracket on.
#[derive(Debug)]
struct Held<'a> {
    /// Its code, as a text of its own to read ahead in.
    code: Parser<'a>,
}

impl<'a> Held<'a> {
    fn new(file: &'a FilePath, code: &'a str) -> Self {
        Self {
            code: Parser::new(file, code, false, None),
        }
    }

    /// The items between the brackets, or `None` where one is empty or the brackets don't close.
    fn items(&mut self) -> Option<Vec<Range<usize>>> {
        let mut items = Vec::new();
        let mut start = code_at(&self.code, 0).end;
        let mut at = start;
        loop {
            let token = code_at(&self.code, at);
            at = match token.kind {
                SyntaxKind::L_PAREN
                | SyntaxKind::L_BRACKET
                | SyntaxKind::L_BRACE
                | SyntaxKind::AT_BRACE => end_of_brackets(&mut self.code, token.start)?,
                SyntaxKind::EOF => return None,
                _ => token.end,
            };
            let closes = matches!(token.kind, SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE);
            if !closes && token.kind != SyntaxKind::COMMA {
                continue;
            }
            let is_empty = self.written(start..token.start).is_empty();
            // Nothing stands after the last `,`, which is no item.
            if !(closes && is_empty) {
                items.push(start..token.start);
            }
            if closes {
                return (!items.is_empty()).then_some(items);
            }
            if is_empty {
                return None;
            }
            start = token.end;
        }
    }

    fn written(&self, range: Range<usize>) -> &'a str {
        self.code.text()[range].trim()
    }

    fn token(&self, token: Ahead) -> &'a str {
        self.written(token.start..token.end)
    }

    /// `class="card @{size}"` for `["card", size]`. `None` when an item isn't a class by itself.
    fn as_classes(&mut self, p: &Parser<'_>) -> Option<String> {
        let items = self.items()?;
        let classes = items
            .into_iter()
            .map(|item| class_text(p, self.written(item)));
        let classes = classes.collect::<Option<Vec<_>>>()?;
        let text = format!("\"{}\"", classes.join(" "));
        p.attribute_value(&text)?;
        Some(format!("class={text}"))
    }

    /// `class:done=@{a} class:late=@{b}` for `{ done: a, late: b }`, with `name` before each `:`.
    /// `None` when an entry can't be written so.
    fn as_bindings(&mut self, p: &Parser<'_>, name: &str) -> Option<String> {
        let mut names = Vec::new();
        let mut bindings = Vec::new();
        for entry in self.items()? {
            let (key, value) = self.entry(entry)?;
            let key = if name == "style" {
                css_name(&key)
            } else {
                key.text
            };
            let value = value_in_code(value)?;
            let holds_others = matches!(
                p.kind_of_inserted(&value)?,
                SyntaxKind::LIST_EXPR | SyntaxKind::MAP_EXPR
            );
            if holds_others {
                return None;
            }
            names.push(format!("{name}:{key}"));
            bindings.push(format!("{name}:{key}=@{{{value}}}"));
        }
        let written = bindings.join(" ");
        (p.attributes_in(&written)? == names).then_some(written)
    }

    /// The key and the value of the map's `entry`. In JavaScript a name alone is both.
    fn entry(&self, entry: Range<usize>) -> Option<(Key, &'a str)> {
        let first = code_at(&self.code, entry.start);
        let written = self.token(first);
        let key = match first.kind {
            SyntaxKind::STRING_CLOSE => Key {
                text: unquoted_key(written)?.to_owned(),
                is_quoted: true,
            },
            kind if kind == SyntaxKind::NAME || kind.is_reserved_keyword() => Key {
                text: written.to_owned(),
                is_quoted: false,
            },
            _ => return None,
        };
        if first.kind == SyntaxKind::NAME && written == self.written(entry.clone()) {
            return Some((key, written));
        }
        let colon = code_at(&self.code, first.end);
        let is_pair = colon.kind == SyntaxKind::COLON && colon.end <= entry.end;
        is_pair.then(|| (key, self.written(colon.end..entry.end)))
    }
}

/// The key of a map's entry.
#[derive(Debug)]
struct Key {
    text: String,
    is_quoted: bool,
}

/// What a key in quotes says, when it's written out in them.
fn unquoted_key(quoted: &str) -> Option<&str> {
    let mut chars = quoted.chars();
    chars.next();
    chars.next_back();
    let inside = chars.as_str();
    let can_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':');
    (!inside.is_empty() && inside.chars().all(can_name)).then_some(inside)
}

/// The CSS name of the property that the `key` of a map of styles sets: `font-size` for
/// `fontSize`. One in quotes is written as CSS has it.
fn css_name(key: &Key) -> String {
    if key.is_quoted {
        return key.text.clone();
    }
    let mut name = String::new();
    for c in key.text.chars() {
        if c.is_ascii_uppercase() {
            name.push('-');
        }
        name.push(c.to_ascii_lowercase());
    }
    name
}

/// `item`, of a list of classes, in the text of a `class`: a string is its text, and a name or a
/// member is a hole. `None` for any other code, like `a && "b"`, and for text that isn't right.
fn class_text(p: &Parser<'_>, item: &str) -> Option<String> {
    let is_member = |kind| matches!(kind, SyntaxKind::PATH_EXPR | SyntaxKind::FIELD_EXPR);
    if p.kind_of_inserted(item).is_some_and(is_member) {
        return Some(format!("@{{{item}}}"));
    }
    let has_hole = item.contains("${") && !item.starts_with('`');
    if !is_one_string(p, item) || has_hole || item.contains(['\\', '\n']) {
        return None;
    }
    let text = text_in_quotes(p, item);
    (!text.contains(LEFT_OUT)).then_some(text)
}

/// Whether `code` is one string, in whatever quotes.
fn is_one_string(p: &Parser<'_>, code: &str) -> bool {
    let string = code_at(&Parser::new(p.file(), code, false, None), 0);
    string.kind == SyntaxKind::STRING_CLOSE && string.end == code.len()
}

/// `value` as Laros's code has it: a string in single quotes gets double ones.
fn value_in_code(value: &str) -> Option<String> {
    if quoted_word_end(value, 0) == Some(value.len()) {
        return value_in_laros(value);
    }
    Some(value.to_owned())
}
