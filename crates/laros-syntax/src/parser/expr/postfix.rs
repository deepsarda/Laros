//! What goes on after a value: its members, its calls, its indexes and its `?` (Language
//! specification → Expressions → Precedence).

use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::foreign_infix::{at_elvis, at_not_equal, starts_right_side};
use crate::parser::expr::pratt::laros_counterpart;
use crate::parser::expr::ternary::{
    at_colon, at_ternary, parse_after_colon, parse_question, parse_ternary,
};
use crate::parser::expr::{atoms, expect_expr_in, parse_arg_list};
use crate::parser::nesting::close_text;
use crate::parser::{CompletedMarker, Nest, Parser, decls, either, expected_found, note, quoted};

/// Parses primary expression followed by an iterative chain of postfix operations.
pub(super) fn parse_postfix(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let lhs = atoms::parse_primary(p)?;
    Some(parse_postfix_chain(p, lhs))
}

/// The postfix operations after `lhs`, read in a loop: `.field`, `?.field`, `<TypeArgs>(args)`,
/// `(args)`, `[index]`, `?`, refused `++`/`--`. Inside brackets a `(` or a `[` on the line below
/// goes on too, since no line break ends anything there (Language specification → Lexical structure
/// → Statements and line breaks, rule 3).
pub(super) fn parse_postfix_chain(p: &mut Parser<'_>, mut lhs: CompletedMarker) -> CompletedMarker {
    let mut question = None;
    loop {
        p.skip_extra_closes(Parser::continues_value_at);
        match p.current() {
            SyntaxKind::DOT | SyntaxKind::QUESTION_DOT => lhs = parse_field_suffix(p, lhs),
            SyntaxKind::LT if at_call_type_args(p) => {
                let named = matches!(lhs.kind(p), SyntaxKind::PATH_EXPR | SyntaxKind::FIELD_EXPR)
                    && !p.current_break_before();
                let wrap = lhs.precede(p);
                let before = p.checkpoint();
                decls::parse_type_arg_list(p, None);
                // Only a name can be a generic function's, on its own line. After any other value,
                // `<` is less-than (Language specification → Markup → Modes → Where a tag can start,
                // rule 3), and a comparison with a type, compared again, is never right: what was
                // meant is this.
                if !named
                    && !p.found_mistake_since(before)
                    && let Some(types) = p.span_since(before)
                {
                    p.error_at(Code::S140, types, [p.quote(types)]);
                }
                parse_arg_list(p);
                lhs = wrap.complete(p, SyntaxKind::CALL_EXPR);
            }
            SyntaxKind::L_PAREN if !p.statement_ends_at_line_break(false) => {
                let wrap = lhs.precede(p);
                parse_arg_list(p);
                lhs = wrap.complete(p, SyntaxKind::CALL_EXPR);
            }
            SyntaxKind::L_BRACKET if !p.statement_ends_at_line_break(false) => {
                let (index, is_whole) = parse_index(p, lhs);
                lhs = index;
                if !is_whole {
                    break;
                }
            }
            SyntaxKind::QUESTION if !at_elvis(p) => {
                if at_ternary(p) {
                    lhs = parse_ternary(p, lhs);
                } else {
                    let (tried, read) = parse_question(p, lhs);
                    lhs = tried;
                    question = Some(read);
                }
            }
            // On the line below, one before a value is that value's: `++b`.
            SyntaxKind::REFUSED_PLUS_PLUS | SyntaxKind::REFUSED_MINUS_MINUS
                if !p.current_break_before() || !starts_right_side(p.nth(1)) =>
            {
                // The lexer reported it (`S014`). `x++` is read as `x +` with its operand
                // missing (Compiler → 10. The front end → The lexers → Errors the lexer finds), so
                // the tree stays valid.
                let wrap = lhs.precede(p);
                let counterpart = laros_counterpart(p.current());
                p.bump_remap(counterpart);
                lhs = wrap.complete(p, SyntaxKind::BIN_EXPR);
            }
            _ => break,
        }
    }
    if let Some(question) = question
        && at_colon(p, lhs, question)
    {
        lhs = parse_after_colon(p, lhs, question);
    }
    lhs
}

/// Whether type arguments and a call's `(` stand at the cursor, after a value. On the line below it
/// they're an error, since they open on the line of the function's name, but nothing else can be
/// meant (Language specification → Lexical structure → Statements and line breaks, rule 2). Only
/// between statements may a tag start there.
fn at_call_type_args(p: &mut Parser<'_>) -> bool {
    if p.at_tag_after_tag() || at_not_equal(p) || !p.is_expr_type_args_call() {
        return false;
    }
    !p.current_break_before()
        || (p.nth_is_contiguous_with_prev(1)
            && (p.innermost_bracket() == Some(Nest::Fields)
                || p.goes_on_over_lines()
                || (p.at_type_word_in_angles() && !p.in_bare_header()))
            && !at_element_closed_on_line(p))
}

/// Whether the closing tag of the name after the `<` at the cursor stands on its line, as in
/// `<Card>(note)</Card>`: an element then, though a `(` follows the `>` as it does type arguments.
fn at_element_closed_on_line(p: &mut Parser<'_>) -> bool {
    let start = usize::from(p.nth_range(1).start());
    let name = p.nth_text(1);
    let line = p.text()[start..].lines().next().unwrap_or_default();
    line.match_indices("</")
        .any(|(at, open)| line[at + open.len()..].starts_with(name))
}

/// `lhs.name` or `lhs?.name`, at the `.` or `?.`: a `FIELD_EXPR`. With no name after it, the line
/// below stays whole where it's an item of its own.
pub(crate) fn parse_field_suffix(p: &mut Parser<'_>, lhs: CompletedMarker) -> CompletedMarker {
    let wrap = lhs.precede(p);
    p.bump();
    if p.at_item_below_dot() {
        p.error_expected_here(note(NoteId::AMemberName));
    } else if p.at_member_name() {
        p.bump();
        // Member name after `.` can always end a statement (Language specification → Lexical
        // structure → Statements and line breaks).
        p.last_token_can_end_stmt = true;
    } else {
        p.error_expected_here(note(NoteId::AMemberName));
        wrap_stray_member_dots(p);
    }
    wrap.complete(p, SyntaxKind::FIELD_EXPR)
}

/// After "expected a member name" at a `.` or `?.`: the run of them standing there on the
/// same line, with the member name after the last, is one error node with no error of its
/// own (Recovery, rule 1: a run of broken text is one error).
fn wrap_stray_member_dots(p: &mut Parser<'_>) {
    let at_dot = |p: &mut Parser<'_>| {
        matches!(p.current(), SyntaxKind::DOT | SyntaxKind::QUESTION_DOT)
            && !p.current_break_before()
    };
    if !at_dot(p) {
        return;
    }
    let m = p.start();
    while at_dot(p) {
        p.bump();
    }
    if p.at_member_name() && !p.current_break_before() {
        p.bump();
        p.last_token_can_end_stmt = true;
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// `lhs[index]`, at the `[`: an `INDEX_EXPR`.
pub(crate) fn parse_index_suffix(p: &mut Parser<'_>, lhs: CompletedMarker) -> CompletedMarker {
    parse_index(p, lhs).0
}

/// [`parse_index_suffix`], and whether it was an index. One that starts a line and holds a `,` is
/// the next item of the list around it, with no `,` before it: `[3, 4]` on the line below
/// `[1, 2]`. That's the list's one error, and what follows is the list's to read.
fn parse_index(p: &mut Parser<'_>, lhs: CompletedMarker) -> (CompletedMarker, bool) {
    let list = p.innermost_bracket().and_then(Nest::close);
    let open = p.current_range();
    let below = list.filter(|_| p.current_break_before());
    let wrap = lhs.precede(p);
    let is_whole = p.nested(Nest::Bracket, |p| {
        p.bump(); // `[`
        expect_expr_in(p, Code::S089, []);
        let item_of = below.filter(|_| p.at(SyntaxKind::COMMA));
        if let Some(close) = item_of {
            let found = quoted(p.quote(open));
            let args = expected_found(either(",", close_text(close)), found, false);
            p.error_at(Code::S020, open, args);
            let rest = p.start();
            while !p.at(SyntaxKind::R_BRACKET)
                && !p.at(SyntaxKind::EOF)
                && !p.at_enclosing_close_bracket()
            {
                p.skip_construct();
            }
            rest.complete(p, SyntaxKind::ERROR);
            p.eat(SyntaxKind::R_BRACKET);
        } else {
            p.expect_close();
        }
        item_of.is_none()
    });
    let index = wrap.complete(p, SyntaxKind::INDEX_EXPR);
    (index, is_whole.unwrap_or(true))
}
