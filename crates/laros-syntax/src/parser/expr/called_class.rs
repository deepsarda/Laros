//! A class behind JavaScript's `new` that Laros calls by its name: `Stripe(key)` for `new Stripe(key)`
//! (Language specification → Modules → Replaced JavaScript built-ins, rule 1).
//!
//! **JavaScript makes an object with no `( )` too**, so what to write has them: `Foo()` for `new Foo`,
//! and `Foo<string>()` for `new Foo<string>`, whose type arguments are read as a call's, though none
//! follows.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::expr::atoms::parse_primary;
use crate::parser::expr::foreign_infix::{starts_right_side, write_instead};
use crate::parser::expr::new_class::code_of;
use crate::parser::expr::postfix::{parse_field_suffix, parse_postfix_chain};
use crate::parser::foreign::close_of_type_args;
use crate::parser::{CompletedMarker, Parser, decls};

/// Whether a class with type arguments and no `( )` stands at the cursor: `ui.Foo<string>`.
pub(super) fn at_uncalled_class(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let start = p.nth_offset(0);
    let name = end_of_class_name(p, start);
    end_of_uncalled_type_args(p, name).is_some()
}

/// Reads the class [at the cursor](at_uncalled_class), and what goes on after it.
pub(super) fn parse_uncalled_class(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let mut class = parse_primary(p)?;
    while p.at(SyntaxKind::DOT) {
        class = parse_field_suffix(p, class);
    }
    let class = parse_uncalled_type_args(p, class);
    Some(parse_postfix_chain(p, class))
}

/// Reads the type arguments at the cursor that no `( )` follows, if there are any after `class`.
pub(super) fn parse_uncalled_type_args(
    p: &mut Parser<'_>,
    class: CompletedMarker,
) -> CompletedMarker {
    let at = p.offset();
    if end_of_uncalled_type_args(p, at).is_none() {
        return class;
    }
    let call = class.precede(p);
    decls::parse_type_arg_list(p, None);
    call.complete(p, SyntaxKind::CALL_EXPR)
}

/// What to write for `made`, a node of `kind` that stands behind a `new`: the class called, or the
/// record that's written out there already.
pub(super) fn without_new(p: &mut Parser<'_>, kind: SyntaxKind, made: TextRange) -> Arg {
    if kind == SyntaxKind::RECORD_EXPR {
        return write_instead(&code_of(p, made));
    }
    let start = usize::from(made.start());
    let mut end = usize::from(made.end());
    if kind == SyntaxKind::TRY_EXPR {
        // The `?` is behind the whole value, and stays there whatever the value is.
        let value = p.text()[start..end].trim_end_matches('?').trim_end();
        end = start + value.len();
    }
    let name = end_of_class_name(p, start);
    let type_args = end_of_uncalled_type_args(p, name);
    // `new Foo(1).name` has its call inside.
    let is_called = type_args.is_none() && (kind == SyntaxKind::CALL_EXPR || is_call_at(p, name));
    let class = range_usize(start, type_args.unwrap_or(end));
    let rest = &p.text()[usize::from(class.end())..end];
    let call = if is_called { "" } else { "()" };
    let after = Arg::Text(format!("{call}{rest}").into());
    Arg::Note(NoteId::CallTheClassName, [p.quote(class), after].into())
}

/// Where the name of a class ends that starts at byte `at`: `ui.Foo` of `ui.Foo(1)`.
fn end_of_class_name(p: &Parser<'_>, at: usize) -> usize {
    let mut end = code_at(p, at).end;
    loop {
        let dot = code_at(p, end);
        if dot.kind != SyntaxKind::DOT {
            return end;
        }
        end = code_at(p, dot.end).end;
    }
}

/// Whether the class whose name ends at byte `at` is called right there: `(1)`, or `<string>(1)`.
fn is_call_at(p: &mut Parser<'_>, at: usize) -> bool {
    let mut open = code_at(p, at);
    if open.kind == SyntaxKind::LT
        && let Some(close) = close_of_type_args(p, open)
    {
        open = code_at(p, close.end);
    }
    open.kind == SyntaxKind::L_PAREN && !open.break_before
}

/// Where the type arguments end that start at byte `at`, behind a class's name, when no `( )` follows
/// them. After the `>` of a comparison there's a value.
fn end_of_uncalled_type_args(p: &mut Parser<'_>, at: usize) -> Option<usize> {
    let open = code_at(p, at);
    if open.kind != SyntaxKind::LT || open.break_before {
        return None;
    }
    let end = close_of_type_args(p, open)?.end;
    let next = code_at(p, end);
    (next.break_before || !starts_right_side(next.kind)).then_some(end)
}
