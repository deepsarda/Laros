//! The number in `Money(1999, Usd)`, which counts the smallest coin (API reference → 1.9 `Money<C>`, `Currency` and
//! `Rounding`).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T015;
use laros_hir::{CallArg, CurrencyId, Expr, ExprId, Resolution, StdId};

use crate::ty::Ty;

use super::super::InferCtx;
use super::super::expr::{currency_of, written_number};

/// The largest whole number that a `number` counts up to without leaving one out: 2^53 − 1.
const LARGEST: f64 = 9_007_199_254_740_991.0;

/// How many of the smallest coin of `currency` the `price` is, if it's a whole number of them: 1999 for 19.99.
fn in_coins(price: f64, currency: CurrencyId) -> Option<String> {
    let digits = currency.minor_digits();
    let text = price.to_string();
    let (whole, part) = text.split_once('.')?;
    let coins = (part.len() <= digits).then(|| format!("{whole}{part:0<digits$}"))?;
    Some(coins.parse::<i64>().ok()?.to_string())
}

impl InferCtx<'_> {
    /// Reports a number right in a `Money(…)` with these `args` that no amount has. The call gives a `made`.
    pub(in crate::infer::call) fn check_amount(&mut self, args: &[CallArg], made: &Ty) {
        let [amount, currency] = args else { return };
        let Some(price) = written_number(self.body, amount.value) else {
            return;
        };
        let number = self.quote(amount.value);
        let of = if let Ty::Adt(money) = made {
            money.args.first().and_then(currency_of)
        } else {
            None
        };
        let message: Message = if price.abs() > LARGEST {
            T015::AmountTooLarge {}.into()
        } else if price.fract() == 0.0 {
            return;
        } else if let Some(of) = of.filter(|it| it.minor_digits() == 0) {
            let currency = of.name();
            T015::AmountWithoutCoins { number, currency }.into()
        } else if let Some(coins) = of.and_then(|it| in_coins(price, it)) {
            let currency = self.quote(currency.value);
            T015::PriceForAmount {
                number,
                coins,
                currency,
            }
            .into()
        } else {
            T015::PartOfACoin { number }.into()
        };
        self.emit_expr(amount.value, message);
    }

    /// The error of the text `expr` where a number goes, if that's the amount of a `Money(price, Usd)`.
    pub(in crate::infer) fn text_for_amount(&self, expr: ExprId) -> Option<Message> {
        let currency = self.body.exprs.iter().find_map(|(_, call)| {
            if let Expr::Call { callee, args, .. } = call
                && let [amount, currency] = &args[..]
                && amount.value == expr
                && matches!(
                    self.res.expr_resolutions.get(*callee),
                    Some(&Resolution::Std(StdId::MONEY))
                )
            {
                Some(currency.value)
            } else {
                None
            }
        })?;
        let [text, currency] = [expr, currency].map(|it| self.quote(it));
        Some(T015::TextForAmount { text, currency }.into())
    }
}
