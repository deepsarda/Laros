//! `??` beside an `&&` or a `||` with no parentheses to tell which one comes first (`S018`, `S086`;
//! Language specification → Expressions → Precedence). The error writes both ways out, with the code's own
//! values and with Laros's operator where the code has another language's word for it. The tree stays
//! as it was read.

use laros_base::TextRange;
use laros_diagnostics::messages::{S018, S086};

use crate::parser::Parser;
use crate::parser::expr::code_to_write::{LEFT_OUT, part_between, part_in};
use crate::parser::expr::operators::op_display;
use crate::parser::expr::pratt::{ReadExpr, TopOp};

/// A value beside a `??`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Mixed {
    span: TextRange,
    /// Its own operator, when that's `&&` or `||`.
    op: Option<TopOp>,
}

impl Mixed {
    /// `side`, straight after it was read.
    pub(super) fn of(p: &Parser<'_>, side: ReadExpr) -> Option<Self> {
        Some(Self {
            span: side.whole.span(p)?,
            op: side.op.filter(|op| op.is_logical()),
        })
    }

    /// The code on both sides of `op`, its operator.
    fn around(self, p: &Parser<'_>, op: TopOp) -> [String; 2] {
        [
            part_between(p, self.span.start(), op.range.start()),
            part_between(p, op.range.end(), self.span.end()),
        ]
    }

    /// Its code, in parentheses where it has a mix of its own.
    fn whole(self, p: &Parser<'_>) -> String {
        let code = part_in(p, self.span);
        if self.op.is_some() {
            format!("({code})")
        } else {
            code
        }
    }
}

/// Reports the `&&` or the `||` on each side of a `??`, between `left` and `right`, if that isn't missing.
pub(super) fn refuse_mix(p: &mut Parser<'_>, left: Mixed, right: Option<Mixed>) {
    // All of the code before any report: the advice for one side has the other one in parentheses, which
    // is no mistake there.
    let third = right.map_or_else(|| LEFT_OUT.to_owned(), |right| right.whole(p));
    let first = left.whole(p);
    // Each error has the code as it's written, and what each of its two meanings is written as.
    let on_left = left.op.map(|op| (op, left.around(p, op)));
    let on_right = right.and_then(|right| right.op.map(|op| (op, right.around(p, op))));
    if let Some((op, [first, second])) = on_left {
        let sign = op_display(op.kind);
        let ways = [
            format!("{first} {sign} {second} ?? {third}"),
            format!("({first} {sign} {second}) ?? {third}"),
            format!("{first} {sign} ({} ?? {third})", beside(&second, op, 1)),
        ];
        let [code, left, right] = ways;
        p.error_at(
            S086 {
                sign,
                code,
                left,
                right,
            },
            op.range,
        );
    }
    if let Some((op, [second, third])) = on_right {
        let sign = op_display(op.kind);
        let ways = [
            format!("{first} ?? {second} {sign} {third}"),
            format!("{first} ?? ({second} {sign} {third})"),
            format!("({first} ?? {}) {sign} {third}", beside(&second, op, 0)),
        ];
        let [code, left, right] = ways;
        p.error_at(
            S018 {
                sign,
                code,
                left,
                right,
            },
            op.range,
        );
    }
}

/// The `side` of `op` that has the code `part`, as a `??` beside it takes it: in parentheses where it's
/// an `&&` or a `||` itself.
fn beside(part: &str, op: TopOp, side: usize) -> String {
    if op.joins_logical[side] {
        format!("({part})")
    } else {
        part.to_owned()
    }
}
