//! Lambdas: `(Type name, …) => body` (Language specification → Expressions → Lambdas; Compiler → 10.
//! The front end → The parser → Where the grammar alone can't choose).
//!
//! **A parameter is a type and a name, so `(` and those two are a lambda**, and nothing past them
//! has to be read. Written as in JavaScript or TypeScript, a lambda is told by the `=>` after its
//! parameters instead: `n => …`, `(a, b) => …`, `(n: number) => …`. Its parameters are read as
//! such, each with the one error it has, and its body is read as any other. So are C#'s `Todo t => …`,
//! and those with the `->` of Java, Kotlin and Rust in place of the `=>`: `(n) -> …`, `n -> …`.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, Code, NoteId,
    messages::{S020, S103, S145},
    words,
};

use crate::SyntaxKind;
use crate::parser::expr::arms::directly_in_arms;
use crate::parser::expr::arrow_member::touches_member_name;
use crate::parser::expr::atoms::is_primary_start;
use crate::parser::expr::{
    at_assign_op, at_expr_start, bump_assign_op, expect_body_after, expect_expr_after, parse_expr,
    parse_expr_or_target, record_map,
};
use crate::parser::foreign::{
    Form, Pair, Place, join_type_errors, pair_at, parse_type_in_a_mistake,
    refuse_colon_of_assignment, type_at,
};
use crate::parser::stmt::{StmtList, at_assignment, in_function};
use crate::parser::type_scan::TypeNames;
use crate::parser::{
    Checkpoint, CompletedMarker, Missing, Parser, decls, note, parts, quoted, token,
};

/// How the parameters of a lambda are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Head {
    /// In parentheses.
    List,
    /// One name with no parentheses, `n => …`.
    Name,
    /// A type and a name with no parentheses, `Todo t => …`.
    Typed,
    /// Between bars, Rust's `|v| …` and `|| …`. No value of Laros starts with one.
    Bars,
}

/// What stands between a lambda's parameters and its body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arrow {
    /// `=>`.
    Laros,
    /// `->`, which other languages write there. No value goes on with one.
    Foreign,
}

/// The lambda that starts at the cursor, if one does.
pub(super) fn head_at(p: &mut Parser<'_>) -> Option<Head> {
    head_from(p, 0)
}

/// The lambda after the `async` at the cursor, on its line, if one stands there. No name goes on
/// with a lambda, so `async(a)` stays a call, and `async || a` has an operator. **`async()` is a call
/// too**, whatever goes on after it, like the `cleanup` of a `mount` or a `<b`: only an arrow or a `{`
/// makes it a lambda.
fn head_after_async(p: &mut Parser<'_>) -> Option<Head> {
    if !p.at_contextual_kw("async") || p.nth_break_before(1) || p.nth(1) == SyntaxKind::PIPE_PIPE {
        return None;
    }
    let has_no_params = p.nth(1) == SyntaxKind::L_PAREN && p.nth(2) == SyntaxKind::R_PAREN;
    if has_no_params && p.nth(3) != SyntaxKind::L_BRACE && arrow_at(p, 3).is_none() {
        return None;
    }
    head_from(p, 1)
}

/// The lambda that starts at lookahead token `n`, if one does.
fn head_from(p: &mut Parser<'_>, n: usize) -> Option<Head> {
    match p.nth(n) {
        SyntaxKind::L_PAREN => at_list(p, n).then_some(Head::List),
        SyntaxKind::PIPE | SyntaxKind::PIPE_PIPE => Some(Head::Bars),
        // Where a line may start the next arm of a `match`, `n =>` and `Todo t =>` start that arm,
        // after a value that's missing.
        _ if p.nth_break_before(n) && directly_in_arms(p) => None,
        SyntaxKind::NAME | SyntaxKind::UNDERSCORE if at_bare_param(p, n) => Some(Head::Name),
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN => at_bare_typed_param(p, n).then_some(Head::Typed),
        _ => None,
    }
}

/// Whether the name at lookahead token `n` is a parameter with no parentheses: an arrow follows it.
/// Another language's arrow that touches a name on each side reads a member instead, as PHP's does.
fn at_bare_param(p: &mut Parser<'_>, n: usize) -> bool {
    match arrow_on_line(p, n + 1) {
        Some(Arrow::Laros) => true,
        Some(Arrow::Foreign) => {
            !p.nth_is_contiguous_with_prev(n + 1) || !touches_member_name(p, n + 3)
        }
        None => false,
    }
}

/// Whether a type and a lowercase name stand from lookahead token `n`, with an arrow after them and no
/// parentheses around them.
fn at_bare_typed_param(p: &mut Parser<'_>, n: usize) -> bool {
    let goes_on = matches!(
        p.nth(n + 1),
        SyntaxKind::NAME
            | SyntaxKind::DOT
            | SyntaxKind::LT
            | SyntaxKind::L_BRACKET
            | SyntaxKind::QUESTION
    );
    let Some(name) = goes_on.then(|| after_type(p, n)).flatten() else {
        return false;
    };
    p.nth(name) == SyntaxKind::NAME
        && !p.nth_break_before(name)
        && !starts_uppercase(p.nth_text(name))
        && arrow_on_line(p, name + 1).is_some()
}

/// The arrow at lookahead token `n`.
fn arrow_kind_at(p: &mut Parser<'_>, n: usize) -> Option<Arrow> {
    match p.nth(n) {
        SyntaxKind::FAT_ARROW => Some(Arrow::Laros),
        SyntaxKind::MINUS
            if p.nth(n + 1) == SyntaxKind::GT && p.nth_is_contiguous_with_prev(n + 1) =>
        {
            Some(Arrow::Foreign)
        }
        _ => None,
    }
}

/// [`arrow_kind_at`] on the line of the token before it.
fn arrow_on_line(p: &mut Parser<'_>, n: usize) -> Option<Arrow> {
    arrow_kind_at(p, n).filter(|_| !p.nth_break_before(n))
}

fn starts_uppercase(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
}

/// Whether the `(` at lookahead token `open` starts a lambda: `()` with an arrow or, where that's missing, a
/// body after it; or `( Type lowercase_name (, | ) | =)`;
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
        && !starts_uppercase(p.nth_text(name))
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
        if let Some(end) = pair_at(p, n, Place::Alone).and_then(Pair::end) {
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

/// Where the arrow starts after a list of parameters that ends before lookahead token `n`, straight
/// there or past `: Type`, TypeScript's return type.
fn arrow_at(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    if arrow_kind_at(p, n).is_some() {
        return Some(p.nth_offset(n));
    }
    match p.nth(n) {
        SyntaxKind::COLON => {
            let ty = p.nth_range(n).end().into();
            parts::arrow_after_type(p, ty)
        }
        _ => None,
    }
}

/// Takes JavaScript's `async` at the cursor, if a lambda follows it on its line, as an error node with
/// one error.
pub(super) fn skip_async(p: &mut Parser<'_>) {
    if head_after_async(p).is_none() {
        return;
    }
    let word = p.current_range();
    let change = (p.with_blanks_behind(word), String::new());
    p.error_of_word_with_changes("async", words::Place::Before, word, [change]);
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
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
        Head::List => {
            decls::parse_lambda_param_list(p);
            join_type_errors(p, before);
        }
        Head::Name => parse_bare_param(p),
        Head::Typed => parse_bare_typed_param(p),
        Head::Bars => {
            parse_params_in_bars(p);
            in_function(p, parse_body);
            return m.complete(p, SyntaxKind::LAMBDA_EXPR);
        }
    }
    p.skip_extra_closes(|p, n| arrow_kind_at(p, n).is_some());
    skip_return_type(p, before);
    let Some(arrow) = arrow_kind_at(p, 0) else {
        // Parameters with a mistake of their own may be no lambda's: that one error is enough.
        let is_first = !p.found_mistake_since(before);
        in_function(p, |p| parse_body_without_arrow(p, is_first));
        return m.complete(p, SyntaxKind::LAMBDA_EXPR);
    };
    bump_arrow(p, arrow);
    in_function(p, parse_body);
    m.complete(p, SyntaxKind::LAMBDA_EXPR)
}

/// Takes the `arrow` at the cursor as a `=>`, and reports one that Laros writes another way.
fn bump_arrow(p: &mut Parser<'_>, arrow: Arrow) {
    match arrow {
        Arrow::Laros => p.bump(),
        Arrow::Foreign => {
            let before = p.checkpoint();
            p.bump_joined(SyntaxKind::FAT_ARROW, 2);
            if let Some(at) = p.span_since(before) {
                p.error_of_word("->", words::Place::Lambda, at);
            }
        }
    }
}

/// Takes the arrow at the cursor, if one stands there: a `=>`, or the `->` that others write for it.
pub(crate) fn eat_arrow(p: &mut Parser<'_>) -> bool {
    let arrow = arrow_kind_at(p, 0);
    if let Some(arrow) = arrow {
        bump_arrow(p, arrow);
    }
    arrow.is_some()
}

/// `n` of JavaScript's `n => …`: a parameter that lacks its type and its parentheses, as one error.
fn parse_bare_param(p: &mut Parser<'_>) {
    let list = p.start();
    let param = p.start();
    if p.at(SyntaxKind::NAME) {
        let name = p.current_range();
        let quoted = p.quote(name);
        p.error_at(S103::Lambda { name: quoted }, name);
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

/// `Todo t` of C#'s `Todo t => …`: a parameter that lacks only its parentheses.
fn parse_bare_typed_param(p: &mut Parser<'_>) {
    let before = p.checkpoint();
    let list = p.start();
    let param = p.start();
    parse_type_in_a_mistake(p);
    decls::parse_name_def(p);
    param.complete(p, SyntaxKind::PARAM);
    list.complete(p, SyntaxKind::PARAM_LIST);
    let Some(at) = p.span_since(before) else {
        return;
    };
    let message = S020::Bracket {
        missing: "(",
        place: note(NoteId::Here),
    };
    let parentheses = [(at.start(), "("), (at.end(), ")")];
    let changes = parentheses.map(|(at, sign)| (TextRange::empty(at), sign.to_owned()));
    p.error_with_changes(message, at, changes);
}

/// `|v|` or `||` of Rust's `|v| v + 1` and `|| save()`, as one error.
fn parse_params_in_bars(p: &mut Parser<'_>) {
    let ends = |p: &mut Parser<'_>| {
        p.at(SyntaxKind::PIPE)
            || p.at(SyntaxKind::EOF)
            || p.current_break_before()
            || p.at_enclosing_close_bracket()
    };
    let before = p.checkpoint();
    let list = p.start();
    let has_params = p.at(SyntaxKind::PIPE);
    p.bump();
    while has_params && !ends(p) {
        let param = p.start();
        if p.at(SyntaxKind::NAME) {
            decls::parse_name_def(p);
        }
        let rest = p.start();
        while !ends(p) && !p.at(SyntaxKind::COMMA) {
            p.skip_construct();
        }
        rest.complete_unless_empty(p, SyntaxKind::ERROR);
        param.complete_unless_empty(p, SyntaxKind::PARAM);
        p.eat(SyntaxKind::COMMA);
    }
    if has_params {
        p.eat(SyntaxKind::PIPE);
    }
    list.complete(p, SyntaxKind::PARAM_LIST);
    if let Some(at) = p.span_since(before) {
        let word = if has_params { "|v|" } else { "||" };
        p.error_of_word(word, words::Place::Before, at);
    }
}

/// TypeScript's return type, `: number` before the `=>`, as an error node with one error, unless
/// one was found since `before`: a parameter in the same order has its own. That one's quick fix would
/// leave this one's error, so it has none.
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
    p.drop_edits(before, |error| error.code() == Code::S104);
    if !is_said && let Some(ty) = p.span_since(from) {
        let fix = Arg::Note(NoteId::RemoveIt, [p.quote(ty)].into());
        p.error_at(
            S020::WithAdvice {
                expected: token("=>"),
                found: quoted(p.quote(colon)),
                fix,
            },
            colon,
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
        expect_body_after(p, "=>")
    };
    refuse_colon_of_assignment(p);
    if at_assign_op(p, 0) && !p.statement_ends_at_line_break(false) {
        let op = bump_assign_op(p);
        let _ = expect_expr_after(p, op.text);
        body.complete(p, SyntaxKind::ASSIGN_STMT);
    } else {
        body.abandon(p);
    }
}

/// What stands where the `=>` should, whose lack is the lambda's `is_first` mistake or not reported. A body there is one error node, and the lambda has none (Compiler → 10.
/// The front end → The parser → Where the grammar alone can't choose).
fn parse_body_without_arrow(p: &mut Parser<'_>, is_first: bool) {
    let at_body = !p.current_break_before()
        && !record_map::at_header_body(p)
        && !p.at(SyntaxKind::L_PAREN)
        && !p.at(SyntaxKind::L_BRACKET)
        && at_expr_start(p);
    if !at_body {
        if is_first {
            p.error_expected(Missing::Sign("=>"));
        }
        return;
    }
    if is_first {
        let body = p.current_range();
        let arrow = (TextRange::empty(body.start()), "=> ".to_owned());
        p.error_with_changes(S145 {}, body, [arrow]);
    }
    let err = p.start();
    if p.at(SyntaxKind::L_BRACE) {
        record_map::parse_value_or_block(p, StmtList::Code);
    } else {
        parse_expr(p);
    }
    err.complete(p, SyntaxKind::ERROR);
}
