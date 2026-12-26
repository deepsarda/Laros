//! `Type name`: the pair a parameter, a field, a case's field, a tag's parameter, a variable of
//! `env`, a cookie and a metric are all made of. One written as in another language has one error,
//! and its name is known all the same.

use laros_base::TextRange;
use laros_diagnostics::{
    Change, Diagnostic, Message, NoteId,
    messages::{G008, S199},
};

use crate::SyntaxKind;
use crate::parser::decls::dispatch;
use crate::parser::decls::names::parse_new_name;
use crate::parser::decls::types::parse_type_of_value;
use crate::parser::decls::{
    at_type_start, parse_name_def, parse_name_of, parse_return_type, parse_type_node,
};
use crate::parser::foreign::{
    Place, Takes, pair_at, parse_pair, refuse_declaring_word, report_no_type, void_before_name_at,
};
use crate::parser::{Checkpoint, CompletedMarker, Missing, Parser};

/// Parses the type and the name that stand in `place`. `then_params` where the pair may go on as a
/// function's signature, `void changed(number v)`, whose return type may be `void`. They declare what's
/// called `what`, like a parameter.
pub(super) fn parse_typed_name(p: &mut Parser<'_>, place: Place, then_params: bool, what: &str) {
    if let Some(pair) = pair_at(p, 0, place)
        && !pair.is_in_order(p)
    {
        parse_pair(p, pair);
        return;
    }
    if at_name_with_no_type(p) {
        let name = p.current_range();
        report_no_type(p, name, place.takes());
        parse_name_def(p);
        return;
    }
    if refuse_declaring_word(p) && !at_typed_name_start(p) {
        return;
    }
    if p.at(SyntaxKind::KW_VOID) && !(then_params && p.nth(2) == SyntaxKind::L_PAREN) {
        if void_before_name_at(p, 0).is_none() {
            p.error_expected_here(Missing::After(NoteId::MissingType));
            return;
        }
        let _ = parse_type_of_value(p);
        parse_new_name(p);
        return;
    }
    parse_type_and_name(p, what, place.takes());
}

/// The return type or type at the cursor, one that `takes` allows, and the name after it. Returns where that
/// is, if there's one. They declare what's called `what`.
pub(super) fn parse_type_and_name(
    p: &mut Parser<'_>,
    what: &str,
    takes: Takes,
) -> Option<TextRange> {
    let from = p.checkpoint();
    let kind = if p.at(SyntaxKind::KW_VOID) {
        parse_return_type(p);
        None
    } else {
        let ty = parse_type_node(p);
        if let Some(ty) = ty
            && takes == Takes::TextForm
        {
            refuse_type_of_env(p, ty, from);
        }
        ty.map(|ty| ty.kind(p))
    };
    if p.consumed_since(from) && p.at_broken_string_end() {
        return None; // the name is in the string left open, never on the line below it
    }
    let ty = p.span_since(from);
    if at_item_for_name(p) {
        p.error_expected_here(Missing::NameOf(what));
        return None;
    }
    let is_right = !p.found_mistake_since(from);
    let name = p.at(SyntaxKind::NAME).then(|| p.current_range());
    parse_name_of(p, what);
    let name = name?;
    refuse_question_behind_name(p, kind.zip(ty).filter(|_| is_right));
    Some(name)
}

/// Has one error over the type `ty` of a variable of `env`, read since `from`, if it's none of Laros's: that
/// it has no text form. What its own errors say to write, a `List` or a record, has none either. Only
/// `string | null` keeps its own, whose quick fix writes the `string?` that a variable can have.
fn refuse_type_of_env(p: &mut Parser<'_>, ty: CompletedMarker, from: Checkpoint) {
    let is_about_more_than_null = |error: &Diagnostic| {
        let changes = error.edit.as_ref().map(|edit| &*edit.changes);
        !matches!(changes, Some([Change::Text { text, .. }]) if text == "?")
    };
    let errors = p.errors_since(from, is_about_more_than_null);
    if ty.kind(p) == SyntaxKind::ERROR
        && let (Some(&first), Some(written)) = (errors.first(), p.span_since(from))
    {
        let message: Message = if p.text()[written].ends_with("[]") {
            G008::List { r#type: "List" }.into()
        } else {
            let r#type = p.quote(written);
            G008::Other { r#type }.into()
        };
        p.repeat_errors_since(from);
        p.replace_error(first, message, written);
    }
}

/// Takes the `?` that stands straight behind a name that was read, if there is one, and reports it:
/// TypeScript writes it there. The quick fix moves it behind the type before the name: `ty` is its node's
/// kind and where it stands, for one with no mistake. Gives back whether there was one.
pub(crate) fn refuse_question_behind_name(
    p: &mut Parser<'_>,
    ty: Option<(SyntaxKind, TextRange)>,
) -> bool {
    if !p.at(SyntaxKind::QUESTION) || p.current_break_before() {
        return false;
    }
    let sign = p.current_range();
    let removed = (sign, String::new());
    let changes = match ty {
        Some((SyntaxKind::NULLABLE_TYPE, _)) => Some(vec![removed]),
        Some((SyntaxKind::NAME_TYPE, ty)) => {
            Some(vec![(TextRange::empty(ty.end()), "?".to_owned()), removed])
        }
        // A `?` behind a function's type would be its return type's.
        _ => None,
    };
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    match changes {
        Some(changes) => p.error_with_changes(S199::QuestionMark {}, sign, changes),
        None => p.error_at(S199::QuestionMark {}, sign),
    }
    true
}

/// Whether the item on the line below stands at the cursor, where a typed name goes. A `<` after the
/// first word starts type parameters, as in `f<T>(T a)`, or type arguments, as in
/// `List<string> names`: what stands after its `>` tells.
fn at_item_for_name(p: &mut Parser<'_>) -> bool {
    dispatch::at_item_below(p, &AFTER_A_NAME)
        || (p.current_break_before()
            && p.nth(1) == SyntaxKind::LT
            && !p.nth_break_before(1)
            && p.is_type_then_value_ident())
}

/// What may stand after a typed name on its line, a function's included.
const AFTER_A_NAME: [SyntaxKind; 8] = [
    SyntaxKind::COMMA,
    SyntaxKind::SEMI,
    SyntaxKind::EQ,
    SyntaxKind::L_PAREN,
    SyntaxKind::R_PAREN,
    SyntaxKind::R_BRACE,
    SyntaxKind::COLON,
    SyntaxKind::LT,
];

/// Whether a name stands at the cursor with no type before it: a lowercase name, which no type
/// is, with what follows a name after it. A `.` goes on as a package's type, on the next line too.
fn at_name_with_no_type(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && !p
            .current_text()
            .starts_with(|c: char| c.is_ascii_uppercase())
        && ((p.nth_break_before(1) && p.nth(1) != SyntaxKind::DOT)
            || p.nth(1) == SyntaxKind::EOF
            || (p.nth(1) != SyntaxKind::LT && AFTER_A_NAME.contains(&p.nth(1))))
}

/// Whether a type and a name, however they're written, may start at the cursor.
pub(super) fn at_typed_name_start(p: &mut Parser<'_>) -> bool {
    at_type_start(p) || p.at(SyntaxKind::KW_VOID)
}
