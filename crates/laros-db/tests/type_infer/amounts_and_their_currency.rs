//! What the type of an amount says about its currency. A total of `sumIn` is "typed in that currency" (API reference →
//! 1.9 `Money<C>`, `Currency` and `Rounding`), so it's known where the currency is known. And a `Money<Usd>` can be used
//! where a `Money<Currency>` is expected (Language specification → Types → Using one type where another is expected, rules
//! 10 and 12), so it can be in front of a function of one too, and so can a list of them.

use laros_diagnostics::messages::T011;

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Order { Currency currency; Money<Currency> price }
function void show(List<Money<Currency>> prices, Order order, Money<Usd> fee, List<Money<Usd>> dollars, List<string> names) {",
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

#[test]
fn an_amount_in_a_known_currency_may_be_checked_against_one_that_is_not() {
    IN_SHOW.assert_right(&[
        "Result<Money<Currency>, CurrencyMismatch> sum = fee.plusSame(order.price)",
        "Result<Money<Currency>, CurrencyMismatch> rest = fee.minusSame(order.price)",
        "Result<number, CurrencyMismatch> sign = fee.compareSame(order.price)",
        "Result<number, CurrencyMismatch> ratio = fee.ratioSame(order.price)",
        "Money<Usd>? same = fee.inCurrency(Usd)",
        "Result<Money<Usd>, CurrencyMismatch> total = dollars.sumIn(Usd)",
    ]);
    IN_SHOW.assert_mistakes(vec![
        // As the error says.
        (
            "Money<Currency> sum = «fee + order.price»",
            T011::OpenCurrency {
                op: "+",
                method: "plusSame",
            }
            .into(),
            "Money<Currency> sum = fee.plusSame(order.price).orBug(\"both are in dollars\")",
        ),
        (
            "Money<Usd> sum = «fee.plusSame(order.price).orBug(\"both are in dollars\")»",
            does_not_fit("Money<Currency>", "Money<Usd>").into(),
            "Money<Currency> sum = fee.plusSame(order.price).orBug(\"both are in dollars\")",
        ),
        // `compare` needs one known currency.
        (
            "number sign = fee.compare(«order.price»)",
            does_not_fit("Money<Currency>", "Money<Usd>").into(),
            "number sign = fee.compareSame(order.price).orBug(\"both are in dollars\")",
        ),
        (
            "Result<Money<Usd>, CurrencyMismatch> total = «names».sumIn(Usd)",
            does_not_fit("List<string>", "List<Money<Currency>>").into(),
            "Result<Money<Usd>, CurrencyMismatch> total = dollars.sumIn(Usd)",
        ),
    ]);
}
