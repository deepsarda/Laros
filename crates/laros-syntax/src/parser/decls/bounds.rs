//! What a bound or a default of a type parameter, and a `where`, written as in another language,
//! are told to be (Language specification → Types → Generics, rule 2): `<T extends Named>` and `<T:
//! Named>` are a function's `where T is Named`, and anything else that's declared has no bounds.

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S020};

use crate::parser::decls::params::remove_it;
use crate::parser::decls::script_function::{TypeParams, skip_to, where_clause_at};
use crate::parser::foreign::{quote_line, written_in};
use crate::parser::{Parser, quoted, token};

/// Reports the bounds of `params`, which belong to a function whose `header` in Laros is this.
pub(super) fn refuse_bounds_of_function(
    p: &mut Parser<'_>,
    params: &TypeParams<'_>,
    header: String,
) {
    if let Some(first) = params.refused().next() {
        let found = quoted(quote_line(p, first));
        let fix = written_in(NoteId::WriteType, header);
        p.error_at(
            S020::WithAdvice {
                expected: token(">"),
                found,
                fix,
            },
            first,
        );
    }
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

/// Reads the bounds at the cursor, after the word `where` of the declaration called `declared`,
/// when they're written as in Rust, Kotlin or C#, `T: Named`, joined as in TypeScript, `T is Named
/// & Comparable`, or listed, `T is Named, Comparable`, with one error that writes them all. Returns
/// whether they were.
pub(super) fn parse_bounds_of_others(
    p: &mut Parser<'_>,
    word: TextRange,
    declared: Option<TextRange>,
) -> bool {
    let Some(clause) = where_clause_at(p, word.end().into(), declared) else {
        return false;
    };
    skip_to(p, clause.end);
    let right = clause.in_laros();
    let fix = if right.is_empty() {
        let end = p.last_token_range().map_or(word.end(), TextRange::end);
        remove_it(p, TextRange::new(word.start(), end))
    } else {
        written_in(NoteId::WriteType, right)
    };
    let found = quoted(p.quote(clause.sign));
    p.error_at(
        S020::WithAdvice {
            expected: token(&clause.meant),
            found,
            fix,
        },
        clause.sign,
    );
    true
}
