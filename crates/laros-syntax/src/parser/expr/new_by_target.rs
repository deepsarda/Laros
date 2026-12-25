//! C#'s `new() { Title = "a" }` (`S149`), an object of the type that's written before its name: `Todo t =
//! new() { … }` makes what `Todo t = new Todo() { … }` does. Laros writes the record out, `Todo { … }`
//! (Language specification → Expressions → Type names as values).
//!
//! The type stands right before the value, so it's read back from there. An argument or a `return` has
//! none beside it, and the advice a `…` for it.

use laros_diagnostics::messages::S149;

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::called_class::{has_fields_behind, literal_of};
use crate::parser::expr::code_to_write::LEFT_OUT;
use crate::parser::expr::misplaced_assign::Named;
use crate::parser::expr::new_list::Collection;
use crate::parser::expr::parse_arg_list;
use crate::parser::expr::postfix::parse_postfix_chain;
use crate::parser::expr::record_map::parse_record_fields;
use crate::parser::{CompletedMarker, Parser};

/// The object that a `new()` at the cursor makes.
#[derive(Debug)]
pub(super) struct NewByTarget<'a> {
    /// Its class, or a `…` where none is written before it.
    class: &'a str,
}

/// The type written before the name that the value at the cursor is given to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Declared<'a> {
    /// Its name: `ui.List` of `ui.List<string>? names =`.
    class: &'a str,
    /// Whether it's written as an array: `string[]`.
    is_array: bool,
}

impl<'a> Declared<'a> {
    pub(super) const fn class(self) -> &'a str {
        self.class
    }

    /// What it is in Laros, if it holds items.
    pub(super) fn collection(self, p: &mut Parser<'_>) -> Option<Collection> {
        if self.is_array {
            Some(Collection::List)
        } else {
            Collection::of_class(p, self.class)
        }
    }
}

/// The object with its fields that the `new` at the cursor makes with no class behind it.
pub(super) fn new_by_target_at<'a>(p: &mut Parser<'a>) -> Option<NewByTarget<'a>> {
    if p.nth(1) != SyntaxKind::L_PAREN || p.nth_break_before(1) {
        return None;
    }
    let declared = type_declared_before(p);
    let end = p.nth_range(0).end().into();
    let is_record =
        declared.is_none_or(|ty| !ty.is_array && ty.collection(p) != Some(Collection::Map));
    (is_record && has_fields_behind(p, end)).then(|| NewByTarget {
        class: declared.map_or(LEFT_OUT, |ty| ty.class),
    })
}

impl NewByTarget<'_> {
    /// Reads the `new()` at the cursor, the fields behind it, and what goes on after them.
    pub(super) fn parse(self, p: &mut Parser<'_>) -> CompletedMarker {
        let before = p.checkpoint();
        let word = p.current_range();
        let record = p.start();
        let head = p.start();
        p.bump(); // `new`
        parse_arg_list(p);
        head.complete(p, SyntaxKind::ERROR);
        if let Some(head) = p.span_since(before) {
            p.write_in_advice(head, self.class);
        }
        let record = parse_record_fields(p, record, Named::FieldOfNew);
        let value = parse_postfix_chain(p, record);
        if let Some(made) = p.span_since(before) {
            let advice = literal_of(p, word.end().into(), self.class, made, before);
            p.error_at(
                S149 {
                    word: p.quote(word),
                    fix: advice,
                },
                word,
            );
        }
        value
    }
}

/// The type in `Todo t = `, straight before the cursor, without a `?`. `None` where no type and name
/// stand there on one line.
pub(super) fn type_declared_before<'a>(p: &Parser<'a>) -> Option<Declared<'a>> {
    // What was read as text, behind a broken tag or in a string left open, may be no code, or code that
    // goes on behind it.
    let before = |after: usize| {
        let start = p.consumed_start(after)?;
        let next = after.checked_sub(1);
        let end = next.map_or(Some(p.offset()), |next| p.consumed_start(next))?;
        let token = code_at(p, start);
        (token.start == start && token.end <= end).then_some(token)
    };
    let [eq, name] = [before(0)?, before(1)?];
    if eq.kind != SyntaxKind::EQ || name.kind != SyntaxKind::NAME {
        return None;
    }
    let mut at = 2;
    let mut last = before(at)?;
    let end = last.end;
    let mut is_array = false;
    // Its `?`, its `[ ]` and its type arguments, back to its name.
    let mut open_args = 0_usize;
    while open_args > 0 || last.kind != SyntaxKind::NAME {
        match last.kind {
            SyntaxKind::GT => open_args += 1,
            SyntaxKind::LT => open_args = open_args.checked_sub(1)?,
            SyntaxKind::R_BRACKET => is_array |= open_args == 0,
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
                if open_args == 0 =>
            {
                break;
            }
            SyntaxKind::QUESTION
            | SyntaxKind::L_BRACKET
            | SyntaxKind::NAME
            | SyntaxKind::DOT
            | SyntaxKind::COMMA
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN => {}
            _ => return None,
        }
        at += 1;
        last = before(at)?;
    }
    let mut first = last;
    while let (Some(dot), Some(package)) = (before(at + 1), before(at + 2))
        && dot.kind == SyntaxKind::DOT
        && package.kind == SyntaxKind::NAME
    {
        (first, at) = (package, at + 2);
    }
    let text = p.text();
    // `mut t = ` has a word there that's no type, and so may the line above.
    let is_type = is_array || text[last.start..].starts_with(|c: char| c.is_ascii_uppercase());
    let is_on_line = !text[end..name.start].contains('\n');
    (is_type && is_on_line).then(|| Declared {
        class: &text[first.start..last.end],
        is_array,
    })
}
