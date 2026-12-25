//! What goes on after a value: its members, its calls, its indexes and its `?` (Language
//! specification → Expressions → Precedence).

use laros_diagnostics::{
    NoteId,
    messages::{S089, S140},
};

use crate::SyntaxKind;
use crate::lexer::type_args_start;
use crate::parser::expr::arrow_member::{ArrowMembers, at_arrow_member};
use crate::parser::expr::foreign_infix::{at_elvis, at_not_equal, starts_right_side};
use crate::parser::expr::null_signs::{NullSigns, at_chained_bracket, at_claim};
use crate::parser::expr::operators::laros_counterpart;
use crate::parser::expr::steps::{StepSign, Target};
use crate::parser::expr::ternary::{at_colon, at_ternary, note_choice, parse_question};
use crate::parser::expr::{atoms, expect_expr_in, parse_arg_list, parse_string_expr};
use crate::parser::nesting::close_text;
use crate::parser::{
    Checkpoint, CompletedMarker, Nest, Parser, decls, either, expected_found, note, quoted,
};

/// Parses primary expression followed by an iterative chain of postfix operations.
pub(super) fn parse_postfix(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let start = p.checkpoint();
    let lhs = atoms::parse_primary(p)?;
    Some(parse_chain(p, lhs, start))
}

/// The postfix operations after `lhs`, a value that was read before.
pub(super) fn parse_postfix_chain(p: &mut Parser<'_>, lhs: CompletedMarker) -> CompletedMarker {
    let start = p.checkpoint();
    parse_chain(p, lhs, start)
}

/// The postfix operations after `lhs`, read since `start`, in a loop: `.field`, `?.field`,
/// `<TypeArgs>(args)`, `(args)`, `[index]`, `?`, refused `++`/`--`, [`!`, `?.[index]` and
/// `?.(args)`](NullSigns), and [`->field`](ArrowMembers). Inside brackets a `(` or a `[` on the line
/// below goes on too, since no line break ends anything there (Language specification → Lexical
/// structure → Statements and line breaks, rule 3).
fn parse_chain(p: &mut Parser<'_>, mut lhs: CompletedMarker, start: Checkpoint) -> CompletedMarker {
    let mut question = None;
    let mut signs = NullSigns::new(start);
    let mut arrows = ArrowMembers::default();
    loop {
        p.skip_extra_closes(Parser::continues_value_at);
        match p.current() {
            SyntaxKind::BANG if at_claim(p, lhs) => lhs = signs.parse_claim(p, lhs),
            SyntaxKind::QUESTION_DOT if at_chained_bracket(p) => lhs = signs.parse_chained(p, lhs),
            SyntaxKind::DOT => lhs = parse_field_suffix(p, lhs),
            SyntaxKind::MINUS | SyntaxKind::QUESTION if at_arrow_member(p, lhs) => {
                if p.at(SyntaxKind::QUESTION) {
                    signs.note_optional_member();
                }
                lhs = arrows.parse_member(p, lhs);
            }
            SyntaxKind::QUESTION_DOT => {
                signs.note_optional_member();
                lhs = parse_field_suffix(p, lhs);
            }
            SyntaxKind::LT if at_call_type_args(p) => {
                // The name in `new Map<string, number>()` is in an error node.
                let named = matches!(
                    lhs.kind(p),
                    SyntaxKind::PATH_EXPR | SyntaxKind::FIELD_EXPR | SyntaxKind::ERROR
                ) && !p.current_break_before();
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
                    p.error_at(
                        S140 {
                            types: p.quote(types),
                        },
                        types,
                    );
                }
                parse_arg_list(p);
                lhs = wrap.complete(p, SyntaxKind::CALL_EXPR);
            }
            SyntaxKind::LT if at_type_args_of_string(p) => {
                let wrap = lhs.precede(p);
                decls::parse_type_arg_list(p, None);
                if p.at(SyntaxKind::BAD_STRING) {
                    take_refused_string(p);
                }
                lhs = wrap.complete(p, SyntaxKind::CALL_EXPR);
            }
            SyntaxKind::BAD_STRING if at_string_of_call(p) => {
                let wrap = lhs.precede(p);
                take_refused_string(p);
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
                // The value is all, or a part, of what a choice tests.
                if at_ternary(p) {
                    break;
                }
                let (tried, read) = parse_question(p, lhs);
                lhs = tried;
                question = Some(read);
            }
            // On the line below, one before a value is that value's: `++b`.
            SyntaxKind::REFUSED_PLUS_PLUS | SyntaxKind::REFUSED_MINUS_MINUS
                if !p.current_break_before() || !starts_right_side(p.nth(1)) =>
            {
                // `x++` is read as `x +` with its operand missing (Compiler → 10. The front end →
                // The lexers → Errors the lexer finds), so the tree stays valid.
                signs.report(p);
                arrows.report(p);
                let target = Target::of(p, lhs);
                let wrap = lhs.precede(p);
                let (kind, at) = (p.current(), p.current_range());
                p.bump_remap(laros_counterpart(kind));
                // Nothing has to follow, unlike the `+` it's read as.
                p.last_token_can_end_stmt = true;
                if let Some(target) = target {
                    StepSign::read(p, kind, at).write_out(p, target);
                }
                lhs = wrap.complete(p, SyntaxKind::BIN_EXPR);
            }
            _ => break,
        }
    }
    signs.report(p);
    arrows.report(p);
    if let Some(question) = question
        && at_colon(p, lhs, question)
    {
        note_choice(p, question);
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

/// Whether the string at the cursor is one in backticks straight behind a call or an index, which tags
/// it in JavaScript: ``styled(Link)`…` ``.
fn at_string_of_call(p: &mut Parser<'_>) -> bool {
    let start = usize::from(p.current_range().start());
    let (before, string) = p.text().split_at(start);
    before.ends_with([')', ']']) && string.starts_with('`')
}

/// Whether the `<` at the cursor opens type arguments with a string in backticks straight behind them,
/// as in TypeScript's ``styled.h1<Props>`…` ``. The string's one error says to write a call, which is
/// what the two are read as.
fn at_type_args_of_string(p: &mut Parser<'_>) -> bool {
    /// How far the backtick is looked for, in bytes.
    const MOST_AHEAD: usize = 1_000;
    let start = usize::from(p.current_range().start());
    if p.text()[..start].ends_with(char::is_whitespace) {
        return false;
    }
    let ahead = &p.text().as_bytes()[start..];
    let ahead = &ahead[..ahead.len().min(MOST_AHEAD)];
    let closing = ahead.windows(2).position(|pair| pair == b">`");
    closing.is_some_and(|at| type_args_start(&p.text()[..=start + at]) == Some(start))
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
    parse_member_name(p);
    wrap.complete(p, SyntaxKind::FIELD_EXPR)
}

/// The name of the member that the `.` or `?.` before the cursor reads.
pub(super) fn parse_member_name(p: &mut Parser<'_>) {
    if p.at_item_below_dot() {
        p.error_expected_here(note(NoteId::AMemberName));
    } else if p.at_member_name() {
        p.bump();
        // Member name after `.` can always end a statement (Language specification → Lexical
        // structure → Statements and line breaks).
        p.last_token_can_end_stmt = true;
    } else if p.at(SyntaxKind::TAGGED_STRING_NAME) {
        take_member_touching_string(p);
    } else {
        p.error_expected_here(note(NoteId::AMemberName));
        wrap_stray_member_dots(p);
    }
}

/// A member's name with a string straight behind it. The lexer calls that a tagged string, but only a
/// name of its own tags one (Language specification → Lexical structure → Tagged strings, rule 1), so
/// this is the member. A string with an error of its own is an error node behind it, and that error is
/// the one: JavaScript's, as in ``styled.button`…` ``, and one left open, as in `"a @{x.y">`, whose hole
/// misses its `}` (Compiler → 10. The front end → The lexers → How one mode is built).
fn take_member_touching_string(p: &mut Parser<'_>) {
    p.bump_remap(Some(SyntaxKind::NAME));
    if p.at(SyntaxKind::BAD_STRING) || decls::string_left_open_at(p, 0) {
        take_refused_string(p);
    }
    p.last_token_can_end_stmt = true;
}

/// The string at the cursor, which tags what's before it as none can in Laros: an error node, whose
/// error is the string's own.
fn take_refused_string(p: &mut Parser<'_>) {
    let string = p.start();
    parse_string_expr(p);
    string.complete(p, SyntaxKind::ERROR);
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
        let inside = p.checkpoint();
        expect_expr_in(p, "", S089 {});
        p.drop_edits_of_joints(inside);
        let item_of = below.filter(|_| p.at(SyntaxKind::COMMA));
        if let Some(close) = item_of {
            let found = quoted(p.quote(open));
            let expected = either(",", close_text(close));
            p.error_at(expected_found(expected, found, false), open);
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
