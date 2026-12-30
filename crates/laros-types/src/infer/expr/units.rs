//! What the operators give for numbers, units, amounts of money and moments (Language specification →
//! Expressions → Arithmetic, and Types → Unit types, Money and Currency, Dates and times).

use laros_diagnostics::messages::{T010, T011};
use laros_diagnostics::{Arg, Message};
use laros_hir::{BinaryOp, Body, CurrencyId, Expr, ExprId, Literal, StdId, UnaryOp};

use crate::fits::{apply_pii, peel_pii, std_adt_named};
use crate::ty::{Prim, Ty, TypeDefId};

use super::super::InferCtx;
use super::super::member::written_path;

/// What a value is to an operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quantity {
    Number,
    Unit(StdId),
    /// An amount of money, with its currency if the compiler can see it.
    Money(Option<CurrencyId>),
    Instant,
    /// A date or a time whose days aren't always 24 hours: a `ZonedDateTime`, or one of the `Plain…` types.
    Calendar(StdId),
}

const DURATION: Quantity = Quantity::Unit(StdId::DURATION);

impl Quantity {
    fn of(ty: &Ty) -> Option<Self> {
        if *ty == Ty::Prim(Prim::Number) {
            return Some(Self::Number);
        }
        let Ty::Adt(adt) = ty else {
            return None;
        };
        let TypeDefId::Std(id) = adt.def else {
            return None;
        };
        Some(match id {
            StdId::DURATION | StdId::SIZE | StdId::PERCENT | StdId::RATE => Self::Unit(id),
            StdId::MONEY => Self::Money(currency_of(adt.args.first()?)),
            StdId::INSTANT => Self::Instant,
            StdId::ZONED_DATE_TIME
            | StdId::PLAIN_DATE
            | StdId::PLAIN_TIME
            | StdId::PLAIN_DATE_TIME => Self::Calendar(id),
            _ => return None,
        })
    }
}

pub(in crate::infer) fn currency_of(ty: &Ty) -> Option<CurrencyId> {
    if let Ty::Adt(adt) = ty
        && let TypeDefId::Currency(currency) = adt.def
    {
        Some(currency)
    } else {
        None
    }
}

/// Whether `-value` works on a value of this type.
pub(super) fn has_negative(ty: &Ty) -> bool {
    matches!(
        Quantity::of(ty),
        Some(Quantity::Number | Quantity::Unit(_) | Quantity::Money(_))
    )
}

/// The error of two amounts of money that aren't in one currency that the compiler can see.
pub(super) fn error_of_currencies(op: BinaryOp, left: &Ty, right: &Ty) -> Option<Message> {
    let left = Quantity::of(peel_pii(left).0)?;
    let right = Quantity::of(peel_pii(right).0)?;
    let (Quantity::Money(left), Quantity::Money(right)) = (left, right) else {
        return None;
    };
    let tests_equality = matches!(op, BinaryOp::Eq | BinaryOp::Ne);
    if let (Some(left), Some(right)) = (left, right) {
        let [left, right] = [left, right].map(|currency| Arg::Ty(currency.name().into()));
        let op = op.text();
        (left != right).then(|| T011::TwoCurrencies { op, left, right }.into())
    } else if tests_equality {
        None
    } else {
        let methods = [
            (BinaryOp::Add, "plusSame"),
            (BinaryOp::Sub, "minusSame"),
            (BinaryOp::Div, "ratioSame"),
        ];
        let of_op = methods.into_iter().find(|(it, _)| *it == op);
        let method = of_op.map_or("compareSame", |(_, method)| method);
        let op = op.text();
        Some(T011::OpenCurrency { op, method }.into())
    }
}

/// The number that `expr` is, if it's written there, like `0.5` or `-1.5`.
pub(in crate::infer) fn written_number(body: &Body, expr: ExprId) -> Option<f64> {
    if let Expr::Unary {
        op: UnaryOp::Neg,
        operand,
    } = body.exprs[expr]
    {
        return written_number(body, operand).map(|value| -value);
    }
    if let Expr::Lit(Literal::Number(value)) = &body.exprs[expr] {
        value.to_f64()
    } else {
        None
    }
}

impl InferCtx<'_> {
    /// Gives `side`, of the type `found`, the error of a value that `op` can't take.
    pub(super) fn emit_no_quantity(&mut self, side: ExprId, op: &'static str, found: &Ty) {
        if *found == Ty::STRING {
            self.emit_expr(side, T010::TextForNumber {});
            return;
        }
        let shown = Arg::Ty(self.print_ty(found));
        let otherwise = T011::Arithmetic { op, found: shown };
        let does = |_: &Self, value: &Ty| Quantity::of(value).is_some();
        self.emit_unless_inside(side, found, does, otherwise);
    }

    /// The type of `left op right`, whose sides have these types. The error of a side that no arithmetic works on
    /// is at the side; one that's about both is returned, for its place is the whole expression or statement.
    pub(in crate::infer) fn type_arithmetic(
        &mut self,
        op: BinaryOp,
        left: (ExprId, &Ty),
        right: (ExprId, &Ty),
    ) -> Result<Ty, Message> {
        use BinaryOp::{Add, Div, Mul, Sub};
        use Quantity::{Calendar, Instant, Money, Number, Unit};

        let sides = [left, right].map(|(side, ty)| (side, self.unifier.resolve_deep(ty)));
        let sides = [&sides[0], &sides[1]].map(|(side, ty)| (*side, peel_pii(ty)));
        let [(_, (left, left_pii)), (_, (right, right_pii))] = sides;
        if op == Add
            && [left, right]
                .iter()
                .any(|ty| *ty.behind_null() == Ty::STRING)
        {
            return Err(T011::StringPlus {}.into());
        }
        for (side, (ty, _)) in sides {
            if !matches!(ty, Ty::Never) && !ty.contains_unknown() && Quantity::of(ty).is_none() {
                self.emit_no_quantity(side, op.text(), ty);
            }
        }
        if left.contains_unknown() || right.contains_unknown() {
            return Ok(Ty::Unknown);
        }
        let (Some(l), Some(r)) = (Quantity::of(left), Quantity::of(right)) else {
            return Ok(Ty::Unknown);
        };
        let product = match (l, op, r) {
            (Money(_), Mul, Number) => Some((sides[0].0, sides[1].0)),
            (Number, Mul, Money(_)) => Some((sides[1].0, sides[0].0)),
            _ => None,
        };
        let is_fraction =
            |expr| written_number(self.body, expr).is_some_and(|value| value.fract() != 0.0);
        if let Some((amount, factor)) = product.filter(|it| is_fraction(it.1)) {
            let amount = written_path(self.body, amount).unwrap_or_else(|| "total".to_owned());
            let factor = self.quote(factor);
            return Err(T011::MoneyTimesAFraction { amount, factor }.into());
        }
        let result = match (l, op, r) {
            (Number, _, Number) => left.clone(),
            (Unit(_) | Money(Some(_)), Add | Sub, _) if l == r => left.clone(),
            (Unit(_) | Money(Some(_)), Div, _) if l == r => Ty::Prim(Prim::Number),
            (Unit(_) | Money(_), Mul, Number) | (Unit(_), Div, Number) => left.clone(),
            (Number, Mul, Unit(_) | Money(_)) => right.clone(),
            (Instant, Add | Sub, DURATION) => left.clone(),
            (DURATION, Add, Instant) => right.clone(),
            (Instant, Sub, Instant) => std_adt_named("Duration", []),
            (Money(_), Div, Number) => return Err(T011::MoneyDivided {}.into()),
            (Calendar(id), Add | Sub, DURATION) | (DURATION, Add | Sub, Calendar(id)) => {
                let method = if op == Add { "plus" } else { "minus" };
                let calendar = Arg::Ty(id.name().into());
                return Err(T011::CalendarMove { calendar, method }.into());
            }
            _ => {
                let currencies = matches!(op, Add | Sub | Div)
                    .then(|| error_of_currencies(op, left, right))
                    .flatten();
                return Err(currencies.unwrap_or_else(|| {
                    let [left, right] = [left, right].map(|ty| Arg::Ty(self.print_ty(ty)));
                    T011::NoResult {
                        op: op.text(),
                        left,
                        right,
                    }
                    .into()
                }));
            }
        };
        Ok(apply_pii(result, left_pii || right_pii))
    }
}
