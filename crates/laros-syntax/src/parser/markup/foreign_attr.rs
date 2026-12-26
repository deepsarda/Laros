//! Attributes as React, Vue, Svelte and HTML write them: `onClick={save}`, `@click="save"`, `{...props}`.
//! Each is one error, which says what Laros has (`rows/attributes.rs` of the words table).
//!
//! **The table is asked only where the grammar has failed**: at a [refused value](RefusedValue), and at a
//! character that starts no attribute. With a value that's right, as in `v-if="open"`, only type checking can tell that
//! there's no attribute of that name.

use laros_base::TextRange;
use laros_diagnostics::words::{self, Place, QuickFix};

use crate::SyntaxKind;
use crate::lexer::starts_at_keyword;
use crate::parser::Parser;

use super::attr::{AttrEnd, read_refused_value};
use super::is_component;
use super::refused_value::RefusedValue;

/// How `{...props}` passes on all attributes at once, as React and Svelte have it.
const SPREAD: &str = "{...props}";

/// Whether the cursor is at an attribute that no name of Laros's starts: Vue's `@click="save"` or
/// `:class="name"`, or `{...props}`.
pub(super) fn at_foreign_attribute(p: &mut Parser<'_>) -> bool {
    match p.current() {
        SyntaxKind::ATTR_TEXT => {
            let name = p.current_range();
            let sign = p.text()[name].strip_prefix(['@', ':']);
            sign.is_some_and(|word| word.starts_with(|c: char| c.is_ascii_alphabetic()))
                && p.text()[usize::from(name.end())..].starts_with('=')
                && !starts_at_keyword(p.text(), name.start().into())
        }
        SyntaxKind::L_BRACE => {
            let inside = &p.text()[p.current_range().end().into()..];
            inside.trim_start().starts_with("...")
        }
        _ => false,
    }
}

/// Parses [such an attribute](at_foreign_attribute), on the tag named `tag`, as one error. With Vue's signs,
/// the name is wrong whatever the value is.
pub(super) fn parse_foreign_attribute(p: &mut Parser<'_>, tag: &str) -> AttrEnd {
    let attribute = p.start();
    let first = p.current_range();
    let is_vues = p.at(SyntaxKind::ATTR_TEXT);
    if is_vues {
        p.bump(); // `@click`
        p.bump(); // `=`
    }
    let value = p.current_range();
    let is_apart = usize::from(value.start()) > p.offset();
    let end = match p.current() {
        SyntaxKind::STRING_OPEN | SyntaxKind::AT_BRACE | SyntaxKind::L_BRACE => {
            if p.skip_tag_unit() {
                AttrEnd::Refused
            } else {
                AttrEnd::CutAtLine
            }
        }
        // Nothing stands behind the `=`.
        SyntaxKind::GT | SyntaxKind::SLASH_GT | SyntaxKind::EOF => AttrEnd::Refused,
        _ if is_apart => AttrEnd::Refused,
        _ => read_refused_value(p, tag).1,
    };
    let whole = attribute.span(p).unwrap_or(first);
    p.cover(whole);
    if is_vues {
        let name = &p.text()[first];
        p.error_of_word(name, Place::Attribute, first);
    } else {
        p.error_of_word(SPREAD, Place::Attribute, whole);
    }
    attribute.complete(p, SyntaxKind::ERROR);
    if end == AttrEnd::CutAtLine {
        p.note_broken_string(value);
    }
    end
}

/// Reports the attribute at `name` on the tag named `tag`, whose `value` is refused, if its name is another
/// language's. Its value goes with it, and so the quick fix writes both. Returns whether it is one.
pub(super) fn report_foreign_name(
    p: &mut Parser<'_>,
    tag: &str,
    name: TextRange,
    value: &RefusedValue<'_>,
) -> bool {
    let text = p.text();
    let written = &text[name];
    let whole = name.cover(value.range());
    let event = event_of_react(written);
    // An attribute of a component is one of its parameters, whatever its name is.
    if is_component(tag) && event.is_none() {
        return false;
    }
    if written == "style" && value.written().starts_with("{{") {
        p.error_of_word("style={{ … }}", Place::Attribute, whole);
        return true;
    }
    let Some(row) = words::row(written, Place::Attribute) else {
        return false;
    };
    let right = match (written, event) {
        ("className", _) => "class".to_owned(),
        ("htmlFor", _) => "for".to_owned(),
        // The browser's name for it.
        ("onDoubleClick", _) => "on:dblclick".to_owned(),
        // "An event of your own component keeps its name".
        (_, Some(event)) if is_component(tag) => {
            let (first, rest) = event.split_at(1);
            format!("on:{}{rest}", first.to_ascii_lowercase())
        }
        (_, Some(event)) => format!("on:{}", event.to_ascii_lowercase()),
        _ => String::new(),
    };
    let has_fix = row.row().quick_fix == QuickFix::Own;
    let value = value.as_insertion(p).filter(|_| has_fix);
    let change = value.map(|value| (whole, format!("{right}={value}")));
    match change {
        Some(change) => p.error_of_word_with_changes(written, Place::Attribute, name, [change]),
        None => p.error_of_word(written, Place::Attribute, name),
    }
    true
}

/// The event that `name` handles, as React writes it: the `Click` of `onClick`.
fn event_of_react(name: &str) -> Option<&str> {
    let event = name.strip_prefix("on")?;
    event
        .starts_with(|c: char| c.is_ascii_uppercase())
        .then_some(event)
}
