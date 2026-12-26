//! The one error for a type and a name written as in another language.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S102, S104, S151, S152},
    words,
};

use crate::SyntaxKind;
use crate::name_case::name_of_value;
use crate::parser::foreign::colon_eq::report_colon_value;
use crate::parser::foreign::laros_type::{Lacked, LarosType};
use crate::parser::foreign::names::is_foreign_null;
use crate::parser::foreign::pair::{After, Pair, Word, go_together};
use crate::parser::foreign::type_at::{Form, TypeAt, tokens_range};
use crate::parser::foreign::types_behind::{report_no_type, report_type_behind};
use crate::parser::foreign::undeclared::{Takes, in_text_form, report_undeclared};
use crate::parser::lines::first_line_of;
use crate::parser::{Parser, note};
use crate::replaced_globals::Replacement;

/// Reports the type written in `range` as TypeScript writes it, which Laros writes as `ty`.
/// `declaration` is the whole declaration in Laros, where the type has a name after it.
pub(super) fn report_type(
    p: &mut Parser<'_>,
    range: TextRange,
    ty: &LarosType,
    declaration: Option<String>,
    takes: Takes,
) {
    if report_undeclared(p, range, ty, ty.text.clone(), takes) {
        return;
    }
    let fix = if let Some(in_text) = in_text_form(ty, &ty.text, takes) {
        written_in(NoteId::WriteTypeWithTextForm, in_text)
    } else {
        match declaration.filter(|_| ty.holds_anything) {
            Some(declaration) => what_to_write(Some(ty), declaration),
            // Only the reader knows the type that's meant.
            None if ty.holds_anything => written_in(NoteId::WriteTypeAsIn, ty.text.clone()),
            None => what_to_write(Some(ty), ty.text.clone()),
        }
    };
    let written = quote_line(p, range);
    p.error_at(
        S152 {
            found: written,
            fix,
        },
        range,
    );
}

/// The first line of the text in `range`.
pub(crate) fn quote_line(p: &Parser<'_>, range: TextRange) -> Arg {
    p.quote(first_line_of(p.text(), range))
}

/// `advice` with `right`, the code it says to write.
pub(crate) fn written_in(advice: NoteId, right: String) -> Arg {
    Arg::Note(advice, [Arg::Text(right.into())].into())
}

/// The advice to write `right`, a declaration with the type `ty`. Where a type of any value was in
/// that, `right` has one that may be meant, and [what else it lacks](what_type_to_write) can wait.
fn what_to_write(ty: Option<&LarosType>, right: String) -> Arg {
    match ty {
        None => written_in(NoteId::WriteType, right),
        Some(ty) if ty.holds_anything => written_in(NoteId::NoTypeForAnyValueBefore, right),
        Some(ty) => what_type_to_write(ty, right),
    }
}

/// The advice to write `right`, which has the type `ty` or is that. Where Laros has none for a part
/// of it, it says so: a `…` stands for one of React's or a JavaScript global, with [what a use of
/// that one is told](crate::replaced_js_global).
pub(super) fn what_type_to_write(ty: &LarosType, right: String) -> Arg {
    let (name, instead) = match &ty.lacks {
        Some(Lacked::Global { name, instead }) => (name.as_str(), *instead),
        Some(Lacked::OfReact) => return written_in(NoteId::WriteWithNoneOfReact, right),
        None if ty.has_example => return written_in(NoteId::WriteTypeAsIn, right),
        None => return written_in(NoteId::WriteType, right),
    };
    let (right, name) = (Arg::Text(right.into()), Arg::Text(name.into()));
    match instead {
        Replacement::Use(instead) => {
            let args = [right, name, note(instead)];
            Arg::Note(NoteId::WriteAndUse, args.into())
        }
        Replacement::Nothing => Arg::Note(NoteId::WriteWithNothingFor, [right, name].into()),
    }
}

/// Reports the `void` that stands as the type of the value called `name`.
pub(crate) fn report_void(p: &mut Parser<'_>, void: TextRange, name: TextRange) {
    p.error_at(
        S102 {
            name: p.quote(name),
        },
        void,
    );
}

/// Reports what's wrong with `pair`, once: a type that has to be declared, then the first word that's none
/// of a declaration's, then how its modifiers stand, then a `void`, then where its type stands. `ty` is that
/// as Laros writes it.
pub(super) fn report_pair(p: &mut Parser<'_>, pair: Pair, ty: Option<&LarosType>) {
    let name = p.nth_range(pair.name);
    if let (Some(ty), Some(end)) = (ty, pair.end())
        && ty.needs_declaration()
    {
        let whole = tokens_range(p, pair.start, end);
        let example = format!("{} {}", ty.text, name_of_value(&p.text()[name]));
        report_undeclared(p, whole, ty, example, pair.place.takes());
        return;
    }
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
