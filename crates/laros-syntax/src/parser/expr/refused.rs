//! The operators that only JavaScript has, as the errors about them write them in Laros, with the
//! code's own values: `===` between two, `**` and `&`, which are calls of `math`, and `~` before one
//! (Language specification → Lexical structure → Operators and punctuation).
//!
//! An operator's error is recorded when it's consumed, before its right side is read. So the error is
//! [written out](RefusedInfix::write_out) after that, and one whose right side is missing keeps the `…`
//! that shows where the value goes.
//!
//! **JavaScript compares before a `&`**, so `flags & READ == 0` is `flags & (READ == 0)` there, often
//! against what was meant. The advice goes by what was meant, and compares the call.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::lexer::refused::{
    Holds, LEFT_OUT, Operand, code_of, in_laros, math_function, operator_args,
};
use crate::parser::cursor::ErrorId;
use crate::parser::expr::code_to_write::{
    LONGEST_PART, part_between, part_in, write_form_in_advice,
};
use crate::parser::expr::operators::op_display;
use crate::parser::expr::pratt::ReadExpr;
use crate::parser::{CompletedMarker, Parser};

/// A value beside an operator, and what advice shows of it.
#[derive(Debug, Clone)]
pub(super) struct Side {
    span: TextRange,
    laros: Operand,
    /// Both sides of the operator that compares in it, outside parentheses.
    compared: Option<Compared>,
}

impl Side {
    /// `value`, which was read last.
    pub(super) fn of(p: &mut Parser<'_>, value: ReadExpr) -> Option<Self> {
        let span = value.whole.span(p)?;
        null_for_undefined(p, span);
        Some(Self {
            span,
            laros: operand_at(p, value.whole, span),
            compared: Compared::of(p, value, span),
        })
    }
}

/// `a < b`, by its parts.
#[derive(Debug, Clone)]
struct Compared {
    left: String,
    sign: &'static str,
    right: String,
}

impl Compared {
    /// The one that `value` at `span` is, if it's one.
    fn of(p: &Parser<'_>, value: ReadExpr, span: TextRange) -> Option<Self> {
        let op = value.op.filter(|op| {
            matches!(
                op.kind,
                SyntaxKind::EQ_EQ
                    | SyntaxKind::BANG_EQ
                    | SyntaxKind::REFUSED_EQ_EQ_EQ
                    | SyntaxKind::REFUSED_BANG_EQ_EQ
                    | SyntaxKind::LT
                    | SyntaxKind::LT_EQ
                    | SyntaxKind::GT
                    | SyntaxKind::GT_EQ
            )
        })?;
        Some(Self {
            left: part_between(p, span.start(), op.range.start()),
            sign: op_display(op.kind),
            right: part_between(p, op.range.end(), span.end()),
        })
    }
}

/// An operator between two values that was read, and what Laros has for it.
#[derive(Debug, Clone)]
pub(in crate::parser) struct ReadOperation {
    at: TextRange,
    laros: Operand,
}

/// `value` at `span`, straight after it was read, as advice shows it beside an operator. An `a | b` that's
/// all of it, in parentheses or not, keeps both of its forms.
pub(super) fn operand_at(p: &Parser<'_>, value: CompletedMarker, span: TextRange) -> Operand {
    let inside = without_parens(p, span);
    let operation = p.last_operation.as_ref().filter(|read| read.at == inside);
    let Some(ReadOperation { laros, .. }) = operation else {
        let code = part_in(p, span);
        let holds = what_holds(p, value, &code);
        return Operand::of(code, holds);
    };
    if inside == span {
        return laros.clone();
    }
    // The call of a function needs none around it.
    let in_parens = |code: &str| {
        if code == LEFT_OUT || code.starts_with("math.") && code.ends_with(')') {
            code.to_owned()
        } else {
            format!("({code})")
        }
    };
    Operand {
        code: in_parens(&laros.code),
        as_test: laros.as_test.as_deref().map(in_parens),
        holds: laros.holds,
    }
}

/// What the parentheses around all of the code in `span` hold, or `span` itself where there are none.
fn without_parens(p: &Parser<'_>, span: TextRange) -> TextRange {
    let mut code = &p.text()[span];
    let mut start = usize::from(span.start());
    while let Some(inside) = code
        .strip_prefix('(')
        .and_then(|code| code.strip_suffix(')'))
    {
        start += "(".len() + inside.len() - inside.trim_start().len();
        code = inside.trim();
    }
    range_usize(start, start + code.len())
}

/// `code`, a number that's written out or not.
fn number_or_unknown(code: &str) -> Holds {
    let digits = code.strip_prefix('-').unwrap_or(code);
    if digits.starts_with(|c: char| c.is_ascii_digit()) {
        Holds::Number
    } else {
        Holds::Unknown
    }
}

/// What `value` is, as far as the way it's written tells. Advice shows `code` for it.
fn what_holds(p: &Parser<'_>, value: CompletedMarker, code: &str) -> Holds {
    let code = code.trim_start_matches('(');
    let is_boolean = match value.without_parens(p) {
        (SyntaxKind::IS_EXPR, _)
        | (SyntaxKind::PREFIX_EXPR, Some(SyntaxKind::BANG))
        | (SyntaxKind::LITERAL_EXPR, Some(SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE)) => true,
        (SyntaxKind::BIN_EXPR, Some(op)) => gives_boolean(op),
        _ => false,
    };
    if is_boolean {
        Holds::Boolean
    } else if code.starts_with("math.") {
        Holds::Number
    } else {
        number_or_unknown(code)
    }
}

/// Whether the operator `op` gives a boolean: one that compares or joins two. A name is another
/// language's `in`.
const fn gives_boolean(op: SyntaxKind) -> bool {
    matches!(
        op,
        SyntaxKind::EQ_EQ
            | SyntaxKind::BANG_EQ
            | SyntaxKind::LT
            | SyntaxKind::LT_EQ
            | SyntaxKind::GT
            | SyntaxKind::GT_EQ
            | SyntaxKind::AMP_AMP
            | SyntaxKind::PIPE_PIPE
            | SyntaxKind::NAME
    )
}

/// Has all advice write `null` where the value at `span` is JavaScript's `undefined`.
pub(super) fn null_for_undefined(p: &mut Parser<'_>, span: TextRange) {
    if &p.text()[span] == "undefined" {
        p.write_in_advice(span, "null");
    }
}

/// One of the operators between two values, which was just consumed.
#[derive(Debug)]
pub(super) struct RefusedInfix {
    op: SyntaxKind,
    at: TextRange,
    /// Where its error stands. `None` in text whose one error is another.
    error: Option<ErrorId>,
    left: Side,
}

impl RefusedInfix {
    /// The operator `op`, consumed last at `at` after `left`.
    pub(super) fn read(p: &Parser<'_>, op: SyntaxKind, at: TextRange, left: Side) -> Self {
        Self {
            op,
            at,
            error: code_of(op).and_then(|code| p.last_error_at(code, at)),
            left,
        }
    }

    /// Writes its advice out, now that `right` was read, or is missing.
    pub(super) fn write_out(self, p: &mut Parser<'_>, right: Option<ReadExpr>) {
        let right = right.and_then(|right| Side::of(p, right));
        let whole = self.write_args(p, right.as_ref());
        self.write_in_advice(p, &whole);
    }

    /// Writes its error's advice, with `right` on its other side, and gives back what it stands for:
    /// the whole, as Laros writes it.
    fn write_args(&self, p: &mut Parser<'_>, right: Option<&Side>) -> Side {
        let compared = right.and_then(|right| self.compared_after(right));
        let laros = compared.unwrap_or_else(|| {
            let right = right.map(|right| right.laros.clone());
            in_laros(self.op, &self.left.laros, &right.unwrap_or_default())
        });
        if let Some(error) = self.error {
            let args = operator_args(self.op, p.quote(self.at), &laros);
            p.write_args(error, args);
        }
        let end = right.map_or(self.at, |right| right.span);
        let span = self.left.span.cover(end);
        p.last_operation = Some(ReadOperation {
            at: span,
            laros: as_part(&laros),
        });
        Side {
            span,
            laros,
            compared: None,
        }
    }

    /// The form that compares after a `&`, a `|` or a `^`, where one side compares and the other can't be a
    /// `boolean`: `math.bitAnd(flags, READ) == 0` for `flags & READ == 0`, and the same with the
    /// comparison on the left where a number stands on the right.
    fn compared_after(&self, right: &Side) -> Option<Operand> {
        let has_function = matches!(
            self.op,
            SyntaxKind::REFUSED_BIT_AND | SyntaxKind::PIPE | SyntaxKind::REFUSED_BIT_XOR
        );
        let of_part = |code: &String| Operand::of(code.clone(), number_or_unknown(code));
        let left = &self.left;
        let (joined, around): (_, [String; 2]) = match (&left.compared, &right.compared) {
            _ if !has_function => return None,
            (_, Some(other)) if left.laros.holds != Holds::Boolean => {
                let joined = in_laros(self.op, &left.laros, &of_part(&other.left));
                (
                    joined,
                    [String::new(), format!(" {} {}", other.sign, other.right)],
                )
            }
            (Some(other), None) if right.laros.holds == Holds::Number => {
                let joined = in_laros(self.op, &of_part(&other.right), &right.laros);
                (
                    joined,
                    [format!("{} {} ", other.left, other.sign), String::new()],
                )
            }
            _ => return None,
        };
        let compare = |code: &str| format!("{}{code}{}", around[0], around[1]);
        Some(Operand {
            code: compare(&joined.code),
            as_test: joined.as_test.as_deref().map(compare),
            holds: Holds::Boolean,
        })
    }

    /// Has all other advice show the call that `whole` is in Laros. A `===` has its own form there
    /// already, as a token.
    fn write_in_advice(&self, p: &mut Parser<'_>, whole: &Side) {
        if math_function(self.op).is_some() {
            write_form_in_advice(p, whole.span, self.at, |_| Some(whole.laros.code.clone()));
        }
    }
}

/// `laros` as a part of more code: a `…` where it's long.
fn as_part(laros: &Operand) -> Operand {
    let is_long = |code: &str| code.chars().count() > LONGEST_PART;
    if is_long(&laros.code) {
        return Operand::of(LEFT_OUT.to_owned(), laros.holds);
    }
    let test = laros.as_test.clone();
    let as_test = test.map(|test| {
        if is_long(&test) {
            LEFT_OUT.to_owned()
        } else {
            test
        }
    });
    Operand {
        as_test,
        ..laros.clone()
    }
}

/// The `**` of a run of them, which JavaScript reads from the right: `a ** b ** c` is `a ** (b ** c)`.
/// So what one stands before is known only where the run ends.
#[derive(Debug, Default)]
pub(super) struct Powers {
    run: Vec<RefusedInfix>,
    last: Option<Side>,
}

impl Powers {
    /// Adds `op`, with the value `right` after it.
    pub(super) fn push(
        &mut self,
        p: &mut Parser<'_>,
        mut op: RefusedInfix,
        right: Option<ReadExpr>,
    ) {
        if let Some(left) = self.last.take() {
            op.left = left;
        }
        self.run.push(op);
        self.last = right.and_then(|right| Side::of(p, right));
    }

    /// Writes the advice of each out, where the run ends.
    pub(super) fn write_out(&mut self, p: &mut Parser<'_>) {
        let mut exponent = self.last.take();
        while let Some(op) = self.run.pop() {
            let mut whole = op.write_args(p, exponent.as_ref());
            if self.run.is_empty() {
                op.write_in_advice(p, &whole);
            } else {
                whole.laros = as_part(&whole.laros);
            }
            exponent = Some(whole);
        }
    }
}

/// A `~`, before its value.
#[derive(Debug, Clone, Copy)]
pub(super) struct RefusedPrefix {
    at: TextRange,
    error: Option<ErrorId>,
}

impl RefusedPrefix {
    /// The `~` that was consumed last, at `at`.
    pub(super) fn read(p: &Parser<'_>, at: TextRange) -> Self {
        let code = code_of(SyntaxKind::REFUSED_BIT_NOT);
        let error = code.and_then(|code| p.last_error_at(code, at));
        Self { at, error }
    }

    /// Writes its advice out, now that `value` was read.
    pub(super) fn write_out(self, p: &mut Parser<'_>, value: CompletedMarker) {
        const NOT: SyntaxKind = SyntaxKind::REFUSED_BIT_NOT;
        let Some(value) = Side::of(p, ReadExpr::operand(value)) else {
            return;
        };
        let laros = in_laros(NOT, &Operand::default(), &value.laros);
        if let Some(error) = self.error {
            let args = operator_args(NOT, p.quote(self.at), &laros);
            p.write_args(error, args);
        }
        let whole = self.at.cover(value.span);
        write_form_in_advice(p, whole, self.at, |_| Some(laros.code));
    }
}
