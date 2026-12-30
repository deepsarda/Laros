//! A part of an amount of money, which can fall between two coins. "Anything that can fall between two minor units says
//! how it rounds, with no default" (API reference → 1.9 `Money` and `Currency`, rule 4), so `*` takes only a whole
//! number: one that's written there and isn't is an error when you compile.

use laros_diagnostics::messages::{T011, T015};

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Order { Money<Inr> price }
function void show(Money<Inr> subtotal, Order order, number rate, Currency currency) {
  mut Money<Inr> total = subtotal
",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn an_amount_times_a_fraction_says_how_it_rounds() {
    for (start, wrong, amount, factor) in [
        ("Money<Inr> half = ", "«subtotal * 0.5»", "subtotal", "0.5"),
        (
            "Money<Inr> back = ",
            "«subtotal * -0.5»",
            "subtotal",
            "-0.5",
        ),
        (
            "Money<Inr> half = ",
            "«0.5 * order.price»",
            "order.price",
            "0.5",
        ),
        ("", "«total *= 0.25»", "total", "0.25"),
    ] {
        let says = T011::MoneyTimesAFraction { amount, factor };
        let line = format!("{start}{wrong}");
        let start = if start.is_empty() { "total = " } else { start };
        let followed = format!("{start}{amount}.times({factor}, rounding: Nearest)");
        IN_SHOW.assert_mistakes(vec![(&line, says.into(), &followed)]);
    }
    IN_SHOW.assert_right(&[
        "Money<Inr> twice = subtotal * 2",
        "total *= -2",
        // Only while the app runs does anybody know whether it's whole.
        "Money<Inr> part = subtotal * rate",
        "number half = rate * 0.5",
    ]);
}

#[test]
fn an_amount_is_a_whole_number_of_its_smallest_unit() {
    IN_SHOW.assert_right(&[
        "Money<Inr> price = Money(19999, Inr)",
        "Money<Inr> back = Money(-500, Inr)",
        "Money<Inr> none = Money(0, Inr)",
        "Money<Inr> most = Money(9007199254740991, Inr)",
        // Only while the app runs does anybody know whether it's whole.
        "Money<Inr> priced = Money(rate, Inr)",
        "Money<Inr>? typed = Money.of(\"199.99\", Inr)",
    ]);
}

/// "`minor` is a whole number within ±(2^53 − 1); anything else panics, and a literal is checked when you compile"
/// (API reference → 1.9 `Money` and `Currency`).
#[test]
fn an_amount_that_is_no_whole_number_of_its_smallest_unit_is_an_error() {
    let price = |number, coins, currency| T015::PriceForAmount {
        number,
        coins,
        currency,
    };
    IN_SHOW.assert_mistakes(vec![
        (
            "Money<Inr> price = Money(«19.99», Inr)",
            price("19.99", "1999", "Inr").into(),
            "Money<Inr> price = Money(1999, Inr)",
        ),
        (
            "Money<Usd> back = Money(«-0.5», Usd)",
            price("-0.5", "-50", "Usd").into(),
            "Money<Usd> back = Money(-50, Usd)",
        ),
        // A dinar has 1000 of its smallest coin, and a yen has none.
        (
            "Money<Kwd> price = Money(«1.25», Kwd)",
            price("1.25", "1250", "Kwd").into(),
            "Money<Kwd> price = Money(1250, Kwd)",
        ),
        (
            "Money<Jpy> price = Money(«19.99», Jpy)",
            T015::AmountWithoutCoins {
                number: "19.99",
                currency: "Jpy",
            }
            .into(),
            "Money<Jpy> price = Money(1500, Jpy)",
        ),
        // Here nobody knows which whole number was meant.
        (
            "Money<Usd> price = Money(«19.999», Usd)",
            T015::PartOfACoin { number: "19.999" }.into(),
            "Money<Usd> price = Money(1999, Usd)",
        ),
        (
            "Money<Currency> price = Money(«19.99», currency)",
            T015::PartOfACoin { number: "19.99" }.into(),
            "Money<Currency> price = Money(1999, currency)",
        ),
        (
            "Money<Inr> most = Money(«9007199254740992», Inr)",
            T015::AmountTooLarge {}.into(),
            "Money<Inr> most = Money(9007199254740991, Inr)",
        ),
        (
            "Money<Inr> least = Money(«-9007199254740992», Inr)",
            T015::AmountTooLarge {}.into(),
            "Money<Inr> least = Money(-9007199254740991, Inr)",
        ),
    ]);
}

#[test]
fn an_amount_as_a_person_types_it_is_read_with_money_of() {
    IN_SHOW.assert_mistakes(vec![(
        "Money<Inr>? price = Money(«\"19.99\"», Inr)",
        T015::TextForAmount {
            text: "\"19.99\"",
            currency: "Inr",
        }
        .into(),
        "Money<Inr>? price = Money.of(\"19.99\", Inr)",
    )]);
}

#[test]
fn a_share_of_an_amount_asks_for_its_rounding() {
    let rounding = |callee| T015::MissingChoice {
        callee,
        name: "rounding",
        case: "Nearest",
    };
    IN_SHOW.assert_mistakes(vec![
        (
            "Money<Inr> gst = «18pct.of(subtotal)»",
            rounding("of").into(),
            "Money<Inr> gst = 18pct.of(subtotal, rounding: Nearest)",
        ),
        // A share of a number needs none.
        (
            "Money<Inr> more = «subtotal.times(1.5)»",
            rounding("times").into(),
            "number part = 18pct.of(rate)",
        ),
    ]);
}
