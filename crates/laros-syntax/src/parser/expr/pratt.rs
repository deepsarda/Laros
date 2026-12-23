//! Precedence climbing for binary and prefix expressions
//! (Language specification → Expressions → Precedence; Compiler → 10. The front end → The parser →
//! Its method).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::foreign_ops::{
    OpenPrefix, at_assign_op, bump_infix_word, bump_prefix_word, infix_word_at, prefix_word_at,
};
use crate::parser::expr::postfix::{parse_postfix, parse_postfix_chain};
use crate::parser::expr::{missing_value_after, missing_value_at_line_end, parse_arg_list};
use crate::parser::{CompletedMarker, Marker, Parser, decls, note};

/// Precedence climbing over binary operators, `is`, and refused JS infix operators
/// (Language specification → Expressions → Precedence).
///
/// Binding powers (tightest -> loosest, all left-associative):
/// - 13: `*`, `/`, `%`, refused `**`
/// - 11: `+`, `-`, refused `<<`, `>>`, `>>>`
/// -  9: `<`, `<=`, `>`, `>=`, `is`
/// -  7: `==`, `!=`, refused `===`, `!==`
/// -  5: `&&`, refused `&`, `^`, `|`
/// -  3: `||`
/// -  1: `??`
pub(super) fn parse_expr_bp(
    p: &mut Parser<'_>,
    min_bp: u8,
) -> Option<(CompletedMarker, Option<TopOp>)> {
    let lhs = parse_prefix_and_postfix(p, min_bp)?;
    Some(parse_infix_chain(p, lhs, min_bp))
}

/// Reads on after `lhs`, a whole primary expression, with what an expression may hold after one:
/// members, calls and operators. Gives back `lhs` itself when nothing of the kind follows.
pub(super) fn parse_rest_of_expr(p: &mut Parser<'_>, lhs: CompletedMarker) -> CompletedMarker {
    let lhs = parse_postfix_chain(p, lhs);
    parse_infix_chain(p, lhs, 0).0
}

/// The binary operators after `lhs` that bind tighter than `min_bp`, with their right sides, read
/// in a loop.
fn parse_infix_chain(
    p: &mut Parser<'_>,
    mut lhs: CompletedMarker,
    min_bp: u8,
) -> (CompletedMarker, Option<TopOp>) {
    let mut lhs_op: Option<TopOp> = None;

    loop {
        p.skip_extra_closes(Parser::continues_value_at);
        // `x <<= 2` starts like a shift.
        if p.statement_ends_at_line_break(false) || p.at_tag_on_line_below() || at_assign_op(p, 0) {
            break;
        }

        // Check for refused JS shift (`<<`, `>>`, `>>>`) or bitwise `|` at their natural
        // binding power so `min_bp` is respected and chains remain iterative!
        if let Some(refused_bp) = peek_refused_infix_js_bp(p) {
            if refused_bp <= min_bp {
                break;
            }
            let wrap = lhs.precede(p);
            consume_refused_infix_js_op(p);
            let _ = parse_expr_bp(p, refused_bp);
            lhs = wrap.complete(p, SyntaxKind::BIN_EXPR);
            lhs_op = None;
            continue;
        }

        let Some((op_kind, bp)) = peek_infix_op(p) else {
            break;
        };
        if bp <= min_bp {
            break;
        }

        // `is Type` sits at level 5 (bp 9) and takes a Type on its right.
        if op_kind == SyntaxKind::KW_IS {
            let wrap = lhs.precede(p);
            bump_infix_op(p, op_kind);
            decls::parse_type(p);
            refuse_pattern_after_is(p);
            lhs = wrap.complete(p, SyntaxKind::IS_EXPR);
            lhs_op = None;
            continue;
        }

        // `c as T`: what the value would be is unknown, so the whole is an error node.
        if op_kind == SyntaxKind::NAME {
            let wrap = lhs.precede(p);
            let (word, before) = (p.current_range(), p.checkpoint());
            p.bump(); // `as`
            decls::parse_type(p);
            if let Some(cast) = p.span_since(before) {
                let fix = Arg::Note(NoteId::NoCast, [p.quote(cast)].into());
                p.error_at(Code::S149, word, [p.quote(word), fix]);
            }
            lhs = wrap.complete(p, SyntaxKind::ERROR);
            lhs_op = None;
            continue;
        }

        let op_range = p.current_range();
        let wrap = lhs.precede(p);
        bump_infix_op(p, op_kind);

        let rhs_pair = if missing_value_at_line_end(p, op_display(op_kind)) {
            None
        } else {
            let value = parse_expr_bp(p, bp);
            if value.is_none() {
                missing_value_after(p, op_display(op_kind));
            }
            value
        };
        let rhs_op = rhs_pair.as_ref().and_then(|&(_, op)| op);

        // `??` mixed with `&&` or `||` without parentheses: one error at the side's
        // operator; the tree stays as parsed (Language specification → Expressions → Precedence;
        // Compiler → 10. The front end → The parser → Where a statement ends).
        if op_kind == SyntaxKind::QUESTION_QUESTION {
            if let Some(side) = lhs_op.filter(TopOp::is_logical) {
                report_mixed_nullish(p, side, MixedSide::Left);
            }
            if let Some(side) = rhs_op.filter(TopOp::is_logical) {
                report_mixed_nullish(p, side, MixedSide::Right);
            }
        }

        lhs = wrap.complete(p, SyntaxKind::BIN_EXPR);
        lhs_op = Some(TopOp {
            kind: op_kind,
            range: op_range,
        });
    }

    (lhs, lhs_op)
}

/// `is Circle(r)`: the fields after a case, which only a pattern has, are one error node with one
/// error (Language specification → Expressions → is, rule 1).
fn refuse_pattern_after_is(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::L_PAREN) || p.current_break_before() {
        return;
    }
    let before = p.checkpoint();
    let m = p.start();
    let ((), swallowed) = p.quietly(parse_arg_list);
    m.complete(p, SyntaxKind::ERROR);
    let fields = p.span_since(before);
    if let Some(fields) = fields {
        p.error_at(Code::S170, fields, []);
    }
    p.report_unless_said(swallowed, fields.is_some());
}

/// The operator of a binary node just completed, outside parentheses.
#[derive(Debug, Clone, Copy)]
pub(super) struct TopOp {
    kind: SyntaxKind,
    range: TextRange,
}

impl TopOp {
    fn is_logical(&self) -> bool {
        matches!(self.kind, SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE)
    }
}

/// Which side of a `??` holds the `&&` or `||` node.
#[derive(Debug, Clone, Copy)]
enum MixedSide {
    /// `a || b ?? c`.
    Left,
    /// `a ?? b || c`.
    Right,
}

fn report_mixed_nullish(p: &mut Parser<'_>, side: TopOp, which: MixedSide) {
    let code = match which {
        MixedSide::Right => Code::S018,
        MixedSide::Left => Code::S086,
    };
    p.error_at(code, side.range, [p.quote(side.range)]);
}

/// After "a value is missing after …": the run of binary operators standing there on the
/// same line, up to the first value after one of them, is one error node with no error of
/// its own (Compiler → 10. The front end → The parser → Recovery: `price +* 2`, and rule 1:
/// a run of broken text is one error). The run is read in a loop, so a line of thousands
/// of operators never deepens the Rust stack. A value after one can lack a value of its own
/// (`- * - * …`), which comes back here with no counted opening between: that recursion runs on
/// a stack that grows.
pub(super) fn wrap_stray_infix_operand(p: &mut Parser<'_>) {
    if p.current_break_before() {
        return;
    }
    let Some(mut op) = peek_infix_op(p) else {
        return;
    };
    let m = p.start();
    loop {
        let (op_kind, bp) = op;
        bump_infix_op(p, op_kind);
        let operand = laros_base::maybe_grow(|| parse_expr_bp(p, bp));
        if operand.is_some() || p.current_break_before() {
            break;
        }
        match peek_infix_op(p) {
            Some(next) => op = next,
            None => break,
        }
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// The infix operator at the cursor and its binding power. `>` `=` that touch are `>=`, one token
/// once bumped. Another language's word is the operator it stands for, and `as` a `NAME`.
fn peek_infix_op(p: &mut Parser<'_>) -> Option<(SyntaxKind, u8)> {
    match p.current() {
        SyntaxKind::STAR
        | SyntaxKind::SLASH
        | SyntaxKind::PERCENT
        | SyntaxKind::REFUSED_STAR_STAR => Some((p.current(), 13)),
        SyntaxKind::PLUS | SyntaxKind::MINUS => Some((p.current(), 11)),
        SyntaxKind::LT if p.at_tag_after_tag() || p.at_any_closing_tag() => None,
        SyntaxKind::LT | SyntaxKind::LT_EQ | SyntaxKind::KW_IS => Some((p.current(), 9)),
        SyntaxKind::GT => {
            let is_ge = p.nth(1) == SyntaxKind::EQ && p.nth_is_contiguous_with_prev(1);
            Some((
                if is_ge {
                    SyntaxKind::GT_EQ
                } else {
                    SyntaxKind::GT
                },
                9,
            ))
        }
        SyntaxKind::EQ_EQ
        | SyntaxKind::BANG_EQ
        | SyntaxKind::REFUSED_EQ_EQ_EQ
        | SyntaxKind::REFUSED_BANG_EQ_EQ => Some((p.current(), 7)),
        SyntaxKind::AMP_AMP | SyntaxKind::REFUSED_BIT_AND => Some((p.current(), 5)),
        SyntaxKind::PIPE_PIPE | SyntaxKind::REFUSED_BIT_XOR => Some((p.current(), 3)),
        SyntaxKind::QUESTION_QUESTION => Some((SyntaxKind::QUESTION_QUESTION, 1)),
        SyntaxKind::NAME => match infix_word_at(p, 0)? {
            SyntaxKind::AMP_AMP => Some((SyntaxKind::AMP_AMP, 5)),
            SyntaxKind::PIPE_PIPE => Some((SyntaxKind::PIPE_PIPE, 3)),
            word => Some((word, 9)),
        },
        _ => None,
    }
}

/// The Laros operator a refused JavaScript one is read as in the tree, where there's one
/// with the same meaning: `===` is `==`, `!==` is `!=`, and `x++` is `x +` with its operand
/// missing (Compiler → 10. The front end → The lexers → Errors the lexer finds). Later stages see
/// the Laros operator, so the line gives no second error. The others (`**`, `&`, `^`, `~`) have
/// none and stay as they are, an operator no type has.
pub(super) fn laros_counterpart(kind: SyntaxKind) -> Option<SyntaxKind> {
    match kind {
        SyntaxKind::REFUSED_EQ_EQ_EQ => Some(SyntaxKind::EQ_EQ),
        SyntaxKind::REFUSED_BANG_EQ_EQ => Some(SyntaxKind::BANG_EQ),
        SyntaxKind::REFUSED_PLUS_PLUS => Some(SyntaxKind::PLUS),
        SyntaxKind::REFUSED_MINUS_MINUS => Some(SyntaxKind::MINUS),
        _ => None,
    }
}

/// Bumps the operator [`peek_infix_op`] found as the one token the tree holds for it.
fn bump_infix_op(p: &mut Parser<'_>, kind: SyntaxKind) {
    if kind == SyntaxKind::GT_EQ {
        p.bump_joined(SyntaxKind::GT_EQ, 2);
    } else if p.at(SyntaxKind::NAME) {
        bump_infix_word(p, kind);
    } else {
        p.bump_remap(laros_counterpart(kind));
    }
}

fn op_display(kind: SyntaxKind) -> &'static str {
    match kind {
        SyntaxKind::PLUS => "+",
        SyntaxKind::MINUS => "-",
        SyntaxKind::STAR | SyntaxKind::REFUSED_STAR_STAR => "*",
        SyntaxKind::SLASH => "/",
        SyntaxKind::PERCENT => "%",
        SyntaxKind::LT => "<",
        SyntaxKind::LT_EQ => "<=",
        SyntaxKind::GT => ">",
        SyntaxKind::GT_EQ => ">=",
        SyntaxKind::EQ_EQ | SyntaxKind::REFUSED_EQ_EQ_EQ => "==",
        SyntaxKind::BANG_EQ | SyntaxKind::REFUSED_BANG_EQ_EQ => "!=",
        SyntaxKind::AMP_AMP | SyntaxKind::REFUSED_BIT_AND => "&&",
        SyntaxKind::PIPE_PIPE | SyntaxKind::REFUSED_BIT_XOR => "||",
        SyntaxKind::QUESTION_QUESTION => "??",
        _ => "operator",
    }
}

fn peek_refused_infix_js_bp(p: &mut Parser<'_>) -> Option<u8> {
    match p.current() {
        SyntaxKind::LT if p.nth(1) == SyntaxKind::LT && p.nth_is_contiguous_with_prev(1) => {
            Some(11)
        }
        SyntaxKind::GT if p.nth(1) == SyntaxKind::GT && p.nth_is_contiguous_with_prev(1) => {
            Some(11)
        }
        SyntaxKind::PIPE => Some(5),
        _ => None,
    }
}

fn consume_refused_infix_js_op(p: &mut Parser<'_>) {
    let start = p.checkpoint();
    let (code, which) = match p.current() {
        SyntaxKind::LT => {
            p.bump_joined(SyntaxKind::REFUSED_SHL, 2);
            (Code::S057, NoteId::Shift)
        }
        SyntaxKind::GT => {
            let is_unsigned = p.nth(2) == SyntaxKind::GT && p.nth_is_contiguous_with_prev(2);
            if is_unsigned {
                p.bump_joined(SyntaxKind::REFUSED_USHR, 3);
            } else {
                p.bump_joined(SyntaxKind::REFUSED_SHR, 2);
            }
            (Code::S057, NoteId::Shift)
        }
        SyntaxKind::PIPE => {
            p.bump();
            (Code::S058, NoteId::Or)
        }
        _ => return,
    };
    if let Some(range) = p.span_since(start) {
        p.error_at(code, range, [p.quote(range), note(which)]);
    }
}

/// Parses unary prefix operators (`!`, `-`, `await`, refused `~`) iteratively
/// (Compiler → 10. The front end → The parser → Recovery), then primary + postfix chain
/// iteratively. Whether `kind` is a prefix operator, a refused one included.
pub(super) const fn is_prefix_op(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::BANG
            | SyntaxKind::MINUS
            | SyntaxKind::KW_AWAIT
            | SyntaxKind::REFUSED_BIT_NOT
            | SyntaxKind::REFUSED_PLUS_PLUS
            | SyntaxKind::REFUSED_MINUS_MINUS
    )
}

fn parse_prefix_and_postfix(p: &mut Parser<'_>, min_bp: u8) -> Option<CompletedMarker> {
    let mut opened = Vec::new();
    let mut last_op = "";
    loop {
        if is_prefix_op(p.current()) {
            let m = p.start();
            last_op = p.current_text();
            p.bump();
            opened.push(Opened::Operator(m));
        } else if let Some(word) = prefix_word_at(p) {
            last_op = p.current_text();
            opened.push(Opened::Word(bump_prefix_word(p, word)));
        } else {
            break;
        }
    }

    let mut expr = None;
    if opened.is_empty() {
        expr = parse_postfix(p);
    } else if !missing_value_at_line_end(p, last_op) {
        expr = parse_postfix(p);
        if expr.is_none() {
            missing_value_after(p, last_op);
        }
    }

    for prefix in opened.into_iter().rev() {
        expr = match prefix {
            Opened::Operator(m) => Some(m.complete(p, SyntaxKind::PREFIX_EXPR)),
            Opened::Word(word) => {
                // `not a == b` is `!(a == b)`: Python's binds looser than a comparison.
                if word.takes_comparison() {
                    expr = expr.map(|value| parse_infix_chain(p, value, min_bp.max(5)).0);
                }
                word.close(p, expr)
            }
        };
    }
    expr
}

/// What stands before a value, read and not yet in a node with it.
enum Opened {
    /// A prefix operator.
    Operator(Marker),
    /// Another language's word, like `new`.
    Word(OpenPrefix),
}
