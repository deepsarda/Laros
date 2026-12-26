//! `Type name`: the pair a parameter, a field, a case's field, a tag's parameter, a variable of
//! `env`, a cookie and a metric are all made of. One written as in another language has one error,
//! and its name is known all the same.

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S199};

use crate::SyntaxKind;
use crate::parser::decls::dispatch;
use crate::parser::decls::names::parse_new_name;
use crate::parser::decls::types::{DeclaredType, parse_type_before_name, parse_type_of_value};
use crate::parser::decls::{at_type_start, parse_name_def, parse_name_of, parse_return_type};
use crate::parser::foreign::{
    Place, Takes, in_laros, pair_at, parse_pair, refuse_declaring_word, report_no_type,
    void_before_name_at,
};
use crate::parser::{Missing, Parser};

/// A name that was read, and its type.
pub(super) struct TypedName {
    pub(super) name: TextRange,
    /// Where its type is, if it has one that a value can have.
    ty: Option<TextRange>,
    /// The type as Laros writes it, where it's written another way.
    laros: Option<String>,
}

impl TypedName {
    fn with_no_type(name: TextRange) -> Self {
        Self {
            name,
            ty: None,
            laros: None,
        }
    }

    /// Its type, as a message writes it: with none written, the one the error about that has.
    pub(super) fn type_text(&self, p: &Parser<'_>) -> String {
        match (&self.laros, self.ty) {
            (Some(laros), _) => laros.clone(),
            (None, Some(ty)) => in_laros(p, ty).text,
            (None, None) => "string".to_owned(),
        }
    }
}

/// Parses the type and the name that stand in `place`, and returns them if there's a name.
/// `then_params` where the pair may
/// go on as a function's signature, `void changed(number v)`, whose return type may be `void`. They
/// declare what's called `what`, like a parameter.
pub(super) fn parse_typed_name(
    p: &mut Parser<'_>,
    place: Place,
    then_params: bool,
    what: &str,
) -> Option<TypedName> {
    if let Some(pair) = pair_at(p, 0, place)
        && !pair.is_in_order(p)
    {
        let read = parse_pair(p, pair);
        return Some(TypedName {
            name: read.name,
            ty: None,
            laros: read.ty,
        });
    }
    if at_name_with_no_type(p) {
        let name = p.current_range();
        let example = format!("string {}", p.current_text());
        report_no_type(p, name, example);
        parse_name_def(p);
        return Some(TypedName::with_no_type(name));
    }
    if refuse_declaring_word(p) && !at_typed_name_start(p) {
        return None;
    }
    if p.at(SyntaxKind::KW_VOID) && !(then_params && p.nth(2) == SyntaxKind::L_PAREN) {
        if void_before_name_at(p, 0).is_none() {
            p.error_expected_here(Missing::After(NoteId::MissingType));
            return None;
        }
        let _ = parse_type_of_value(p, "");
        return parse_new_name(p).map(TypedName::with_no_type);
    }
    parse_type_and_name(p, place.takes(), what)
}

/// The return type or type at the cursor, one that the place `takes`, and the name after it, returned if
/// there's a name. They declare what's called `what`.
pub(super) fn parse_type_and_name(
    p: &mut Parser<'_>,
    takes: Takes,
    what: &str,
) -> Option<TypedName> {
    let from = p.checkpoint();
    let (kind, laros) = if p.at(SyntaxKind::KW_VOID) {
        parse_return_type(p);
        (None, None)
    } else {
        let declared = parse_type_before_name(p, "", takes);
        declared.map_or((None, None), |DeclaredType { node, laros }| {
            (Some(node.kind(p)), laros)
        })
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
    Some(TypedName { name, ty, laros })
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
