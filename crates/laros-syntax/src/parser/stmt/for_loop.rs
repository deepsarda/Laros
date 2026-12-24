//! `for`, its header (which `@for` in markup shares), and what other languages write in one:
//! a counter, or no type. Each is one error, and the names it declares are still known in the body.
//! Headers that are no Laros at all are in [`foreign_loop`](super::foreign_loop), and items taken
//! apart in [`for_parts`](super::for_parts).

use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::{code_at, end_on_line};
use crate::parser::expr::write_instead;
use crate::parser::foreign::{
    Place, TypeAt, has_value, is_declaring_word, name_to_write, pair_at, parse_pair,
    parse_type_in_a_mistake, refuse_declaring_word, report_no_type, type_in_code_at,
};
use crate::parser::loop_text::{
    LoopStart, Tokens, advice_for, count_instead, type_of_item, while_instead,
};
use crate::parser::markup::report_no_parens;
use crate::parser::parts::word_before_list;
use crate::parser::stmt::bare_for;
use crate::parser::stmt::bodies::Bodies;
use crate::parser::stmt::control::{at_unclosed_header_end, eat_stray_at_before_header};
use crate::parser::stmt::for_parts::{item_taken_apart, parse_for_with_parts};
use crate::parser::stmt::foreign_loop::{
    cover_between, cover_dollars, foreign_loop_at, parse_foreign_loop, report_header, shown_header,
};
use crate::parser::stmt::misspelled::starts_value_after_word;
use crate::parser::stmt::past_parens::{goes_on_with, read_past_parens};
use crate::parser::stmt::{StmtList, arent_last, at_stmt_start, borrowed, ends_line, parens};
use crate::parser::{
    Checkpoint, HeaderEnd, Nest, Parser, WithoutParens, decls, expected_found, expr, note, token,
};

/// `for (Type item of list; key item.id) { … }`, in code that produces no markup.
pub(crate) fn parse_for_stmt(p: &mut Parser<'_>) {
    parse_for_stmt_in(p, StmtList::Code);
}

/// `for (Type item of list; key item.id) { … }`, whose body holds statements of `list`. Its word
/// may be another language's for it (`foreach`).
pub(super) fn parse_for_stmt_in(p: &mut Parser<'_>, list: StmtList) {
    let m = p.start();
    let mut bodies = Bodies::of_statement_here(p, list);
    let ctx = eat_stray_at_before_header(p);
    let start = LoopStart::code(list == StmtList::UiBody);
    let is_own = p.eat(SyntaxKind::KW_FOR);
    if !is_own {
        borrowed::refuse_loop_word(p, start);
    }
    let start = start.with_word_said(!is_own);
    if p.at(SyntaxKind::KW_AWAIT) && p.nth(1) == SyntaxKind::L_PAREN {
        // A `for` waits for what its list needs on its own.
        let found = p.found();
        p.error_bump(Code::S020, expected_found(token("("), found, true));
    }
    let from = p.checkpoint();
    let last_outside = p.last_returns.len();
    if let Some(parts_in) = item_taken_apart(p) {
        parse_for_with_parts(p, start, parts_in, |p, header| {
            in_loop_from(p, from, |p| bodies.parse_after(p, header));
        });
        arent_last(p, last_outside);
        m.complete(p, SyntaxKind::ERROR);
        return;
    }
    let header = p.with_ctx(ctx, |p| parse_for_header(p, start));
    in_loop_from(p, from, |p| bodies.parse_after(p, header));
    arent_last(p, last_outside);
    m.complete(p, SyntaxKind::FOR_STMT);
}

/// Runs `read`, which reads the body of the loop whose header was read since `from`, as what stands in
/// that loop.
pub(crate) fn in_loop_from(
    p: &mut Parser<'_>,
    from: Checkpoint,
    read: impl FnOnce(&mut Parser<'_>),
) {
    let header = p.span_since(from).or_else(|| p.last_token_range());
    let ctx = p.ctx().in_loop(header);
    p.with_ctx(ctx, read);
}

/// `(Type item of list; key item.id)` of the loop that `start` starts. Where that's a word of
/// another language, nothing in the header is another mistake.
pub(crate) fn parse_for_header(p: &mut Parser<'_>, start: LoopStart) -> HeaderEnd {
    if !start.is_said() {
        return parse_header(p, start);
    }
    let (from, word) = (p.checkpoint(), p.last_token_range());
    let (end, swallowed) = p.quietly(|p| parse_header(p, start));
    p.report_unless_said(swallowed, true);
    if let Some(header) = p.span_since(from) {
        p.cover(header);
        cover_between(p, word, header);
    }
    end
}

fn parse_header(p: &mut Parser<'_>, start: LoopStart) -> HeaderEnd {
    if let Some(found) = foreign_loop_at(p, 0) {
        return parse_foreign_loop(p, start, found);
    }
    if !start.is_said()
        && let Some(end) = parse_test(p, start)
    {
        return end;
    }
    let is_bare = !p.at(SyntaxKind::L_PAREN);
    if is_bare && !p.current_break_before() && at_counter(p) {
        parse_counter(p, start, true);
        return HeaderEnd::Broken;
    }
    parens_with_one_mistake(p, start, |p| {
        if at_unclosed_header_end(p) {
            return;
        }
        if at_counter(p) {
            parse_counter(p, start, false);
            return;
        }
        if is_bare && bare_for::parse_other_order(p) {
            return;
        }
        let from = p.checkpoint();
        parse_item(p);
        if p.at(SyntaxKind::R_PAREN) && p.found_mistake_since(from) {
            return;
        }
        let said = p.found_mistake_since(from);
        if !parse_of(p, said) {
            return;
        }
        if at_key(p) {
            parse_key(p);
        }
    })
}

/// Whether the key of a loop stands at the cursor, after its list: from its `;`, or without one, from
/// a `,` in its place or the `key` alone, with a value after it.
pub(super) fn at_key(p: &mut Parser<'_>) -> bool {
    if p.at(SyntaxKind::SEMI) {
        return true;
    }
    let word = usize::from(p.at(SyntaxKind::COMMA));
    p.nth_is_contextual_kw(word, "key")
        && !p.nth_break_before(word + 1)
        && (matches!(p.nth(word + 1), SyntaxKind::EQ | SyntaxKind::COLON)
            || starts_value_after_word(p, word + 1))
}

/// `; key item.id`, from its `;`, or from what [stands without it](at_key). Another word in the place
/// of `key`, like Angular's `track`, is an error that writes `key`. A `=` or a `:` after it is an error
/// as well.
pub(super) fn parse_key(p: &mut Parser<'_>) {
    let key = p.start();
    if !p.eat(SyntaxKind::SEMI) {
        let found = p.found();
        if p.at(SyntaxKind::COMMA) {
            let [expected, found, _] = expected_found(token(";"), found, true);
            p.error_bump(Code::S020, [expected, found, write_instead(";")]);
        } else {
            p.error_here(Code::S020, expected_found(token(";"), found, false));
        }
    }
    let is_own = p.at_contextual_kw("key");
    if is_own {
        p.bump();
    } else if at_other_word_for_key(p) {
        let err = p.start();
        let [expected, found, _] = expected_found(token("key"), p.found(), true);
        p.error_here(Code::S020, [expected, found, write_instead("key")]);
        p.bump();
        if at_sign_before_key(p) {
            p.bump();
        }
        err.complete(p, SyntaxKind::ERROR);
    } else {
        p.error_expected_here(token("key"));
        key.complete(p, SyntaxKind::FOR_KEY);
        return;
    }
    if is_own && at_sign_before_key(p) {
        let found = p.found();
        p.error_bump(
            Code::S020,
            expected_found(note(NoteId::AValue), found, true),
        );
    }
    expr::expect_expr_after(p, "key");
    key.complete(p, SyntaxKind::FOR_KEY);
}

/// Whether another word than `key` stands at the cursor, before the value that's the key.
fn at_other_word_for_key(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) || p.nth_break_before(1) {
        return false;
    }
    // Angular's `track $index`, or a `:` as in Vue. The `track` of `track.id` is the item.
    let is_track = p.current_text() == "track"
        && (matches!(p.nth(1), SyntaxKind::COLON | SyntaxKind::EQ) || p.nth_text(1) == "$");
    is_track || starts_value_after_word(p, 1)
}

/// Whether a `=` or a `:` stands at the cursor, as after the `key` of a tag, with a value after it.
fn at_sign_before_key(p: &mut Parser<'_>) -> bool {
    matches!(p.current(), SyntaxKind::EQ | SyntaxKind::COLON) && !ends_line(p, 1)
}

/// The parentheses of the loop that `start` starts, with `inner` in them. What stands before the
/// `)`, or that there is none, is no second mistake after one in them.
pub(super) fn parens_with_one_mistake(
    p: &mut Parser<'_>,
    start: LoopStart,
    inner: impl FnOnce(&mut Parser<'_>),
) -> HeaderEnd {
    if !p.at(SyntaxKind::L_PAREN) {
        let lacking = start.lacks_parens();
        let lacking = lacking.map(|keyword| (keyword, advice_on_line(p, start)));
        let without = if start.is_said() || lacking.is_some() {
            WithoutParens::IsSaid(start.word())
        } else {
            write_header(p, start)
        };
        let (from, word) = (p.checkpoint(), p.last_token_range());
        let end = p.header_without_parens(without, |p| {
            let from = p.checkpoint();
            inner(p);
            if p.found_mistake_since(from) {
                skip_rest_of_header(p);
            }
        });
        if let Some(header) = p.span_since(from) {
            cover_dollars(p, word, header);
        }
        if let Some((keyword, advice)) = lacking {
            report_no_parens(p, keyword, advice);
        }
        return end;
    }
    let closed = p.nested(Nest::Header, |p| {
        let from = p.checkpoint();
        p.bump(); // `(`
        inner(p);
        if start.is_said() {
            skip_rest_of_header(p);
        }
        let ctx = p.ctx();
        let ctx = if p.found_mistake_since(from) {
            ctx.quiet()
        } else {
            ctx
        };
        p.with_ctx(ctx, Parser::expect_close)
    });
    if matches!(closed, Ok(false)) {
        // From here on, a `{` that its string left open took is its body's again.
        let _ = p.at_swallowed_brace();
        return HeaderEnd::Broken;
    }
    p.skip_extra_closes(|p, n| p.nth(n) == SyntaxKind::L_BRACE);
    HeaderEnd::Closed
}

/// Reads the header at the cursor when a test stands in it, as in Go's `for (n < 3) {`, or goes on
/// after its `)`, as in `for (n < 3) || ready {`: one error, which has the `while`.
fn parse_test(p: &mut Parser<'_>, start: LoopStart) -> Option<HeaderEnd> {
    if !p.at(SyntaxKind::L_PAREN) {
        return None;
    }
    let open = p.current_token_start();
    let inside = open + 1..end_on_line(p, open + 1);
    let close = code_at(p, inside.end);
    let next = code_at(p, close.end);
    if close.kind == SyntaxKind::R_PAREN && goes_on_with(p, next, start.word()) {
        let header = p.pieces_in(open..end_on_line(p, open));
        while_instead(p, Tokens::of(&header))?;
        let open = p.checkpoint();
        let end = p.paren_header(|p| {
            let _ = expr::parse_expr(p);
        });
        return Some(match end {
            HeaderEnd::Closed => read_past_parens(p, open, "while"),
            HeaderEnd::Broken => end,
        });
    }
    let pieces = p.pieces_in(inside);
    let test = Tokens::of(&pieces);
    let goes_on_below =
        close.break_before && close.kind != SyntaxKind::R_PAREN && parens::close_of(p, 0).is_some();
    let instead = if !goes_on_below {
        while_instead(p, test)?
    } else {
        // It's a test only with an operator there, or before the line break: a type may have its `>`
        // below, as in `List<Todo`.
        let before = test
            .before(&["&&"])
            .or_else(|| test.before(&["||"]))
            .or_else(|| {
                let joins = matches!(close.kind, SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE);
                joins.then_some(test)
            });
        while_instead(p, before?)?;
        "while (…) { … }".to_owned()
    };
    Some(parens_with_one_mistake(p, start, |p| {
        let from = p.checkpoint();
        let ((), swallowed) = p.quietly(|p| {
            let _ = expr::parse_expr(p);
            skip_rest_of_header(p);
        });
        let header = p.span_since(from);
        p.report_unless_said(swallowed, header.is_some());
        let Some(header) = header else {
            return;
        };
        let written = format!("{} ({})", start.word(), shown_header(&p.text()[header]));
        p.error_over(
            Code::S159,
            header,
            [Arg::Text(written.into()), write_instead(&instead)],
        );
    }))
}

/// What to write for the header at the cursor, which has no `(`: that alone where its `)` stands
/// there, and otherwise the loop that it tells.
fn write_header(p: &mut Parser<'_>, start: LoopStart) -> WithoutParens<'static> {
    let from = p.current_token_start();
    let end = end_on_line(p, from);
    if end > from && code_at(p, end).kind == SyntaxKind::R_PAREN {
        return WithoutParens::Add;
    }
    WithoutParens::Write(advice_on_line(p, start))
}

/// The advice for the header at the cursor, which has no `(`, as far as it stands on its line.
fn advice_on_line(p: &mut Parser<'_>, start: LoopStart) -> Arg {
    let from = p.current_token_start();
    let mut end = end_on_line(p, from);
    let next = code_at(p, end);
    // The `:` of `todo: Todo of todos` stands before a type, and that of `todo : todos` before the
    // list. Python's ends the header.
    if next.kind == SyntaxKind::COLON {
        let word = word_before_list(p, next).filter(|word| !word.break_before);
        let is_item = !Tokens::of(&p.pieces_in(from..end)).holds(&["of", "in", "as"]);
        let list = word
            .or(is_item.then_some(next))
            .map(|before| code_at(p, before.end));
        if let Some(list) = list.filter(|list| !list.break_before) {
            end = end_on_line(p, list.start);
        }
    }
    let semi = code_at(p, end);
    let key = code_at(p, semi.end);
    if semi.kind == SyntaxKind::SEMI && matches!(&p.text()[key.start..key.end], "key" | "track") {
        end = end_on_line(p, semi.end);
    }
    advice_for(p, start, from..end).unwrap_or_else(|| {
        let header = p.pieces_in(from..end);
        // Markup repeats nothing for a test.
        let test = while_instead(p, Tokens::of(&header)).filter(|_| start.lacks_parens().is_none());
        start.write(test.unwrap_or_else(|| start.example()))
    })
}

/// The item's type and name. A word before the type, or no type, is one error.
pub(super) fn parse_item(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::KW_MUT) {
        // Each turn of the loop declares the item afresh, so it never changes.
        let found = p.found();
        p.error_bump(Code::S020, expected_found(note(NoteId::AType), found, true));
        if at_name_with_no_type(p) {
            decls::parse_name_def(p); // it's the same mistake: `mut` stands where the type goes
            return;
        }
    }
    if let Some(pair) = pair_at(p, 0, Place::Item)
        && !pair.is_in_order(p)
    {
        parse_pair(p, pair);
        return;
    }
    if at_name_with_no_type(p) {
        let name = p.current_range();
        let ty = type_of_loop_item(p, name.start().into());
        let example = format!("{ty} {}", name_to_write(p, 0));
        report_no_type(p, name, example);
        decls::parse_name_def(p);
        return;
    }
    if refuse_declaring_word(p) && !decls::at_type_start(p) {
        return;
    }
    if p.nth_is_contextual_kw(1, "of") && !p.nth_is_contextual_kw(2, "of") {
        decls::parse_type(p); // `of` is the header's own, so there's no name
    } else {
        let _ = decls::parse_type_of_value(p, "");
    }
    if p.at(SyntaxKind::R_PAREN) && p.said_at_cursor() {
        return;
    }
    decls::parse_name_def(p);
}

/// The type to write for a loop's item that has none, where the item starts at byte `from`: what its
/// name or its list's tells, and `string` where neither does.
pub(crate) fn type_of_loop_item(p: &Parser<'_>, from: usize) -> String {
    let mut end = end_on_line(p, from);
    // Java's `:` stands before the list, and a `;` before the key.
    for mark in [SyntaxKind::COLON, SyntaxKind::SEMI] {
        let next = code_at(p, end);
        if next.kind == mark {
            end = end_on_line(p, next.end);
        }
    }
    type_of_item(p, from..end).unwrap_or_else(|| "string".to_owned())
}

/// Whether the item's name stands at the cursor with no type before it: `n of list`. One with a
/// capital reads as a type, unless the `of` after it is the header's own.
fn at_name_with_no_type(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let before_of = p.nth_is_contextual_kw(1, "of");
    if p.current_text()
        .starts_with(|c: char| c.is_ascii_uppercase())
    {
        return before_of && !p.nth_is_contextual_kw(2, "of");
    }
    before_of
        || p.nth_is_contextual_kw(1, "in")
        || matches!(
            p.nth(1),
            SyntaxKind::COLON | SyntaxKind::R_PAREN | SyntaxKind::SEMI | SyntaxKind::EOF
        )
}

/// `of` and the list. Another language's word for it, `in` or `:`, is an error, unless the header
/// has one already (`said`), and a list missing after it is part of the same mistake. Returns
/// whether a list follows.
pub(super) fn parse_of(p: &mut Parser<'_>, said: bool) -> bool {
    if p.at_contextual_kw("in") || p.at(SyntaxKind::COLON) {
        let found = p.found();
        let err = p.start();
        if !said {
            p.error_here(Code::S020, expected_found(token("of"), found, true));
        }
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
        p.note_refused_operator();
    } else if !p.eat_contextual_kw("of") {
        if !said {
            p.error_expected_here(token("of"));
        }
        return false;
    }
    expr::expect_expr_after(p, "of");
    true
}

/// What's left of a header with an error, up to its `)`, as one error node.
pub(super) fn skip_rest_of_header(p: &mut Parser<'_>) {
    let err = p.start();
    while !(matches!(
        p.current(),
        SyntaxKind::R_PAREN | SyntaxKind::L_BRACE | SyntaxKind::EOF
    ) || p.at_enclosing_close_bracket()
        || (p.current_break_before() && at_stmt_start(p) && !closes_below(p)))
    {
        p.skip_construct();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}

/// Whether the cursor stands in a header whose `)` comes further on, with the `{` of a block after it.
/// Then a new line ends nothing.
fn closes_below(p: &mut Parser<'_>) -> bool {
    p.innermost_bracket() == Some(Nest::Header)
        && parens::close_around(p, 0)
            .is_some_and(|(_, mut after)| after.next(p).kind == SyntaxKind::L_BRACE)
}

/// Whether the header counts, as C's does: `number i = 0; i < 3; i += 1`, with or without what
/// stands before the name, or `;;`. With no parentheses, one `;` alone ends the statement.
fn at_counter(p: &mut Parser<'_>) -> bool {
    let mut name = 0;
    while name < 2 && is_word_of_counter(p, name) {
        name += 1;
    }
    if let Some(ty) = type_before_name_at(p, name) {
        name = ty.end;
    }
    let has_no_start = p.at(SyntaxKind::SEMI)
        && (p.innermost_bracket() == Some(Nest::Header) || p.nth(1) == SyntaxKind::SEMI);
    has_no_start || has_value(p, name)
}

/// Whether lookahead token `n` is a word before a counter's type or name: `mut` or `let`.
fn is_word_of_counter(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::KW_MUT || is_declaring_word(p, n)
}

/// The type at lookahead token `n`, however it's written, where a name follows it.
pub(super) fn type_before_name_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    type_in_code_at(p, n).filter(|ty| p.nth(ty.end) == SyntaxKind::NAME)
}

/// A header that counts: one error over it, which stands for whatever is in it, the parentheses it
/// lacks when it `is_bare` included. Its variable is the loop's.
fn parse_counter(p: &mut Parser<'_>, start: LoopStart, is_bare: bool) {
    let (from, before) = (p.checkpoint(), p.last_token_range());
    let swallowed = if is_bare {
        p.bare_header(read_counter)
    } else {
        p.quietly(read_counter).1
    };
    let header = p.span_since(from);
    p.report_unless_said(swallowed, header.is_some());
    let Some(header) = header else {
        return;
    };
    cover_between(p, before, header);
    let word = start.word();
    let written = if is_bare {
        format!("{word} …; …; …")
    } else {
        format!("{word} (…; …; …)")
    };
    let advice = count_instead(p, start, header.into());
    report_header(p, start, header, written, advice);
}

/// Reads a header that counts.
fn read_counter(p: &mut Parser<'_>) {
    let words = p.start();
    while is_word_of_counter(p, 0) {
        p.bump();
    }
    words.complete_unless_empty(p, SyntaxKind::ERROR);
    if type_before_name_at(p, 0).is_some() {
        let _ = parse_type_in_a_mistake(p);
    }
    if p.at(SyntaxKind::NAME) {
        decls::parse_name_def(p);
    }
    skip_rest_of_header(p);
}
