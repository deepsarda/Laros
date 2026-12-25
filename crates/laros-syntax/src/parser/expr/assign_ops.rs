//! The operators of assignments, `=`, `+=` and the like, and those that Laros has none of, like `??=` and
//! `<<=` (`S149`; Language specification → Lexical structure → Operators and punctuation). The advice for
//! one is the whole assignment, with the code's own names: `name = name ?? "a"`.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId, messages::S149};

use crate::SyntaxKind;
use crate::lexer::refused::{Holds, Operand, either_way, in_laros};
use crate::parser::cursor::ErrorId;
use crate::parser::expr::code_to_write::{LEFT_OUT, part_in, write_whole_in_advice};
use crate::parser::expr::operators::{binding_power, op_display};
use crate::parser::expr::refused::operand_at;
use crate::parser::{CompletedMarker, Parser, note};

/// Whether an assignment's operator starts at lookahead token `n`: `=`, `+=` and the like, or one
/// that Laros has none of, as `^=`.
pub(crate) fn at_assign_op(p: &mut Parser<'_>, n: usize) -> bool {
    match p.nth(n) {
        SyntaxKind::EQ
        | SyntaxKind::PLUS_EQ
        | SyntaxKind::MINUS_EQ
        | SyntaxKind::STAR_EQ
        | SyntaxKind::SLASH_EQ
        | SyntaxKind::PERCENT_EQ
        | SyntaxKind::REFUSED_ASSIGN => true,
        _ => shift_assign_len(p, n).is_some(),
    }
}

/// How many tokens the `<<=`, `>>=` or `>>>=` at lookahead token `n` is. The lexer can't join them,
/// since a `>` may close type arguments.
fn shift_assign_len(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let mut touches = |at: usize, kind| p.nth(at) == kind && p.nth_is_contiguous_with_prev(at);
    if touches(n + 1, SyntaxKind::LT_EQ) {
        return (p.nth(n) == SyntaxKind::LT).then_some(2);
    }
    if !touches(n + 1, SyntaxKind::GT) {
        return None;
    }
    let len = if touches(n + 2, SyntaxKind::GT) { 4 } else { 3 };
    (touches(n + len - 1, SyntaxKind::EQ) && p.nth(n) == SyntaxKind::GT).then_some(len)
}

/// An assignment's operator, as one token.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AssignOp<'a> {
    pub(crate) text: &'a str,
    /// Where it stands.
    pub(super) range: Option<TextRange>,
    /// Where its error stands, once it has one.
    error: Option<ErrorId>,
    /// Whether Laros has none of it, which is [still to be reported](refuse_assign_op).
    pub(super) is_refused: bool,
}

/// How the value that an assignment like `x += y` gives `x` is worked out from `x` and `y`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Operation {
    /// By this operator between them.
    Operator(SyntaxKind),
    /// By a call of the function that Laros has for this operator.
    Function(SyntaxKind),
}

impl AssignOp<'_> {
    /// The `:=` that stands at `range`.
    pub(super) const fn colon_eq(range: Option<TextRange>) -> Self {
        Self {
            text: ":=",
            range,
            error: None,
            is_refused: false,
        }
    }

    /// `None` for `=` and `:=`, which work nothing out, and for `~=`, which is no language's
    /// assignment.
    pub(super) fn operation(self) -> Option<Operation> {
        Some(match self.text {
            "+=" => Operation::Operator(SyntaxKind::PLUS),
            "-=" => Operation::Operator(SyntaxKind::MINUS),
            "*=" => Operation::Operator(SyntaxKind::STAR),
            "/=" => Operation::Operator(SyntaxKind::SLASH),
            "%=" => Operation::Operator(SyntaxKind::PERCENT),
            "??=" => Operation::Operator(SyntaxKind::QUESTION_QUESTION),
            "&&=" => Operation::Operator(SyntaxKind::AMP_AMP),
            "||=" => Operation::Operator(SyntaxKind::PIPE_PIPE),
            "**=" => Operation::Function(SyntaxKind::REFUSED_STAR_STAR),
            "&=" => Operation::Function(SyntaxKind::REFUSED_BIT_AND),
            "|=" => Operation::Function(SyntaxKind::PIPE),
            "^=" => Operation::Function(SyntaxKind::REFUSED_BIT_XOR),
            "<<=" => Operation::Function(SyntaxKind::REFUSED_SHL),
            ">>=" => Operation::Function(SyntaxKind::REFUSED_SHR),
            ">>>=" => Operation::Function(SyntaxKind::REFUSED_USHR),
            _ => return None,
        })
    }
}

/// Takes the assignment's operator at the cursor, as one token. One that Laros has none of is reported,
/// and its advice [written out](write_assignment_out) once its value is read.
pub(crate) fn bump_assign_op<'a>(p: &mut Parser<'a>) -> AssignOp<'a> {
    let mut op = take_assign_op(p);
    if let Some(at) = op.range.filter(|_| op.is_refused) {
        let fix = match op.operation() {
            Some(operation) => written_out(p, operation, LEFT_OUT, None).0,
            // `~=` is some languages' `!=`.
            None => note(NoteId::CompareOrAssign),
        };
        p.error_at(
            S149 {
                word: p.quote(at),
                fix,
            },
            at,
        );
        op.error = p.last_error_at(Code::S149, at);
    }
    op
}

/// [`bump_assign_op`], which leaves the report to the caller.
pub(super) fn take_assign_op<'a>(p: &mut Parser<'a>) -> AssignOp<'a> {
    let before = p.checkpoint();
    let shift = shift_assign_len(p, 0);
    let is_refused = shift.is_some() || p.at(SyntaxKind::REFUSED_ASSIGN);
    let first = p.current_text();
    if let Some(len) = shift {
        p.bump_joined(SyntaxKind::REFUSED_ASSIGN, len);
    } else {
        p.bump();
    }
    let range = p.span_since(before);
    AssignOp {
        text: range.map_or(first, |range| &p.text()[range]),
        range,
        error: None,
        is_refused,
    }
}

/// Writes the advice of `op` out, if Laros has none of it, now that the `target` before it and the `value`
/// after it are read.
pub(crate) fn write_assignment_out(
    p: &mut Parser<'_>,
    op: AssignOp<'_>,
    target: Option<TextRange>,
    value: Option<CompletedMarker>,
) {
    let (Some(at), Some(error), Some(operation)) = (op.range, op.error, op.operation()) else {
        return;
    };
    let left = target.map_or_else(|| LEFT_OUT.to_owned(), |target| part_in(p, target));
    let (advice, whole) = written_out(p, operation, &left, value);
    p.restate_error(
        error,
        S149 {
            word: p.quote(at),
            fix: advice,
        },
    );
    if let Some((target, value)) = target.zip(value.and_then(|value| value.span(p))) {
        write_whole_in_advice(p, target.cover(value), at, &whole);
    }
}

/// The advice that gives `left` what `operation` works out from it and `value`, straight after that was
/// read, and that assignment. An `&=` or a `|=` may be one of numbers or of booleans.
fn written_out(
    p: &Parser<'_>,
    operation: Operation,
    left: &str,
    value: Option<CompletedMarker>,
) -> (Arg, String) {
    let assigned = |value: &str| format!("{left} = {value}");
    let value = worked_out(p, operation, left, value);
    let whole = Operand {
        code: assigned(&value.code),
        as_test: value.as_test.as_deref().map(assigned),
        holds: value.holds,
    };
    (either_way(&whole), whole.code)
}

/// The operator between two booleans that the `&` or the `|` of kind `op` may have been meant as.
fn logical_sign(op: SyntaxKind) -> Option<SyntaxKind> {
    let or = (op == SyntaxKind::PIPE).then_some(SyntaxKind::PIPE_PIPE);
    or.or((op == SyntaxKind::REFUSED_BIT_AND).then_some(SyntaxKind::AMP_AMP))
}

/// What `operation` works out from the code `left` and the value `right`, straight after that was read.
pub(super) fn worked_out(
    p: &Parser<'_>,
    operation: Operation,
    left: &str,
    right: Option<CompletedMarker>,
) -> Operand {
    let read = right.and_then(|right| Some((right, right.span(p)?)));
    let value = read.map(|(right, span)| operand_at(p, right, span));
    let mut value = value.unwrap_or_default();
    let beside = |operator, code: &str, is_test| {
        let is_one = |right| stays_together(p, right, operator, is_test);
        if code == LEFT_OUT || right.is_none_or(is_one) {
            code.to_owned()
        } else {
            format!("({code})")
        }
    };
    match operation {
        Operation::Operator(operator) => {
            let sign = op_display(operator);
            let code = beside(operator, &value.code, false);
            Operand::of(format!("{left} {sign} {code}"), Holds::Unknown)
        }
        Operation::Function(op) => {
            if let Some(operator) = logical_sign(op) {
                value.as_test = Some(beside(operator, value.test(), true));
                if value.holds == Holds::Boolean {
                    value.code = beside(operator, &value.code, true);
                }
            }
            in_laros(op, &Operand::of(left.to_owned(), Holds::Unknown), &value)
        }
    }
}

/// Whether `right` is one operand after `operator` without parentheses around it, as `b * 2` is
/// after `+`. In `f() *= b + 1` it isn't, and nor is `a || b` after `??`, which don't mix. Where it
/// `is_test`, an `a | b` is an `a || b` there.
fn stays_together(
    p: &Parser<'_>,
    right: CompletedMarker,
    operator: SyntaxKind,
    is_test: bool,
) -> bool {
    match right.kind(p) {
        // A lambda is no operand: `a ?? (() => 1)`.
        SyntaxKind::LAMBDA_EXPR => return false,
        SyntaxKind::BIN_EXPR | SyntaxKind::IS_EXPR => {}
        _ => return true,
    }
    let own = right.own_token(p);
    let as_test = own.filter(|_| is_test).and_then(logical_sign);
    let own = as_test.or(own);
    let mixes = operator == SyntaxKind::QUESTION_QUESTION
        && matches!(own, Some(SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE));
    !mixes && own.and_then(binding_power) > binding_power(operator)
}
