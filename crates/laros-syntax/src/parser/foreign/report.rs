//! The one error for a type and a name written as in another language.

use laros_base::TextRange;
use laros_diagnostics::{
    messages::{S102, S104, S151},
    words,
};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::colon_eq::report_colon_value;
use crate::parser::foreign::names::is_foreign_null;
use crate::parser::foreign::pair::{After, Pair, Word, go_together};
use crate::parser::foreign::type_at::{Form, TypeAt, tokens_range};
use crate::parser::foreign::types_behind::{report_no_type, report_type_behind};

/// Reports the `void` that stands as the type of the value called `name`.
pub(crate) fn report_void(p: &mut Parser<'_>, void: TextRange, name: TextRange) {
    p.error_at(
        S102 {
            name: p.quote(name),
        },
        void,
    );
}

/// Reports what's wrong with `pair`, once: the first word that's none of a declaration's, then how its
/// modifiers stand, then a `void`, then where its type stands.
pub(super) fn report_pair(p: &mut Parser<'_>, pair: Pair) {
    let name = p.nth_range(pair.name);
    for n in 0..pair.words {
        if matches!(pair.word(p, n), Some(Word::Declares | Word::Unknown)) {
            report_word_before(p, pair, pair.start + n);
            return;
        }
    }
    if report_modifiers(p, pair) {
        return;
    }
    let behind = match pair.after {
        After::Type(ty) => Some(ty),
        _ => None,
    };
    let mut types = [pair.ty, behind].into_iter().flatten();
    if let Some(void) = types.find(|ty| ty.form == Form::Void) {
        let void = void.range(p);
        report_void(p, void, name);
        return;
    }
    match (pair.ty, behind) {
        (Some(ty), Some(behind)) => report_type_twice(p, pair, ty, behind),
        _ if pair.after == After::ColonValue => report_colon_value(p, pair),
        (None, Some(behind)) => {
            let is_optional = p.nth(pair.name + 1) == SyntaxKind::QUESTION;
            report_type_behind(p, name, behind, is_optional);
        }
        _ => report_no_type(p, name, pair.place.takes()),
    }
}

/// Reports the word at lookahead token `n`, which stands before the type or the name of `pair` and is none
/// of Laros's: `let`, `auto`, `readonly`. One that no language is known to have there is left over, or a type
/// is missing.
fn report_word_before(p: &mut Parser<'_>, pair: Pair, n: usize) {
    let (word, at) = (p.nth_text(n), p.nth_range(n));
    let places = [words::Place::Statement, words::Place::Declaration];
    let known = places
        .into_iter()
        .find(|&place| words::row(word, place).is_some());
    if let Some(place) = known {
        p.error_of_word(word, place, at);
    } else if pair.ty.is_some() {
        p.error_leftover_to_remove(at);
    } else {
        let name = p.nth_range(pair.name);
        report_no_type(p, name, pair.place.takes());
    }
}

/// Reports the modifiers of `pair`, if they don't go together or stand in another order than Laros's, and
/// gives back whether they do.
fn report_modifiers(p: &mut Parser<'_>, pair: Pair) -> bool {
    let modifiers = pair.modifiers(p);
    if pair.late > 0 {
        let late = tokens_range(p, pair.name - pair.late, pair.name);
        p.error_leftover_to_remove(late);
        return true;
    }
    if go_together(&modifiers) {
        return false;
    }
    let mut at = |is: fn(Word) -> bool| {
        let n = modifiers.iter().position(|&word| is(word))?;
        Some(p.nth_range(pair.start + n))
    };
    let changes = at(|word| word == Word::Mut);
    let Some(other) = at(|word| word != Word::Mut) else {
        // `mut mut`
        let whole = tokens_range(p, pair.start, pair.start + pair.words);
        p.error_leftover_to_remove(whole);
        return true;
    };
    let word = p.quote(other);
    let is_followed = matches!(modifiers.first(), Some(Word::Url | Word::Local));
    let takes_mut = modifiers
        .iter()
        .any(|word| matches!(word, Word::Url | Word::Local));
    match changes {
        None => {
            let after = (TextRange::empty(other.end()), " mut".to_owned());
            p.error_with_changes(S151::Url { word }, other, [after]);
        }
        Some(changes) if takes_mut && !is_followed => {
            let whole = changes.cover(other);
            let right = format!("{} mut", &p.text()[other]);
            p.error_with_fix(S151::Order { word }, whole, right);
        }
        Some(changes) => {
            let whole = changes.cover(other);
            let right = p.text()[other].to_owned();
            if &p.text()[other] == "source" {
                p.error_with_fix(S151::Source { word }, whole, right);
            } else {
                p.error_with_fix(S151::Derived { word }, whole, right);
            }
        }
    }
    true
}

/// Reports `pair`, with the type `ty` in front of its name and one `behind` that too: `number a: number`.
/// The quick fix takes the second one out.
fn report_type_twice(p: &mut Parser<'_>, pair: Pair, ty: TypeAt, behind: TypeAt) {
    let whole = tokens_range(p, ty.start, behind.end);
    let right = tokens_range(p, ty.start, pair.name + 1);
    let behind = TextRange::new(right.end(), whole.end());
    let right = p.quote(right);
    p.error_with_changes(S104::Twice { right }, whole, [(behind, String::new())]);
}

/// The one-token value `written` as Laros writes it, so a message never writes what has an error of
/// its own: `null` for `undefined` or `nil`, and double quotes. `None` for quoted text that they'd change.
pub(crate) fn value_in_laros(written: &str) -> Option<String> {
    if is_foreign_null(written) {
        return Some("null".to_owned());
    }
    if written.starts_with('.') {
        return Some(format!("0{written}"));
    }
    let Some(inside) = written.strip_prefix(['\'', '`']) else {
        return Some(written.to_owned());
    };
    let inside = inside.strip_suffix(['\'', '`'])?;
    (!inside.contains(['"', '$', '\\'])).then(|| format!("\"{inside}\""))
}
