//! Lambdas: `(Type name, …) => body` (Language specification → Expressions → Lambdas; Compiler → 10.
//! The front end → The parser → Where the grammar alone can't choose).
//!
//! **A parameter is a type and a name, so `(` and those two are a lambda**, and nothing past them
//! has to be read. Written as in JavaScript or TypeScript, a lambda is told by the `=>` after its
//! parameters instead: `n => …`, `(a, b) => …`, `(n: number) => …`. Its parameters are read as
//! such, each with the one error it has, and its body is read as any other.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::arms::directly_in_arms;
use crate::parser::expr::atoms::is_primary_start;
use crate::parser::expr::{
    at_assign_op, at_expr_start, bump_assign_op, expect_expr_after, expect_expr_or_target_after,
    parse_expr, parse_expr_or_target, record_map,
};
use crate::parser::foreign::{
    After, Form, Pair, Place, close_of_type_args, pair_at, refuse_colon_of_assignment,
    report_no_type, type_at,
};
use crate::parser::lines::first_line_of;
use crate::parser::stmt::{StmtList, at_assignment, in_function};
use crate::parser::type_scan::TypeNames;
use crate::parser::{Checkpoint, CompletedMarker, Parser, decls, note, parts, quoted, token};

/// How the parameters of a lambda are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Head {
    /// In parentheses.
    List,
    /// One name with no parentheses, `n => …`.
    Name,
}

/// The lambda that starts at the cursor, if one does.
pub(super) fn head_at(p: &mut Parser<'_>) -> Option<Head> {
    head_from(p, 0)
}

/// The lambda after the `async` at the cursor, on its line, if one stands there. No name goes on
/// with a lambda, so `async(a)` stays a call.
fn head_after_async(p: &mut Parser<'_>) -> Option<Head> {
    if !p.at_contextual_kw("async") || p.nth_break_before(1) {
        return None;
    }
    head_from(p, 1)
}

/// The lambda that starts at lookahead token `n`, if one does.
fn head_from(p: &mut Parser<'_>, n: usize) -> Option<Head> {
    match p.nth(n) {
        SyntaxKind::L_PAREN => at_list(p, n).then_some(Head::List),
        SyntaxKind::NAME | SyntaxKind::UNDERSCORE => at_bare_param(p, n).then_some(Head::Name),
        _ => None,
    }
}

/// Whether the name at lookahead token `n` is a parameter with no parentheses: a `=>` follows it.
/// Where a line may start the next arm of a `match`, `n =>` starts that arm, after a value that's
/// missing.
fn at_bare_param(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n + 1) == SyntaxKind::FAT_ARROW
        && !p.nth_break_before(n + 1)
        && !(p.nth_break_before(n) && directly_in_arms(p))
}

/// Whether the `(` at lookahead token `open` starts a lambda: `()` with a `=>` or, where that's missing, a body
/// after it; or `( Type lowercase_name (, | ) | =)`;
/// or, with its first parameters left out, `(...) =>` or `(...,`, or, as JavaScript gathers them,
/// `(...rest) =>`; or whatever may be meant for parameters, with a `=>` after its `)`. An attribute
/// after the `(` starts one too: no value starts with it, and it's the first parameter's, which
/// can't have it.
fn at_list(p: &mut Parser<'_>, open: usize) -> bool {
    let first = open + 1;
    match p.nth(first) {
        SyntaxKind::R_PAREN => {
            arrow_at(p, first + 1).is_some() || at_body_after_empty_list(p, first + 1)
        }
        // `@if`, `@for` and the like are code written as in markup (`S034`).
        SyntaxKind::AT => p.nth(first + 1) == SyntaxKind::NAME,
        SyntaxKind::PLACEHOLDER => {
            p.nth(first + 1) == SyntaxKind::COMMA || parts::arrow_follows(p, open)
        }
        _ => at_typed_param(p, first) || at_other_params(p, first),
    }
}

/// Whether a lambda's body stands at lookahead token `n`, on the line after a `()`. A `(` or a `[`
/// may call or index a value that's missing, and a header's body isn't the lambda's.
fn at_body_after_empty_list(p: &mut Parser<'_>, n: usize) -> bool {
    if p.nth_break_before(n) {
        return false;
    }
    match p.nth(n) {
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => false,
        SyntaxKind::L_BRACE => !p.in_bare_header() && !p.in_header_brackets(),
        SyntaxKind::LT => p.is_tag_start(n),
        kind => kind == SyntaxKind::BANG || is_primary_start(kind),
    }
}

/// Whether a type and a lowercase name stand from lookahead token `n`, as a parameter's do.
/// Another language's type is one too: `int a` is no value. With any other lowercase name, as in
/// `(not a)`, the `=>` after the `)` tells.
fn at_typed_param(p: &mut Parser<'_>, n: usize) -> bool {
    let Some(name) = after_type(p, n) else {
        return false;
    };
    p.nth(name) == SyntaxKind::NAME
        && !p
            .nth_text(name)
            .starts_with(|c: char| c.is_ascii_uppercase())
        && matches!(
            p.nth(name + 1),
            SyntaxKind::COMMA | SyntaxKind::R_PAREN | SyntaxKind::EQ
        )
}

/// Whether what stands from lookahead token `n`, in parentheses, may be meant for parameters, and a
/// `=>` follows its `)`: names and types, alone or in either order, each with a value after an `=` or without. The
/// `=>` tells, so in `(a, b) * 2` nothing is read as a parameter.
fn at_other_params(p: &mut Parser<'_>, first: usize) -> bool {
    let mut n = first;
    loop {
        // One taken apart may hold any value, and one that gathers the rest any type.
        if parts::opens_at(p, n) || p.nth(n) == SyntaxKind::PLACEHOLDER {
            return parts::arrow_follows(p, first - 1) || parts::type_follows(p, n);
        }
        let pair = pair_at(p, n, Place::Alone);
        if pair.is_some_and(|pair| pair.after == After::BrokenType) || at_broken_type_args(p, n) {
            return parts::arrow_follows(p, first - 1); // the type's own reading says what's wrong
        }
        if let Some(end) = pair.and_then(Pair::end) {
            n = end;
        } else {
            // One of the two alone, or a type by a name that nothing has.
            n = type_at(p, n, TypeNames::Any).map_or(n, |ty| ty.end);
            if is_param_name(p, n) {
                n += 1;
            }
        }
        n += usize::from(p.nth(n) == SyntaxKind::QUESTION);
        if p.nth(n) == SyntaxKind::EQ {
            n += 1;
            while is_simple_value(p.nth(n)) {
                n += 1;
            }
        }
        match p.nth(n) {
            SyntaxKind::COMMA => n += 1,
            SyntaxKind::R_PAREN => break,
            _ => return false,
        }
    }
    arrow_at(p, n + 1).is_some()
}

/// Whether a type and a name stand from lookahead token `n` on one line, and what's between the
/// type's `<` and its `>` are no type arguments as any language writes them: `Map<string number> a`.
fn at_broken_type_args(p: &mut Parser<'_>, n: usize) -> bool {
    let is_type = p.nth(n) == SyntaxKind::NAME
        && p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase())
        && p.nth(n + 1) == SyntaxKind::LT
        && type_at(p, n, TypeNames::Any).is_none();
    if !is_type {
        return false;
    }
    let open = p.nth_offset(n + 1);
    let open = code_at(p, open);
    let Some(close) = close_of_type_args(p, open) else {
        return false;
    };
    let mut name = code_at(p, close.end);
    if name.kind == SyntaxKind::QUESTION {
        name = code_at(p, name.end);
    }
    name.kind == SyntaxKind::NAME && !p.text()[open.start..name.start].contains('\n')
}

/// Whether lookahead token `n` is a name, or what's written for one.
fn is_param_name(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(p.nth(n), SyntaxKind::NAME | SyntaxKind::UNDERSCORE)
}

/// The lookahead index after the type at `n`, written as Laros or as another language writes it
/// (`string[]`, `User | null`, `int`), or after the `void` there: the parameter's own reading
/// reports what's wrong with it. A type with a `?` too many is none here, where `a ?? b` is a value.
fn after_type(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    type_at(p, n, TypeNames::Foreign)
        .filter(|ty| ty.form != Form::Marked)
        .map(|ty| ty.end)
}

/// Whether a token of `kind` may be all or part of a simple value, in no mode but code's.
const fn is_simple_value(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME
            | SyntaxKind::DOT
            | SyntaxKind::MINUS
            | SyntaxKind::NUMBER
            | SyntaxKind::DURATION_LIT
            | SyntaxKind::SIZE_LIT
            | SyntaxKind::PERCENT_LIT
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::KW_NULL
    )
}

/// Where the `=>` starts after a list of parameters that ends before lookahead token `n`, straight
/// there or past `: Type`, TypeScript's return type.
fn arrow_at(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    match p.nth(n) {
        SyntaxKind::FAT_ARROW => Some(p.nth_offset(n)),
        SyntaxKind::COLON => {
            let ty = p.nth_range(n).end().into();
            parts::arrow_after_type(p, ty)
        }
        _ => None,
    }
}

/// Takes JavaScript's `async` at the cursor, if a lambda or a `function` follows it on its line, as
/// an error node. Before a lambda it's an error of its own. A `function` there has its own.
pub(super) fn skip_async(p: &mut Parser<'_>) {
    let at_lambda = head_after_async(p).is_some();
    if !at_lambda && !at_async_function(p) {
        return;
    }
    if at_lambda {
        let word = p.current_range();
        let args = [p.quote(word), note(NoteId::LambdaWithoutAsync)];
        p.error_at(Code::S149, word, args);
    }
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// Whether JavaScript's `async function (…) {` stands at the cursor, which has no name.
fn at_async_function(p: &mut Parser<'_>) -> bool {
    p.at_contextual_kw("async")
        && !p.nth_break_before(1)
        && p.nth(1) == SyntaxKind::KW_FUNCTION
        && p.nth(2) == SyntaxKind::L_PAREN
}

/// Whether `async` and a lambda stand at the cursor, where a statement or an arm's value starts.
pub(super) fn at_async_lambda(p: &mut Parser<'_>) -> bool {
    head_after_async(p).is_some()
}

/// The lambda at the cursor, whose parameters are written as `head` says.
pub(super) fn parse_lambda(p: &mut Parser<'_>, head: Head) -> CompletedMarker {
    let m = p.start();
    let before = p.checkpoint();
    match head {
        Head::List => decls::parse_lambda_param_list(p),
        Head::Name => parse_bare_param(p),
    }
    let params = p.span_since(before);
    p.skip_extra_closes(|p, n| p.nth(n) == SyntaxKind::FAT_ARROW);
    skip_return_type(p, before);
    if !p.eat(SyntaxKind::FAT_ARROW) {
        // Parameters with a mistake of their own may be no lambda's: that one error is enough.
        let report = params.filter(|_| !p.found_mistake_since(before));
        in_function(p, |p| parse_body_without_arrow(p, report));
        return m.complete(p, SyntaxKind::LAMBDA_EXPR);
    }
    in_function(p, parse_body);
    m.complete(p, SyntaxKind::LAMBDA_EXPR)
}

/// `n` of JavaScript's `n => …`: a parameter that lacks its type and its parentheses, as one error.
fn parse_bare_param(p: &mut Parser<'_>) {
    let list = p.start();
    let param = p.start();
    if p.at(SyntaxKind::NAME) {
        let example = format!("(string {})", p.current_text());
        let name = p.current_range();
        report_no_type(p, name, example);
    }
    decls::parse_name_def(p);
    if p.at(SyntaxKind::UNDERSCORE) {
        // At the start of a line its error leaves it, as if it might be another line's.
        let err = p.start();
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
    }
    param.complete(p, SyntaxKind::PARAM);
    list.complete(p, SyntaxKind::PARAM_LIST);
}

/// TypeScript's return type, `: number` before the `=>`, as an error node with one error, unless
/// one was found since `before`: a parameter in the same order has its own.
fn skip_return_type(p: &mut Parser<'_>, before: Checkpoint) {
    if !p.at(SyntaxKind::COLON) {
        return;
    }
    let Some(arrow) = arrow_at(p, 0) else {
        return;
    };
    // What the type's own tokens have to say is part of this mistake.
    let is_said = p.found_mistake_since(before);
    let colon = p.current_range();
    let from = p.checkpoint();
    let err = p.start();
    p.bump(); // `:`
    parts::skip_type_up_to(p, arrow);
    err.complete(p, SyntaxKind::ERROR);
    if !is_said && let Some(ty) = p.span_since(from) {
        let fix = Arg::Note(NoteId::RemoveIt, [p.quote(ty)].into());
        p.error_at(
            Code::S020,
            colon,
            [token("=>"), quoted(p.quote(colon)), fix],
        );
    }
}

/// What follows the `=>`: a value, an assignment (`() => count += 1`), or a block.
fn parse_body(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::L_BRACE) {
        record_map::parse_value_or_block(p, StmtList::Code);
        return;
    }
    let body = p.start();
    // On the line below it's the body too, which no other value there could be.
    let _ = if at_assignment(p) {
        parse_expr_or_target(p)
    } else {
        expect_expr_or_target_after(p, "=>")
    };
    refuse_colon_of_assignment(p);
    if at_assign_op(p, 0) && !p.statement_ends_at_line_break(false) {
        let op = bump_assign_op(p);
        let _ = expect_expr_after(p, op);
        body.complete(p, SyntaxKind::ASSIGN_STMT);
    } else {
        body.abandon(p);
    }
}

/// What stands where the `=>` should, with `params` the lambda's parameters when their lack of one
/// is still to be reported. A body there is one error node, and the lambda has none (Compiler → 10.
/// The front end → The parser → Where the grammar alone can't choose).
fn parse_body_without_arrow(p: &mut Parser<'_>, params: Option<TextRange>) {
    let at_body = !p.current_break_before()
        && !record_map::at_header_body(p)
        && !p.at(SyntaxKind::L_PAREN)
        && !p.at(SyntaxKind::L_BRACKET)
        && at_expr_start(p);
    if !at_body {
        if params.is_some() {
            p.error_expected(token("=>"));
        }
        return;
    }
    let first = p.current_range();
    let before = p.checkpoint();
    let err = p.start();
    if p.at(SyntaxKind::L_BRACE) {
        record_map::parse_value_or_block(p, StmtList::Code);
    } else {
        parse_expr(p);
    }
    err.complete(p, SyntaxKind::ERROR);
    let (Some(params), Some(body)) = (params, p.span_since(before)) else {
        return;
    };
    let whole = params.cover(body);
    let shown = if first_line_of(p.text(), whole) == whole {
        p.quote(body)
    } else if p.text()[body].starts_with('{') {
        Arg::Text("{ … }".into())
    } else {
        Arg::Text("…".into())
    };
    let args = [p.quote(first), p.quote(params), shown];
    p.error_at(Code::S145, first, args);
}
