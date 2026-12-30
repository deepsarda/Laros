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
function void show(Money<Inr> subtotal, Order order, number rate) {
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
