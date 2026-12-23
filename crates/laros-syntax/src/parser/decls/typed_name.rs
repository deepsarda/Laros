//! `Type name`: the pair a parameter, a field, a case's field, a tag's parameter, a variable of
//! `env`, a cookie and a metric are all made of, and the three ways it's written wrong that say
//! what was meant: no type, the type after the name as in TypeScript, and `void`.

use std::borrow::Cow;

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::decls::dispatch;
use crate::parser::decls::foreign_types::{allowing_null, names_in_laros};
use crate::parser::decls::foreign_words::refuse_word_before_type;
use crate::parser::decls::names::parse_new_name;
use crate::parser::decls::types::{parse_reported_type, parse_type_in_a_mistake};
use crate::parser::decls::{at_type_start, parse_name_def, parse_return_type};
use crate::parser::lines::first_line_of;
use crate::parser::{Checkpoint, Parser, note};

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
    pub(super) fn type_text<'a>(&'a self, p: &Parser<'a>) -> Cow<'a, str> {
        match (&self.laros, self.ty) {
            (Some(laros), _) => laros.into(),
            (None, Some(ty)) => {
                let written = &p.text()[ty];
                names_in_laros(written).map_or_else(|| written.into(), Cow::from)
            }
            (None, None) => "string".into(),
        }
    }
}

/// Parses a type and a name, and returns them if there's a name. `then_params` where the pair may
/// go on as a function's signature, `void changed(number v)`, whose return type may be `void`.
pub(super) fn parse_typed_name(p: &mut Parser<'_>, then_params: bool) -> Option<TypedName> {
    let from = p.checkpoint();
    refuse_word_before_type(p);
    if name_before_type_at(p, 0).is_some() {
        return Some(parse_name_then_type(p, from));
    }
    if at_name_with_no_type(p) {
        let name = p.current_range();
        if !p.found_mistake_since(from) {
            report_no_type(p, name);
        }
        parse_name_def(p);
        return Some(TypedName::with_no_type(name));
    }
    if p.at(SyntaxKind::KW_VOID) && !(then_params && p.nth(2) == SyntaxKind::L_PAREN) {
        return parse_void_name(p);
    }
    let said = p.found_mistake_since(from);
    parse_type_and_name(p, said)
}

/// The return type or type at the cursor, and the name after it, returned if there's a name. `said`
/// if an error before it wrote it out as it's meant, so how it's written isn't a second one.
pub(super) fn parse_type_and_name(p: &mut Parser<'_>, said: bool) -> Option<TypedName> {
    let from = p.checkpoint();
    let laros = if p.at(SyntaxKind::KW_VOID) {
        parse_return_type(p);
        None
    } else if said {
        parse_type_in_a_mistake(p)
    } else {
        parse_reported_type(p).and_then(|(_, laros)| laros)
    };
    if p.consumed_since(from) && p.at_broken_string_end() {
        return None; // the name is in the string left open, never on the line below it
    }
    let ty = p.span_since(from);
    if at_item_for_name(p) {
        p.error_expected_here(note(NoteId::AName));
        return None;
    }
    let name = parse_new_name(p)?;
    Some(TypedName { name, ty, laros })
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

/// Whether `name: Type` or `name?: Type` stands at lookahead token `n`: where its type is.
pub(super) fn name_before_type_at(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    if p.nth(n) != SyntaxKind::NAME {
        return None;
    }
    let colon = n + 1 + usize::from(p.nth(n + 1) == SyntaxKind::QUESTION);
    let written = p.nth(colon) == SyntaxKind::COLON
        && matches!(
            p.nth(colon + 1),
            SyntaxKind::NAME
                | SyntaxKind::KW_STRING
                | SyntaxKind::KW_NUMBER
                | SyntaxKind::KW_BOOLEAN
                | SyntaxKind::KW_NEVER
                | SyntaxKind::L_PAREN
        );
    written.then_some(colon + 1)
}

/// `name: Type`, as one error over it, unless one was found since `before`. The name and the type
/// both stay in the tree, so what uses the name still finds it.
fn parse_name_then_type(p: &mut Parser<'_>, before: Checkpoint) -> TypedName {
    let from = p.checkpoint();
    let name = p.current_range();
    parse_name_def(p);
    let err = p.start();
    let optional = p.eat(SyntaxKind::QUESTION);
    p.bump(); // `:`
    err.complete(p, SyntaxKind::ERROR);
    let type_start = p.checkpoint();
    let mut laros = parse_type_in_a_mistake(p);
    let ty = p.span_since(type_start);
    if optional && let Some(ty) = ty {
        let written = laros.as_deref().unwrap_or(&p.text()[ty]);
        laros = Some(allowing_null(written));
    }
    let typed = TypedName { name, ty, laros };
    if !p.found_mistake_since(before)
        && let Some(whole) = p.span_since(from)
    {
        let order = format!("{} {}", typed.type_text(p), &p.text()[name]);
        report_type_after(p, whole, order);
    }
    typed
}

/// Reports `whole`, a type written after the name it's for, whose own order is `order`.
pub(super) fn report_type_after(p: &mut Parser<'_>, whole: TextRange, order: String) {
    let quoted = first_line_of(p.text(), whole);
    p.error_at(
        Code::S104,
        whole,
        [p.quote(quoted), Arg::Text(order.into())],
    );
}

/// Reports that `name` has no type before it.
fn report_no_type(p: &mut Parser<'_>, name: TextRange) {
    let example = format!("string {}", &p.text()[name]);
    p.error_at(
        Code::S103,
        name,
        [p.quote(name), note(NoteId::Type), Arg::Text(example.into())],
    );
}

/// `void name`, whose type is an error node: the name has none.
fn parse_void_name(p: &mut Parser<'_>) -> Option<TypedName> {
    if p.nth(1) != SyntaxKind::NAME || p.nth_break_before(1) {
        p.error_expected_here(note(NoteId::AType));
        return None;
    }
    let void = p.current_range();
    let name = p.nth_range(1);
    p.error_at(Code::S102, void, [p.quote(name)]);
    let err = p.start();
    p.bump(); // `void`
    err.complete(p, SyntaxKind::ERROR);
    parse_name_def(p);
    Some(TypedName::with_no_type(name))
}

/// Whether a type and a name, however they're written, may start at the cursor.
pub(super) fn at_typed_name_start(p: &mut Parser<'_>) -> bool {
    at_type_start(p) || p.at(SyntaxKind::KW_VOID)
}
