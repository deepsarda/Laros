//! What the type of an amount says about its currency. A total of `sumIn` is "typed in that currency" (API reference →
//! 1.9 `Money<C>`, `Currency` and `Rounding`), so it's known where the currency is known.

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Order { Currency currency; Money<Currency> price }
function void show(List<Money<Currency>> prices, Order order) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_total_is_in_the_currency_that_it_was_asked_for() {
    IN_SHOW.assert_types(&[
        (
            "Money<Usd> total = prices.sumIn(Usd).orBug(\"all are in dollars\")",
            &[
                "prices: List<Money<Currency>>",
                "Usd: Usd",
                "prices.sumIn(Usd): Result<Money<Usd>, CurrencyMismatch>",
                "\"all are in dollars\": string",
                "prices.sumIn(Usd).orBug(\"all are in dollars\"): Money<Usd>",
            ],
        ),
        // It's only known while the app runs.
        (
            "Money<Currency> total = prices.sumIn(order.currency).orBug(\"all are in one\")",
            &[
                "prices: List<Money<Currency>>",
                "order: Order",
                "order.currency: Currency",
                "prices.sumIn(order.currency): Result<Money<Currency>, CurrencyMismatch>",
                "\"all are in one\": string",
                "prices.sumIn(order.currency).orBug(\"all are in one\"): Money<Currency>",
            ],
        ),
    ]);
}

#[test]
fn a_total_in_another_currency_does_not_fit() {
    IN_SHOW.assert_mistakes(vec![
        (
            "Money<Usd> total = «prices.sumIn(order.currency).orBug(\"all are in one\")»",
            does_not_fit("Money<Currency>", "Money<Usd>").into(),
            "Money<Currency> total = prices.sumIn(order.currency).orBug(\"all are in one\")",
        ),
        (
            "Money<Inr> total = «prices.sumIn(Usd).orBug(\"all are in dollars\")»",
            does_not_fit("Money<Usd>", "Money<Inr>").into(),
            "Money<Inr> total = prices.sumIn(Inr).orBug(\"all are in rupees\")",
        ),
    ]);
}
