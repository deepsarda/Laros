//! Precedence climbing for binary and prefix expressions
//! (Language specification → Expressions → Precedence; Compiler → 10. The front end → The parser →
//! Its method).

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::expr::assign_ops::at_assign_op;
use crate::parser::expr::called_class::{
    at_object_with_fields, at_uncalled_class, parse_uncalled_class,
};
use crate::parser::expr::condition_decl::{declaration_at, parse_declaration};
use crate::parser::expr::foreign_infix::{ForeignInfix, foreign_infix_at, parse_unlike};
use crate::parser::expr::foreign_ops::{
    OpenPrefix, bump_prefix_word, new_value_at, prefix_word_at,
};
use crate::parser::expr::if_after_value::{at_if_after_value, parse_if_after_value};
use crate::parser::expr::is_test::parse_is_test;
use crate::parser::expr::misplaced_assign::{
    Named, at_declared, parse_as_comparison, parse_declared,
};
use crate::parser::expr::mixed_nullish::{Mixed, refuse_mix};
use crate::parser::expr::operators::{
    COMPARISON, bump_infix_op, is_prefix_op, is_refused, op_display, peek_infix_op,
};
use crate::parser::expr::postfix::{parse_postfix, parse_postfix_chain};
use crate::parser::expr::record_map::parse_record_expr;
use crate::parser::expr::refused::{Powers, RefusedInfix, RefusedPrefix, Side};
use crate::parser::expr::steps::{StepSign, Target, put_behind};
use crate::parser::expr::ternary::{goes_on_as_ternary, parse_ternary};
use crate::parser::expr::test_before::TestBefore;
use crate::parser::expr::{
    directly_in_arms, foreign_arms, missing_value_after, missing_value_at_line_end,
};
use crate::parser::{Checkpoint, CompletedMarker, Marker, Parser};

/// Precedence climbing over binary operators, `is`, and refused JS infix operators
/// (Language specification → Expressions → Precedence).
///
/// Binding powers (tightest -> loosest, all left-associative). A refused operator binds as it does in
/// JavaScript, so that its advice has the values that it's between:
/// - 16: refused `**`
/// - 15: `*`, `/`, `%`
/// - 13: `+`, `-`
/// - 12: refused `<<`, `>>`, `>>>`
/// - 11: `<`, `<=`, `>`, `>=`, `is`
/// -  9: `==`, `!=`, refused `===`, `!==`
/// -  8, 7, 6: refused `&`, `^`, `|`
/// -  5: `&&`
/// -  3: `||`
/// -  1: `??`
///
/// JavaScript's `a ? b : c` and Python's `b if a else c` bind looser than any of them.
pub(super) fn parse_expr_bp(p: &mut Parser<'_>, min_bp: u8) -> Option<ReadExpr> {
    let from = p.checkpoint();
    let read = parse_operators(p, min_bp)?;
    Some(if min_bp == 0 {
        parse_rest_of_choice(p, read, from)
    } else {
        read
    })
}

/// Another language's choice between two values, where one goes on after `read`, a whole expression read
/// since `from`. Gives back `read` itself when none does.
pub(super) fn parse_rest_of_choice(
    p: &mut Parser<'_>,
    read: ReadExpr,
    from: Checkpoint,
) -> ReadExpr {
    if goes_on_as_ternary(p, read) {
        parse_ternary(p, read)
    } else if at_if_after_value(p) {
        parse_if_after_value(p, read, from)
    } else {
        read
    }
}

/// [`parse_expr_bp`] up to a `?` or an `if` that goes on with the value as another language's.
pub(super) fn parse_operators(p: &mut Parser<'_>, min_bp: u8) -> Option<ReadExpr> {
    let lhs = parse_prefix_and_postfix(p, min_bp)?;
    Some(parse_infix_chain(p, lhs, min_bp))
}

/// An expression just read.
#[derive(Debug, Clone, Copy)]
pub(super) struct ReadExpr {
    pub(super) whole: CompletedMarker,
    /// The operand it ends with, `b.c` in `!a && !b.c`: what a `=` after it would give a value.
    /// `None` when that one is missing, which is reported.
    pub(super) last: Option<CompletedMarker>,
    /// Whether it ends with a [`name := value`](parse_declared), which has its error.
    pub(super) declares: bool,
    /// Whether it ends with a type, as `a is Todo` does.
    pub(super) ends_with_type: bool,
    /// Its operator, for a binary node.
    pub(super) op: Option<TopOp>,
}

impl ReadExpr {
    /// `whole`, a single operand.
    pub(super) const fn operand(whole: CompletedMarker) -> Self {
        Self::ending_with(whole, Some(whole))
    }

    /// `whole`, a node whose last operand is `last`, or lacks it.
    pub(super) const fn ending_with(whole: CompletedMarker, last: Option<CompletedMarker>) -> Self {
        Self {
            whole,
            last,
            declares: false,
            ends_with_type: false,
            op: None,
        }
    }

    /// `whole`, a node that ends with a type.
    pub(super) const fn ending_with_type(whole: CompletedMarker) -> Self {
        Self {
            ends_with_type: true,
            ..Self::operand(whole)
        }
    }

    /// `whole`, a [`name := value`](parse_declared), where `value` is what was read, if any was.
    pub(super) fn declaration(whole: CompletedMarker, value: Option<Self>) -> Self {
        Self {
            declares: true,
            ..Self::ending_with(whole, value.and_then(Self::before_assignment))
        }
    }

    /// What a `=` after it has on its left, where it's the right side of another assignment: all of
    /// it, or the value of the declaration it ends with.
    pub(super) const fn before_assignment(self) -> Option<CompletedMarker> {
        if self.declares {
            self.last
        } else {
            Some(self.whole)
        }
    }
}

/// Reads on after `lhs`, a whole primary expression, with what an expression may hold after one:
/// members, calls and operators. Gives back `lhs` itself when nothing of the kind follows.
pub(super) fn parse_rest_of_expr(p: &mut Parser<'_>, lhs: CompletedMarker) -> CompletedMarker {
    let read = parse_rest_of_operand(p, lhs, 0);
    if goes_on_as_ternary(p, read) {
        parse_ternary(p, read).whole
    } else {
        read.whole
    }
}

/// The same for an operand of an operator that binds as tight as `bp`: with the operators after it
/// that bind tighter.
pub(super) fn parse_rest_of_operand(
    p: &mut Parser<'_>,
    operand: CompletedMarker,
    bp: u8,
) -> ReadExpr {
    let operand = parse_postfix_chain(p, operand);
    parse_infix_chain(p, ReadExpr::operand(operand), bp)
}

/// The binary operators after `lhs` that bind tighter than `min_bp`, with their right sides, read
/// in a loop.
fn parse_infix_chain(p: &mut Parser<'_>, first: ReadExpr, min_bp: u8) -> ReadExpr {
    let mut lhs = first;
    let mut compared = false;
    let mut powers = Powers::default();

    loop {
        p.skip_extra_closes(Parser::continues_value_at);
        if !p.at(SyntaxKind::REFUSED_STAR_STAR) {
            powers.write_out(p);
        }
        if p.statement_ends_at_line_break(false) || p.at_tag_on_line_below() {
            break;
        }
        // `x <<= 2` starts like a shift.
        if at_assign_op(p, 0) {
            if !p.at(SyntaxKind::EQ) || !p.in_condition() || COMPARISON <= min_bp {
                break;
            }
            lhs = parse_as_comparison(p, lhs, compared);
            compared = true;
            continue;
        }

        // One that Laros has nothing alike for binds as in its own language, so what stands around
        // it reads as it was meant, and a chain of them never deepens the Rust stack.
        if let Some(unlike) = unlike_infix_at(p) {
            if unlike.binding_power() <= min_bp {
                break;
            }
            lhs = parse_unlike(p, lhs, unlike);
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
            // Kotlin's `is Sent -> …` is the next arm.
            if p.current_break_before() && directly_in_arms(p) && foreign_arms::starts_at(p, 0) {
                break;
            }
            lhs = parse_is_test(p, lhs, bp, min_bp);
            continue;
        }

        let op_range = p.current_range();
        let left = if is_refused(op_kind) {
            Side::of(p, left_operand(p, lhs, op_kind))
        } else {
            None
        };
        let left_of_nullish = if op_kind == SyntaxKind::QUESTION_QUESTION {
            Mixed::of(p, lhs)
        } else {
            None
        };
        let test = TestBefore::of(p, lhs.whole, op_kind);
        let wrap = lhs.whole.precede(p);
        bump_infix_op(p, op_kind);
        let refused = left.map(|left| RefusedInfix::read(p, op_kind, op_range, left));

        let rhs = parse_right_side(p, op_display(op_kind), bp);
        if let Some((test, rhs)) = test.zip(rhs) {
            put_behind(p, test, rhs.whole);
        }
        if let Some(refused) = refused {
            if op_kind == SyntaxKind::REFUSED_STAR_STAR {
                powers.push(p, refused, rhs);
            } else {
                refused.write_out(p, rhs);
            }
        }
        if let Some(left) = left_of_nullish {
            refuse_mix(p, left, rhs.and_then(|rhs| Mixed::of(p, rhs)));
        }

        let op = TopOp {
            kind: op_kind,
            range: op_range,
            joins_logical: [Some(lhs), rhs]
                .map(|side| side.and_then(|side| side.op).is_some_and(TopOp::is_logical)),
        };
        lhs = binary(wrap.complete(p, SyntaxKind::BIN_EXPR), rhs, Some(op));
    }
    powers.write_out(p);

    lhs
}

/// What stands on the left of `op`, after `lhs`. In `-a ** 2` that's the `a`: a sign before it is the
/// whole power's.
fn left_operand(p: &Parser<'_>, lhs: ReadExpr, op: SyntaxKind) -> ReadExpr {
    let has_sign = op == SyntaxKind::REFUSED_STAR_STAR
        && lhs.whole.kind(p) == SyntaxKind::PREFIX_EXPR
        && lhs.whole.own_token(p) == Some(SyntaxKind::MINUS);
    lhs.last.filter(|_| has_sign).map_or(lhs, ReadExpr::operand)
}

/// The right side of the operator `op`, which was just taken and binds as tight as `bp`. One that's
/// missing is reported.
pub(super) fn parse_right_side(p: &mut Parser<'_>, op: &str, bp: u8) -> Option<ReadExpr> {
    if missing_value_at_line_end(p, op) {
        return None;
    }
    let right = parse_expr_bp(p, bp);
    if right.is_none() {
        missing_value_after(p, op);
    }
    right
}

/// `whole`, a binary node, with its operator and its right side, if it has one.
pub(super) fn binary(whole: CompletedMarker, rhs: Option<ReadExpr>, op: Option<TopOp>) -> ReadExpr {
    ReadExpr {
        whole,
        last: rhs.and_then(|rhs| rhs.last),
        declares: rhs.is_some_and(|rhs| rhs.declares),
        ends_with_type: rhs.is_some_and(|rhs| rhs.ends_with_type),
        op,
    }
}

/// The operator of a binary node just completed, outside parentheses.
#[derive(Debug, Clone, Copy)]
pub(super) struct TopOp {
    pub(super) kind: SyntaxKind,
    pub(super) range: TextRange,
    /// Whether the value on each side of it is one of `&&` or `||` itself.
    pub(super) joins_logical: [bool; 2],
}

impl TopOp {
    /// Whether it's `&&` or `||`.
    pub(super) const fn is_logical(self) -> bool {
        matches!(self.kind, SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE)
    }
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

/// The operator of another language at the cursor that Laros has nothing alike for.
fn unlike_infix_at(p: &mut Parser<'_>) -> Option<ForeignInfix> {
    foreign_infix_at(p).filter(|op| op.counterpart().is_none())
}

/// Reads the operators before a value (`!`, `-`, `await`, refused `~`) in a loop (Compiler → 10. The front
/// end → The parser → Recovery), then the value and what goes on after it.
fn parse_prefix_and_postfix(p: &mut Parser<'_>, min_bp: u8) -> Option<ReadExpr> {
    let mut opened = Vec::new();
    // `new Date` and its like, which is an operand itself, with what goes on after it.
    let mut made = None;
    let mut last_op = "";
    let mut missing = false;
    loop {
        // `"c": -` above `-1: 1`, whose `-` is the next entry's.
        if !opened.is_empty() && missing_value_at_line_end(p, last_op) {
            missing = true;
            break;
        }
        if is_prefix_op(p.current()) {
            let m = p.start();
            let (kind, at) = (p.current(), p.current_range());
            last_op = p.current_text();
            p.bump();
            if is_refused(kind) {
                p.note_refused_operator();
            }
            opened.push(match kind {
                SyntaxKind::REFUSED_BIT_NOT => Opened::Not(m, RefusedPrefix::read(p, at)),
                SyntaxKind::REFUSED_PLUS_PLUS | SyntaxKind::REFUSED_MINUS_MINUS => {
                    Opened::Step(m, StepSign::read(p, kind, at))
                }
                _ => Opened::Operator(m),
            });
        } else if let Some(value) = new_value_at(p) {
            made = Some(value);
            break;
        } else if let Some(word) = prefix_word_at(p) {
            last_op = p.current_text();
            opened.push(Opened::Word(bump_prefix_word(p, word)));
        } else {
            break;
        }
    }

    let mut expr = None;
    let mut last = None;
    let mut declares = false;
    let mut ends_with_type = false;
    if opened.is_empty() && made.is_none() {
        // A declaration's value goes on to the condition's end, so nothing binds tighter to it.
        if min_bp < COMPARISON
            && let Some(pair) = declaration_at(p)
        {
            return Some(ReadExpr::operand(parse_declaration(p, pair)));
        }
        // The first operand may be the target of an assignment, which only its reader knows.
        return if min_bp > 0 {
            parse_operand(p)
        } else {
            parse_postfix(p).map(ReadExpr::operand)
        };
    } else if !missing {
        let after_new = matches!(opened.last(), Some(Opened::Word(word)) if word.is_new());
        let read = match made {
            Some(value) => Some(ReadExpr::operand(value.parse(p))),
            None if after_new && at_object_with_fields(p) => {
                let record = parse_record_expr(p, Named::FieldOfNew);
                Some(ReadExpr::operand(parse_postfix_chain(p, record)))
            }
            None if after_new && at_uncalled_class(p) => {
                parse_uncalled_class(p).map(ReadExpr::operand)
            }
            None => parse_operand(p),
        };
        if read.is_none() {
            missing_value_after(p, last_op);
        }
        expr = read.map(|read| read.whole);
        last = read.and_then(|read| read.last);
        declares = read.is_some_and(|read| read.declares);
    }

    for prefix in opened.into_iter().rev() {
        expr = match prefix {
            Opened::Operator(m) => Some(m.complete(p, SyntaxKind::PREFIX_EXPR)),
            Opened::Not(m, sign) => {
                if let Some(value) = expr {
                    sign.write_out(p, value);
                }
                Some(m.complete(p, SyntaxKind::PREFIX_EXPR))
            }
            Opened::Step(m, sign) => {
                if let Some(target) = expr.and_then(|value| Target::of(p, value)) {
                    sign.write_out(p, target);
                }
                Some(m.complete(p, SyntaxKind::PREFIX_EXPR))
            }
            Opened::Word(word) => {
                // `not a == b` is `!(a == b)`: Python's binds looser than a comparison.
                if word.takes_comparison() {
                    let read = expr.map(|value| {
                        parse_infix_chain(p, ReadExpr::ending_with(value, last), min_bp.max(5))
                    });
                    expr = read.map(|read| read.whole);
                    last = read.and_then(|read| read.last);
                    ends_with_type = read.is_some_and(|read| read.ends_with_type);
                }
                word.close(p, expr)
            }
        };
    }
    expr.map(|whole| ReadExpr {
        declares,
        ends_with_type,
        ..ReadExpr::ending_with(whole, last)
    })
}

/// The operand after an operator, which no assignment has for its target. In a map's key the `:` is
/// the key's.
fn parse_operand(p: &mut Parser<'_>) -> Option<ReadExpr> {
    if !p.in_map_key() && at_declared(p) {
        Some(parse_declared(p))
    } else {
        parse_postfix(p).map(ReadExpr::operand)
    }
}

/// What stands before a value, read and not yet in a node with it.
enum Opened {
    /// A prefix operator.
    Operator(Marker),
    /// `~`.
    Not(Marker, RefusedPrefix),
    /// `++` or `--`.
    Step(Marker, StepSign),
    /// Another language's word, like `new`.
    Word(OpenPrefix),
}
