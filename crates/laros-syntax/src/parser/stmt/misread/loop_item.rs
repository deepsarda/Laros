//! What another language writes where a `for`'s header holds its item's type and name: a word before
//! them, `const Task task`, or the type after the name, `task: Task`.

use laros_diagnostics::NoteId;

use super::messages::{meant_type, report};
use super::{
    After, Misread, after_name, is_declaring_word, name_to_write, parse_type_after_name, type_at,
};
use crate::SyntaxKind;
use crate::parser::stmt::{ValueSite, foreign_decl};
use crate::parser::{Parser, decls};

/// Whether a word stands at the cursor before the item's type or name that's none of the two:
/// `const`, `let` or `mut`.
pub(in crate::parser::stmt) fn at_word_before_item(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::KW_MUT) || is_declaring_word(p, 0)
}

/// Takes the `let`, `const` or `var` at the cursor, before the item's type or name, with its one
/// error.
pub(in crate::parser::stmt) fn refuse_word_before_item(p: &mut Parser<'_>) {
    // `Item` in `for (const Item of xs)` is the name.
    let ty = type_at(p, 1)
        .filter(|ty| p.nth(ty.end) == SyntaxKind::NAME && !p.nth_is_contextual_kw(ty.end, "of"));
    let name = ty.map_or(1, |ty| ty.end);
    let after = match type_after_item(p, name) {
        Some(after) if ty.is_none() => after,
        _ => After::Other,
    };
    let item = Misread {
        site: ValueSite::Body,
        words: 0,
        ty,
        late: 0,
        name,
        after,
    };
    let ty = meant_type(p, item);
    let name = name_to_write(p, name);
    let example = format!("{ty} {name}");
    let err = p.start();
    foreign_decl::report_word(p, 0, NoteId::AType, example);
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// The type after the item's name at lookahead token `n`, `name: Type`, with the header's `of`
/// after it, or the `in` of another language. With neither, what stands after the `:` is the list:
/// `for (task : tasks)`.
fn type_after_item(p: &mut Parser<'_>, n: usize) -> Option<After> {
    if p.nth(n) != SyntaxKind::NAME {
        return None;
    }
    let after = after_name(p, n + 1);
    match after {
        After::Type(ty)
            if p.nth_is_contextual_kw(ty.end, "of") || p.nth_is_contextual_kw(ty.end, "in") =>
        {
            Some(after)
        }
        _ => None,
    }
}

/// Whether the name at lookahead token `n` has a value, with a type after the name or without, as a
/// counter has: `i = 0` or `i: number = 0`.
pub(in crate::parser::stmt) fn has_value(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && match after_name(p, n + 1) {
            After::Value => true,
            After::Type(ty) => p.nth(ty.end) == SyntaxKind::EQ,
            _ => false,
        }
}

/// Reads the item at the cursor whose type stands after its name, with one error over the two, if
/// one stands there.
pub(in crate::parser::stmt) fn parse_type_after_item(p: &mut Parser<'_>) -> bool {
    let Some(after) = type_after_item(p, 0) else {
        return false;
    };
    let item = Misread {
        site: ValueSite::Body,
        words: 0,
        ty: None,
        late: 0,
        name: 0,
        after,
    };
    let name = name_to_write(p, 0);
    report(p, item, &name);
    decls::parse_name_def(p);
    parse_type_after_name(p, after);
    true
}
