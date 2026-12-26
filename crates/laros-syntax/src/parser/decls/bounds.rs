//! What another language says of a type parameter where it's declared (Language specification → Types →
//! Generics, rule 2): `<T extends Named>` and `<T: Named>` are a function's `where T is Named`, and nothing
//! else that's declared has limits.

use laros_base::TextRange;
use laros_diagnostics::messages::S198;

use crate::parser::Parser;
use crate::parser::decls::script_function::TypeParams;

/// A type parameter's name, and what stands behind it: its limit.
type Limit = (TextRange, TextRange);

/// The limits of `params`, the first one alone and all of them. A default in front of them, which Laros has
/// none of, has its error here instead.
fn limits_of(p: &mut Parser<'_>, params: &TypeParams<'_>) -> Option<(Limit, Vec<Limit>)> {
    let written = params.iter();
    let limits: Vec<_> = written
        .filter_map(|param| Some((param.name, param.refused?)))
        .collect();
    let first = *limits.first()?;
    if p.text()[first.1].starts_with('=') {
        p.error_leftover_to_remove(first.1);
        return None;
    }
    Some((first, limits))
}

/// The changes that take out `limits`.
fn taken_out(limits: &[Limit]) -> impl Iterator<Item = (TextRange, String)> {
    let behind_name = |&(name, limit): &Limit| TextRange::new(name.end(), limit.end());
    limits
        .iter()
        .map(move |limit| (behind_name(limit), String::new()))
}

/// Reports the limits of `params`, which belong to a record, a union or a component.
pub(super) fn refuse_limits_elsewhere(p: &mut Parser<'_>, params: &TypeParams<'_>) {
    if let Some(((name, first), limits)) = limits_of(p, params) {
        let name = p.quote(name);
        p.error_with_changes(S198::LimitElsewhere { name }, first, taken_out(&limits));
    }
}

/// Reports the limits of `params`, which belong to the function whose parameters end before the cursor, with
/// a `)` where they're `closed`. The quick fix writes them there. Not one that isn't the name of an
/// interface, like `extends { id: string }`, nor with a `where` there already.
pub(super) fn refuse_limits_of_function(p: &mut Parser<'_>, params: &TypeParams<'_>, closed: bool) {
    let Some(((name, first), refused)) = limits_of(p, params) else {
        return;
    };
    let message = S198::Limit {
        name: p.quote(name),
    };
    let limits: Option<Vec<_>> = refused
        .iter()
        .map(|&(name, refused)| {
            let interface = interface_in(&p.text()[refused])?;
            Some(format!("{} is {interface}", &p.text()[name]))
        })
        .collect();
    let close = p.last_token_range().filter(|_| closed && params.is_closed);
    let (Some(limits), Some(close)) = (limits, close) else {
        p.error_at(message, first);
        return;
    };
    if p.at_contextual_kw("where") {
        p.error_at(message, first);
        return;
    }
    let clause = format!(" where {}", limits.join(", "));
    let added = (TextRange::empty(close.end()), clause);
    p.error_with_changes(message, first, taken_out(&refused).chain([added]));
}

/// The one interface that `bound` names: `Named` in `extends Named`, `: Named` and `is Named`.
fn interface_in(bound: &str) -> Option<&str> {
    let words = [":", "extends ", "implements ", "is "];
    let named = words.iter().find_map(|word| bound.strip_prefix(word))?;
    let named = named.trim();
    let is_name = named.starts_with(|c: char| c.is_ascii_uppercase())
        && named
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'));
    is_name.then_some(named)
}
