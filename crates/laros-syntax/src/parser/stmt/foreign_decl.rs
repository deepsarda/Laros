//! A declaration written as in another language, in a body or at a file's top level: `let x = 3`,
//! `type User = { … }`, `enum Color { Red, Green }`, `class User { … }`, `int x = 3`,
//! `int f() { … }`, `const f = () => …` (Language specification → Declarations).
//!
//! Each is one error at its first word, which says what to write here. None of the words is a
//! keyword, so one only starts a declaration with a name after it on its line, and with what the
//! other language writes next: a value, a call or an assignment of that name reads as ever. A type's
//! declaration is read in [`foreign_type`](crate::parser::stmt::foreign_type).

use laros_diagnostics::messages::S156;

use crate::SyntaxKind;
use crate::parser::foreign::{Stands, is_declaring_word};
use crate::parser::parts::{self, Names};
use crate::parser::stmt::decl::ValueSite;
use crate::parser::stmt::foreign_call::{foreign_value_at, parse_foreign_value};
use crate::parser::stmt::foreign_type::{foreign_type_at, parse_foreign_type};
use crate::parser::stmt::{
    StmtList, decl, foreign_function, misread, parse_foreign_function, several,
};
use crate::parser::{Parser, decls};

/// Reads the declaration at the cursor that's written as in another language, if one stands there,
/// into the node open around it, and returns that node's kind. A value is still a `VALUE_DECL`, and
/// a function kept in a constant a `FUNCTION_DECL`, so its name is declared; anything else is an
/// error node through its end.
pub(crate) fn parse_foreign_declaration(p: &mut Parser<'_>, site: ValueSite) -> Option<SyntaxKind> {
    parse_in_list(p, site, StmtList::Code)
}

/// [`parse_foreign_declaration`] in a body's list of kind `list`: where a body produces markup, a
/// line of words is text.
pub(super) fn parse_in_list(
    p: &mut Parser<'_>,
    site: ValueSite,
    list: StmtList,
) -> Option<SyntaxKind> {
    if let Some(class) = decls::class_at(p, None) {
        decls::parse_class(p, &class);
        return Some(SyntaxKind::ERROR);
    }
    if let Some(ty) = foreign_type_at(p) {
        parse_foreign_type(p, ty);
        return Some(SyntaxKind::ERROR);
    }
    if let Some(several) = several::several_at(p, site) {
        several::parse_several(p, several);
        return Some(SyntaxKind::ERROR);
    }
    let words = decls::words_before_constant(p);
    if let Some(function) = decls::constant_function_at(p, words) {
        decls::parse_constant_function(p, words, function);
        return Some(SyntaxKind::FUNCTION_DECL);
    }
    if let Some(declaration) = foreign_value_at(p, site) {
        parse_foreign_value(p, declaration);
        return Some(SyntaxKind::ERROR);
    }
    if let Some(value) = parts_value_at(p, words) {
        parse_value_in_parts(p, words, value);
        return Some(SyntaxKind::ERROR);
    }
    if misread::is_another_statement(p, site) {
        return None;
    }
    if let Some(function) = foreign_function::at_statement(p) {
        parse_foreign_function(p, function, " { … }");
        return Some(SyntaxKind::ERROR);
    }
    let misread = misread::misread_at(p, site, list)?;
    if let Some(several) = several::several_of(p, misread) {
        several::parse_several(p, several);
        return Some(SyntaxKind::ERROR);
    }
    let stands = Stands::here(p, list);
    Some(misread::parse_misread(p, misread, site, stands))
}

/// Whether a declaration written as in another language stands at the cursor in a list of
/// statements.
pub(super) fn at_foreign_declaration(p: &mut Parser<'_>) -> bool {
    foreign_type_at(p).is_some()
        || several::several_at(p, ValueSite::Body).is_some()
        || is_constant_of_javascript_at(p, 0)
        || decls::words_before_constant(p) > 0
        || foreign_value_at(p, ValueSite::Body).is_some()
        || (!misread::is_another_statement(p, ValueSite::Body)
            && (foreign_function::at_statement(p).is_some()
                || misread::misread_at(p, ValueSite::Body, StmtList::Code).is_some()))
}

/// Whether a [foreign declaration](at_foreign_declaration) stands at the cursor that has its error at
/// its first word, like `class A { }`, `void f() { }` and `let x = 1`, and not at a value's type.
pub(super) fn at_foreign_word(p: &mut Parser<'_>) -> bool {
    at_foreign_declaration(p)
        && (foreign_type_at(p).is_some()
            || is_declaring_word(p, 0)
            || decls::words_before_constant(p) > 0
            || foreign_function::at_statement(p).is_some())
}

/// The declaration of a value taken apart.
#[derive(Debug, Clone, Copy)]
struct ValueInParts {
    /// Where the value starts. There's none yet in `const { a }: Props`, as while it's being typed.
    value: Option<usize>,
}

/// The value taken apart at lookahead token `n`, if one is: `const { a, b } = c` or
/// `let [a, b]: string[] = c`.
fn parts_value_at(p: &mut Parser<'_>, n: usize) -> Option<ValueInParts> {
    let open = n + 1;
    if !is_declaring_word(p, n) || p.nth_is_contiguous_with_prev(open) || !parts::opens_at(p, open)
    {
        return None;
    }
    let value = parts::value_after(p, open);
    (value.is_some() || parts::awaits_value(p, open)).then_some(ValueInParts { value })
}

/// Whether a constant that JavaScript alone has a form for stands at lookahead token `n`: one that
/// keeps a function, or that takes a value apart.
pub(crate) fn is_constant_of_javascript_at(p: &mut Parser<'_>, n: usize) -> bool {
    decls::constant_function_at(p, n).is_some() || parts_value_at(p, n).is_some()
}

/// The declaration of a value taken apart, with its one error at its `const`, and at the `words`
/// words before that: each name is one to declare.
fn parse_value_in_parts(p: &mut Parser<'_>, words: usize, ValueInParts { value }: ValueInParts) {
    let word = p.current_range().cover(p.nth_range(words));
    let open = p.nth_range(words + 1).start().into();
    let advice = parts::read_each_on_its_own(p, open, value);
    p.error_at(
        S156 {
            word: p.quote(word),
            fix: advice,
        },
        word,
    );
    for _ in 0..=words {
        p.bump();
    }
    parts::parse_parts(p, Names::Values);
    if value.is_none() {
        parts::skip_type_without_value(p);
        return;
    }
    parts::skip_type(p);
    // A string left open in the parts holds the `=` too.
    if p.eat(SyntaxKind::EQ) {
        decl::parse_stmt_value(p, "=");
    }
}
