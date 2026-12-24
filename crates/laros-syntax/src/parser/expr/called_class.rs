//! A class behind JavaScript's `new` that Laros calls by its name: `Stripe(key)` for `new Stripe(key)`
//! (Language specification → Modules → Replaced JavaScript built-ins, rule 1).
//!
//! **JavaScript makes an object with no `( )` too**, so what to write has them: `Foo()` for `new Foo`,
//! and `Foo<string>()` for `new Foo<string>`, whose type arguments are read as a call's, though none
//! follows.
//!
//! **A record is written out, never called** (Language specification → Expressions → Type names as
//! values): `new Todo() { Title = "a" }`, as C# makes an object with its fields, is the literal
//! `Todo { … }` with a `new` and a `( )` too many.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::closes::{continues_value, is_close};
use crate::parser::expr::atoms::parse_primary;
use crate::parser::expr::code_to_write::{
    LEFT_OUT, code_in, code_of_unit, on_its_line, quote_code,
};
use crate::parser::expr::foreign_infix::{starts_right_side, write_instead};
use crate::parser::expr::postfix::{parse_field_suffix, parse_postfix_chain};
use crate::parser::expr::record_map::at_record_expr;
use crate::parser::foreign::close_of_type_args;
use crate::parser::parts::{end_of_brackets, end_of_unit};
use crate::parser::{Checkpoint, CompletedMarker, Parser, decls};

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

/// Whether an object with its fields goes on after the class whose name ends at byte `at`, as C# writes
/// one and Laros's record literal doesn't: after a `( )`, as in `new Todo() { Title = "a" }`, after type
/// arguments, as in `new Page<int> { Value = 1 }`, or on the next line. It's read as the literal all the same.
///
/// Nothing valid has a `{` behind a call or type arguments on its line. **On the next line, only a field's
/// name tells**: any other braces there are a statement's. And a header's braces are its body, though a `)`
/// may be missing before them.
pub(super) fn has_fields_behind(p: &mut Parser<'_>, at: usize) -> bool {
    let (call, open) = braces_behind(p, at);
    let has_type_args = open.kind == SyntaxKind::L_BRACE && code_at(p, at).kind == SyntaxKind::LT;
    let is_after_name = call.is_none() && !has_type_args && !open.break_before;
    if open.kind != SyntaxKind::L_BRACE || is_after_name {
        return false;
    }
    let first = code_at(p, open.end);
    let next = code_at(p, first.end).kind;
    let holds_fields = match first.kind {
        // A keyword is no field's name, which has an error of its own.
        kind if kind.is_reserved_keyword() => next == SyntaxKind::COLON,
        SyntaxKind::NAME => {
            matches!(next, SyntaxKind::EQ | SyntaxKind::COLON)
                || (next == SyntaxKind::COMMA && !open.break_before)
        }
        SyntaxKind::R_BRACE => !open.break_before,
        SyntaxKind::PLACEHOLDER => next == SyntaxKind::R_BRACE && !open.break_before,
        _ => false,
    };
    holds_fields && is_in_a_value(p, open)
}

/// Whether the braces that `open` opens, behind a `new`, are part of its value and not the body of the
/// header around it: a value ends behind them or goes on.
pub(super) fn is_in_a_value(p: &mut Parser<'_>, open: Ahead) -> bool {
    if p.in_bare_header() || !p.in_header_brackets() {
        return !p.in_bare_header();
    }
    let end = end_of_unit(p, open);
    let behind = code_at(p, end);
    is_close(behind.kind)
        || behind.kind == SyntaxKind::COMMA
        || (!behind.break_before && continues_value(behind.kind, false))
}

/// Whether an object with its fields stands at the cursor, as Laros writes it or [as C#
/// does](has_fields_behind).
pub(super) fn at_object_with_fields(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let start = p.nth_offset(0);
    let name = end_of_class_name(p, start);
    at_record_expr(p) || has_fields_behind(p, name)
}

/// The braces behind the class whose name ends at byte `at`, and its `( )` where it stands before them.
/// Any other token where there are none.
fn braces_behind(p: &mut Parser<'_>, at: usize) -> (Option<TextRange>, Ahead) {
    let token = after_type_args(p, at);
    if token.kind == SyntaxKind::L_PAREN
        && !token.break_before
        && let Some(end) = end_of_brackets(p, token.start)
    {
        let next = code_at(p, end);
        if next.kind == SyntaxKind::L_BRACE {
            return (Some(range_usize(token.start, end)), next);
        }
    }
    (None, token)
}

/// What to write for `made`, a node of `kind` that stands behind a `new` and was read since `before`:
/// the class called, or the record that's written out there already, and what goes on after them.
pub(super) fn without_new(
    p: &mut Parser<'_>,
    kind: SyntaxKind,
    made: TextRange,
    before: Checkpoint,
) -> Arg {
    let start = usize::from(made.start());
    let (sign, end) = first_sign_and_end(p, made);
    let name = end_of_class_name(p, start);
    // `new Todo { title: "a" }.title` has the literal inside. Any other `{` is behind what was made.
    let (_, open) = braces_behind(p, name);
    if open.kind == SyntaxKind::L_BRACE && open.start < end {
        let class = on_its_line(p, range_usize(start, name));
        return literal_behind(p, name, class.as_deref().unwrap_or(LEFT_OUT), end, before);
    }
    let type_args = end_of_uncalled_type_args(p, name);
    // `new Foo(1).name` has its call inside.
    let open = after_type_args(p, name);
    let is_call = open.kind == SyntaxKind::L_PAREN && !open.break_before;
    let is_called = type_args.is_none() && (kind == SyntaxKind::CALL_EXPR || is_call);
    let class = range_usize(start, type_args.or(sign).unwrap_or(end));
    let rest = code_between(p, class.end().into(), end, before);
    let call = if is_called { "" } else { "()" };
    let after = Arg::Text(format!("{call}{rest}").into());
    let quoted = quote_code(p, class);
    if !is_called {
        // All other advice calls it too.
        let called = format!("{}{call}", code_in(p, class));
        p.write_in_advice(class, &called);
    }
    Arg::Note(NoteId::CallTheClassName, [quoted, after].into())
}

/// What to write for the object that `made` starts with, whose `new` ends at byte `at` and has no class
/// behind it, only a `( )` and its fields: the record of `class`, and what goes on after it.
pub(super) fn literal_of(
    p: &mut Parser<'_>,
    at: usize,
    class: &str,
    made: TextRange,
    before: Checkpoint,
) -> Arg {
    let (_, end) = first_sign_and_end(p, made);
    literal_behind(p, at, class, end, before)
}

/// What to write for the record of `class` whose braces stand behind byte `at`, past a `( )` or not, and
/// for what goes on after it up to byte `end`, all read since `before`.
fn literal_behind(
    p: &mut Parser<'_>,
    at: usize,
    class: &str,
    end: usize,
    before: Checkpoint,
) -> Arg {
    let (call, open) = braces_behind(p, at);
    let literal = format!("{class} {}", code_between(p, open.start, end, before));
    match call.and_then(|call| what_is_in(p, call)) {
        None => write_instead(&literal),
        Some(args) => {
            let args = [Arg::Text(literal.into()), quote_code(p, args)];
            Arg::Note(NoteId::WriteItWithTheFieldsFor, args.into())
        }
    }
}

/// What the brackets at `brackets` hold, if they hold anything.
fn what_is_in(p: &Parser<'_>, brackets: TextRange) -> Option<TextRange> {
    let close = usize::from(brackets.end()) - 1;
    let first = code_at(p, usize::from(brackets.start()) + 1).start;
    let text = p.text().get(first..close)?.trim_end();
    (!text.is_empty()).then(|| range_usize(first, first + text.len()))
}

/// Where the value in `made` ends, or the part of it before its first `?`, which passes an error up and
/// stays there, whatever the value is. And before that, where the first [sign](is_null_sign) stands that
/// Laros has none of.
///
/// Behind each `new` of `new new Foo` stands all of the rest, so it's read only as far as a message
/// shows it.
fn first_sign_and_end(p: &mut Parser<'_>, made: TextRange) -> (Option<usize>, usize) {
    let mut sign = None;
    let mut end = usize::from(made.start());
    let shown = end + enough_to_show(&p.text()[made]).len();
    loop {
        let token = code_at(p, end);
        if token.start >= shown {
            return (sign, made.end().into());
        }
        if token.kind == SyntaxKind::QUESTION {
            return (sign, end);
        }
        if sign.is_none() && is_null_sign(p, token) {
            sign = Some(token.start);
        }
        // A `?` in type arguments is a type's.
        let type_args = if token.kind == SyntaxKind::LT {
            close_of_type_args(p, token)
        } else {
            None
        };
        end = type_args.map_or_else(|| end_of_unit(p, token), |close| close.end);
    }
}

/// Whether `token`, in a chain behind a value, is a sign for one that may be `null` which Laros doesn't
/// have: a `!`, or the `?.` before a bracket. It has an error of its own, and an object that was just made
/// is never `null`, so it's left out of what to write.
fn is_null_sign(p: &Parser<'_>, token: Ahead) -> bool {
    let is_before_bracket = || {
        let next = code_at(p, token.end).kind;
        matches!(next, SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET)
    };
    token.kind == SyntaxKind::BANG
        || (token.kind == SyntaxKind::QUESTION_DOT && is_before_bracket())
}

/// The code of a chain from byte `start` to byte `end`, a part of what was read since `before`, on one
/// line: `{ title: "a" }.save()`.
///
/// What a message can't show, or what has a mistake of its own, is `{ … }` or `( … )`, so that the code
/// is right as it stands. It ends early where it's longer than a message shows.
fn code_between(p: &mut Parser<'_>, start: usize, end: usize, before: Checkpoint) -> String {
    let mut code = String::new();
    let mut token = code_at(p, start);
    while token.start < end && enough_to_show(&code).len() == code.len() {
        let unit = end_of_unit(p, token);
        let next = code_at(p, unit);
        if !is_null_sign(p, token) {
            code.push_str(&code_of_link(p, token, unit, before));
            // The blank of `.pick<string, number>()`. A member goes on without one.
            let is_member = matches!(next.kind, SyntaxKind::DOT | SyntaxKind::QUESTION_DOT);
            if next.start > unit && next.start < end && !next.break_before && !is_member {
                code.push(' ');
            }
        }
        token = next;
    }
    code
}

/// `token`, or the brackets that it opens up to byte `end`, as [`code_between`] writes them.
fn code_of_link(p: &Parser<'_>, token: Ahead, end: usize, before: Checkpoint) -> String {
    let (empty, left_out) = match token.kind {
        SyntaxKind::L_BRACE => ("{}", "{ … }"),
        SyntaxKind::L_PAREN => ("()", "( … )"),
        SyntaxKind::L_BRACKET => ("[]", "[ … ]"),
        _ => ("", &p.text()[token.start..token.end]),
    };
    let first = code_at(p, token.end);
    if !empty.is_empty() && is_close(first.kind) && first.end == end {
        return empty.to_owned();
    }
    let shown = code_of_unit(p, range_usize(token.start, end), before);
    shown.unwrap_or_else(|| left_out.to_owned())
}

/// Where the name of a class ends that starts at byte `at`: `ui.Foo` of `ui.Foo(1)`.
pub(super) fn end_of_class_name(p: &Parser<'_>, at: usize) -> usize {
    let mut end = code_at(p, at).end;
    loop {
        let dot = code_at(p, end);
        if dot.kind != SyntaxKind::DOT {
            return end;
        }
        end = code_at(p, dot.end).end;
    }
}

/// Reads the class at the cursor, whose object with its fields a `new` makes. **Its type arguments are part of
/// the `new`'s one mistake**: a record is built by its name alone (Language specification → Types →
/// Generics, rule 5), so what to write has none.
pub(super) fn parse_class_of_object(p: &mut Parser<'_>) {
    let start = p.current_token_start();
    let name = end_of_class_name(p, start);
    if code_at(p, name).kind != SyntaxKind::LT {
        decls::parse_type(p);
        return;
    }
    let class = p.start();
    while !p.at(SyntaxKind::LT) && !p.at(SyntaxKind::EOF) {
        p.bump(); // the name
    }
    let before = p.checkpoint();
    let refused = p.start();
    p.skip_type_args();
    refused.complete(p, SyntaxKind::ERROR);
    p.leave_out_of_advice(before);
    class.complete(p, SyntaxKind::NAME_TYPE);
}

/// The token behind the class whose name ends at byte `at`, and behind its type arguments, if it has
/// any: the `(` of `Foo<string>(1)`, or the `{` of `Todo { title: "a" }`.
pub(super) fn after_type_args(p: &mut Parser<'_>, at: usize) -> Ahead {
    let token = code_at(p, at);
    if token.kind == SyntaxKind::LT
        && let Some(close) = close_of_type_args(p, token)
    {
        return code_at(p, close.end);
    }
    token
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
