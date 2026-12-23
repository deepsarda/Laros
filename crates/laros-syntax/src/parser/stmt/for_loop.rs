//! `for`, its header (which `@for` in markup shares), and what other languages write in one:
//! a counter, `in`, no type, or an item taken apart. Each is one error, and the names it declares
//! are still known in the body.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::foreign::{
    Place, TypeAt, has_value, is_declaring_word, name_to_write, pair_at, parse_pair,
    parse_type_in_a_mistake, refuse_declaring_word, report_no_type, type_in_code_at,
};
use crate::parser::parts::{self, Names};
use crate::parser::stmt::bare_for;
use crate::parser::stmt::bodies::Bodies;
use crate::parser::stmt::control::{at_unclosed_header_end, eat_stray_at_before_header};
use crate::parser::stmt::{StmtList, at_stmt_start, borrowed};
use crate::parser::{HeaderEnd, Nest, Parser, decls, expected_found, expr, note, token};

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
    if !p.eat(SyntaxKind::KW_FOR) {
        borrowed::refuse_word(p);
    }
    if p.at(SyntaxKind::KW_AWAIT) && p.nth(1) == SyntaxKind::L_PAREN {
        // A `for` waits for what its list needs on its own.
        let found = p.found();
        p.error_bump(Code::S020, expected_found(token("("), found, true));
    }
    if at_item_taken_apart(p) {
        parse_for_with_parts(p, "for", |p, header| bodies.parse_after(p, header));
        m.complete(p, SyntaxKind::ERROR);
        return;
    }
    let header = p.with_ctx(ctx, |p| parse_for_header(p, "for"));
    bodies.parse_after(p, header);
    m.complete(p, SyntaxKind::FOR_STMT);
}

/// `(Type item of list; key item.id)` of a `for` or an `@for`.
pub(crate) fn parse_for_header(p: &mut Parser<'_>, keyword: &str) -> HeaderEnd {
    let is_bare = !p.at(SyntaxKind::L_PAREN);
    parens_with_one_mistake(p, keyword, |p| {
        if at_unclosed_header_end(p) {
            return;
        }
        if at_counter(p) {
            parse_counter(p, keyword);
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
        if p.at(SyntaxKind::SEMI) {
            parse_key(p);
        }
    })
}

/// `; key item.id`, from its `;`.
pub(super) fn parse_key(p: &mut Parser<'_>) {
    let key = p.start();
    p.bump(); // `;`
    if p.at_contextual_kw("key") {
        p.bump();
        expr::expect_expr_after(p, "key");
    } else {
        p.error_expected_here(token("key"));
    }
    key.complete(p, SyntaxKind::FOR_KEY);
}

/// The parentheses after `keyword`, with `inner` in them. What stands before the `)`, or that there
/// is none, is no second mistake after one in them.
fn parens_with_one_mistake(
    p: &mut Parser<'_>,
    keyword: &str,
    inner: impl FnOnce(&mut Parser<'_>),
) -> HeaderEnd {
    if !p.at(SyntaxKind::L_PAREN) {
        return p.keyword_paren_header(keyword, |p| {
            let from = p.checkpoint();
            inner(p);
            if p.found_mistake_since(from) {
                skip_rest_of_header(p);
            }
        });
    }
    let closed = p.nested(Nest::Header, |p| {
        let from = p.checkpoint();
        p.bump(); // `(`
        inner(p);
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

/// The item's type and name. A word before the type, or no type, is one error.
fn parse_item(p: &mut Parser<'_>) {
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
        let example = format!("string {}", name_to_write(p, 0));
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
/// has one already (`said`). Returns whether a list follows.
fn parse_of(p: &mut Parser<'_>, said: bool) -> bool {
    if p.at_contextual_kw("in") || p.at(SyntaxKind::COLON) {
        let found = p.found();
        let err = p.start();
        if !said {
            p.error_here(Code::S020, expected_found(token("of"), found, true));
        }
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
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
        || (p.current_break_before() && at_stmt_start(p)))
    {
        p.skip_construct();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}

/// Whether the header counts, as C's does: `number i = 0; i < 3; i += 1`, with or without what
/// stands before the name, or `;;`.
fn at_counter(p: &mut Parser<'_>) -> bool {
    let mut name = 0;
    while name < 2 && is_word_of_counter(p, name) {
        name += 1;
    }
    if let Some(ty) = type_before_name_at(p, name) {
        name = ty.end;
    }
    p.at(SyntaxKind::SEMI) || has_value(p, name)
}

/// Whether lookahead token `n` is a word before a counter's type or name: `mut` or `let`.
fn is_word_of_counter(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::KW_MUT || is_declaring_word(p, n)
}

/// The type at lookahead token `n`, however it's written, where a name follows it.
fn type_before_name_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    type_in_code_at(p, n).filter(|ty| p.nth(ty.end) == SyntaxKind::NAME)
}

/// A header that counts: one error over it, which stands for whatever is in it. Its variable is the
/// loop's.
fn parse_counter(p: &mut Parser<'_>, keyword: &str) {
    let from = p.checkpoint();
    let (name, swallowed) = p.quietly(|p| {
        let words = p.start();
        while is_word_of_counter(p, 0) {
            p.bump();
        }
        words.complete_unless_empty(p, SyntaxKind::ERROR);
        if type_before_name_at(p, 0).is_some() {
            let _ = parse_type_in_a_mistake(p);
        }
        let name = p.at(SyntaxKind::NAME).then(|| p.current_text());
        if name.is_some() {
            decls::parse_name_def(p);
        }
        skip_rest_of_header(p);
        name.unwrap_or("i")
    });
    let header = p.span_since(from);
    p.report_unless_said(swallowed, header.is_some());
    if let Some(header) = header {
        let written = format!("{keyword} (…; …; …)");
        // Markup's items have keys.
        let key = if keyword.starts_with('@') {
            format!("; key {name}")
        } else {
            String::new()
        };
        let instead = format!("{keyword} (number {name} of List.range(0, 10){key}) {{ … }}");
        p.error_over(
            Code::S159,
            header,
            [Arg::Text(written.into()), expr::write_instead(&instead)],
        );
    }
}

/// Whether the item in the header at the cursor is taken apart: `((string a, number b) of l)`,
/// `([a, b] of l)`, or two of them with no brackets, `(string a, number b of l)`. Without the
/// header's parentheses, only two with no brackets are for certain: `[a, b]` may be the list. And
/// the header is only what stands on its line then, so the line below holds no item of it.
pub(crate) fn at_item_taken_apart(p: &mut Parser<'_>) -> bool {
    let in_parens = p.at(SyntaxKind::L_PAREN);
    if !in_parens && p.current_break_before() {
        return false;
    }
    let start = usize::from(in_parens);
    let first = start + usize::from(is_declaring_word(p, start));
    match p.nth(first) {
        SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => in_parens,
        SyntaxKind::L_PAREN => in_parens && type_in_code_at(p, first).is_none(),
        _ => {
            let name = type_before_name_at(p, first).map_or(first, |ty| ty.end);
            p.nth(name) == SyntaxKind::NAME && p.nth(name + 1) == SyntaxKind::COMMA
        }
    }
}

/// A `for` or an `@for`, as its `keyword` says, whose item is taken apart, from its header on: one
/// error over the parts. It has no one item, so its caller makes it an error node, where the block
/// written here holds what the parts declare and the `body` that uses them.
pub(crate) fn parse_for_with_parts(
    p: &mut Parser<'_>,
    keyword: &str,
    body: impl FnOnce(&mut Parser<'_>, HeaderEnd),
) {
    let scope = p.start();
    let header = parens_with_one_mistake(p, keyword, |p| {
        let from = p.checkpoint();
        if is_declaring_word(p, 0) {
            let word = p.start();
            p.bump();
            word.complete(p, SyntaxKind::ERROR);
        }
        // The error over the parts stands for the rest of the header too.
        let (parts, swallowed) = p.quietly(|p| {
            if matches!(
                p.current(),
                SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE
            ) {
                parts::parse_parts(p, Names::Values);
            } else {
                parts::parse_part_list(p, Names::Values);
            }
            let parts = p.span_since(from);
            if parse_of(p, true) {
                skip_rest_of_header(p);
            }
            parts
        });
        p.report_unless_said(swallowed, parts.is_some());
        if let Some(parts) = parts {
            report_parts(p, keyword, parts);
        }
    });
    body(p, header);
    scope.complete(p, SyntaxKind::BLOCK);
}

/// Reports the `parts` that the `for` or `@for` of `keyword` takes its item apart into.
fn report_parts(p: &mut Parser<'_>, keyword: &str, parts: TextRange) {
    let written = parts::on_one_line(&p.text()[parts]);
    let written = format!("{keyword} ({written} of …)");
    let advice = parts::loop_instead(p, keyword, parts);
    p.error_over(Code::S159, parts, [Arg::Text(written.into()), advice]);
}
