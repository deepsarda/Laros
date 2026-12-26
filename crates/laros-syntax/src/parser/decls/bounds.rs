//! What a bound or a default of a type parameter written as in another language is told to be (Language
//! specification → Types → Generics, rule 2): `<T extends Named>` and `<T: Named>` are a function's `where T
//! is Named`, and anything else that's declared has no bounds.

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S020, S198},
};

use crate::parser::decls::params::remove_it;
use crate::parser::decls::script_function::TypeParams;
use crate::parser::foreign::{quote_line, written_in};
use crate::parser::{Parser, quoted, token};

/// Reports the bounds of `params`, which belong to the function whose parameters end before the cursor, with
/// a `)` where they're `closed`. The quick fix writes them there. Not one that isn't the name of an
/// interface, like `extends { id: string }`, nor with a `where` there already.
pub(super) fn refuse_limits_of_function(p: &mut Parser<'_>, params: &TypeParams<'_>, closed: bool) {
    let refused: Vec<_> = params
        .iter()
        .filter_map(|param| Some((param.name, param.refused?)))
        .collect();
    let Some(&(name, first)) = refused.first() else {
        return;
    };
    if p.text()[first].starts_with('=') {
        // A default, which Laros has none of.
        p.error_leftover_to_remove(first);
        return;
    }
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
    let removed = refused.iter().map(|&(name, refused)| {
        let from_name = TextRange::new(name.end(), refused.end());
        (from_name, String::new())
    });
    let clause = format!(" where {}", limits.join(", "));
    let added = (TextRange::empty(close.end()), clause);
    let changes: Vec<_> = removed.chain([added]).collect();
    p.error_with_changes(message, first, changes);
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

/// Reports the bounds of `params`, which belong to the record, the union or the component called
/// `name`: it has none.
pub(super) fn refuse_bounds(p: &mut Parser<'_>, params: &TypeParams<'_>, name: Option<TextRange>) {
    let mut refused = params.refused();
    let Some(first) = refused.next() else {
        return;
    };
    let is_one = refused.next().is_none() && params.is_closed;
    let fix = match name {
        Some(name) if !is_one => {
            let right = format!("{}{}", &p.text()[name], params.names());
            written_in(NoteId::WriteType, right)
        }
        _ => remove_it(p, first),
    };
    let found = quoted(quote_line(p, first));
    p.error_at(
        S020::WithAdvice {
            expected: token(">"),
            found,
            fix,
        },
        first,
    );
}
