//! What another language says of a type parameter where it's declared (Language specification → Types →
//! Generics, rule 2): `<T extends Named>` and `<T: Named>` are a function's `where T is Named`, and nothing
//! else that's declared has limits.

use laros_base::TextRange;
use laros_diagnostics::messages::S198;

use crate::SyntaxKind;
use crate::name_case::starts_uppercase;
use crate::parser::Parser;
use crate::parser::decls::script_function::skip_to;
use crate::parser::parts::end_of_type;

/// A type parameter's name, and what stands behind it: its limit.
type Limit = (TextRange, TextRange);

/// The limits that stand in a `< >`.
#[derive(Debug, Default)]
pub(super) struct Limits {
    pub(super) all: Vec<Limit>,
    /// Whether the `>` stands behind the last type parameter.
    pub(super) is_closed: bool,
}

/// Takes the limit at the cursor, behind a type parameter's name, as an error node, if one stands there. So it
/// does with a type to start with, `<T = string>`, which has its error here.
pub(super) fn skip_limit(p: &mut Parser<'_>) -> Option<TextRange> {
    let is_word = p.at(SyntaxKind::NAME) && matches!(p.current_text(), "extends" | "implements");
    let is_default = p.at(SyntaxKind::EQ);
    if !(is_word || is_default || matches!(p.current(), SyntaxKind::COLON | SyntaxKind::KW_IS)) {
        return None;
    }
    let from = p.checkpoint();
    let ty = p.nth_offset(1);
    let mut end = end_of_type(p, ty);
    if end.next.kind == SyntaxKind::EQ {
        end = end_of_type(p, end.next.end);
    }
    skip_to(p, end.last);
    let written = p.span_since(from)?;
    if is_default {
        p.error_leftover_to_remove(written);
        return None;
    }
    Some(written)
}

/// The changes that take out `limits`.
fn taken_out(limits: &[Limit]) -> impl Iterator<Item = (TextRange, String)> {
    let behind_name = |&(name, limit): &Limit| TextRange::new(name.end(), limit.end());
    limits
        .iter()
        .map(move |limit| (behind_name(limit), String::new()))
}

/// Reports the `limits` of a record, a union or a component.
pub(super) fn refuse_limits_elsewhere(p: &mut Parser<'_>, limits: &Limits) {
    if let Some(&(name, first)) = limits.all.first() {
        let name = p.quote(name);
        p.error_with_changes(S198::LimitElsewhere { name }, first, taken_out(&limits.all));
    }
}

/// Reports the `limits` of the function whose parameters end before the cursor, with a `)` where they're
/// `closed`. The quick fix writes them there. Not one that isn't the name of an interface, like
/// `extends { id: string }`, nor with a `where` there already.
pub(super) fn refuse_limits_of_function(p: &mut Parser<'_>, limits: &Limits, closed: bool) {
    let Some(&(name, first)) = limits.all.first() else {
        return;
    };
    let message = S198::Limit {
        name: p.quote(name),
    };
    let parts = limits.all.iter().map(|&(name, limit)| {
        let interface = interface_in(&p.text()[limit])?;
        Some(format!("{} is {interface}", &p.text()[name]))
    });
    let parts: Option<Vec<_>> = parts.collect();
    let is_free = closed && limits.is_closed && !p.at_contextual_kw("where");
    let close = p.last_token_range().filter(|_| is_free);
    if let (Some(parts), Some(close)) = (parts, close) {
        let clause = format!(" where {}", parts.join(", "));
        let added = (TextRange::empty(close.end()), clause);
        p.error_with_changes(message, first, taken_out(&limits.all).chain([added]));
    } else {
        p.error_at(message, first);
    }
}

/// The one interface that `bound` names: `Named` in `extends Named`, `: Named` and `is Named`.
fn interface_in(bound: &str) -> Option<&str> {
    let words = [":", "extends ", "implements ", "is "];
    let named = words.iter().find_map(|word| bound.strip_prefix(word))?;
    let named = named.trim();
    let is_name = starts_uppercase(named)
        && named
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'));
    is_name.then_some(named)
}
