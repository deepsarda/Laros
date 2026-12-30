//! Sorting amounts, and finding the largest: possible in one currency that's known, and an error of its own where they
//! may be in several (API reference → 1.9 `Money<C>`, `Currency` and `Rounding`: "`Money<C>` is `Comparable` for a known
//! `C`").

use laros_diagnostics::messages::T013;

use crate::programs::{Around, Says, assert_rows};

const LARGEST: &str = "\
function T? largest<T>(List<T> items) where T is Comparable { return items.max() }
";

fn no_order() -> Vec<Says> {
    vec![T013::AmountsWithoutOrder {}.into()]
}

#[test]
fn only_amounts_in_one_currency_have_an_order() {
    let in_show = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
function T? largest<T>(List<T> items) where T is Comparable { return items.max() }
function void show(
  List<Money<Inr>> prices, List<Pii<Money<Inr>>> salaries, List<List<Money<Inr>>> carts,
  List<Money<Currency>> amounts, List<Pii<Money<Currency>>> incomes, List<List<Money<Currency>>> many,
) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        in_show,
        &[
            (
                "Money<Inr>? most = prices.max()",
                &["prices: List<Money<Inr>>", "prices.max(): Money<Inr>?"],
            ),
            (
                "List<Pii<Money<Inr>>> rising = salaries.sorted()",
                &[
                    "salaries: List<Pii<Money<Inr>>>",
                    "salaries.sorted(): List<Pii<Money<Inr>>>",
                ],
            ),
            (
                "Pii<Money<Inr>>? most = largest(salaries)",
                &[
                    "salaries: List<Pii<Money<Inr>>>",
                    "largest(salaries): Pii<Money<Inr>>?",
                ],
            ),
            (
                "List<Money<Inr>?> most = carts.map(largest)",
                &[
                    "carts: List<List<Money<Inr>>>",
                    "largest: (List<Money<Inr>>) => Money<Inr>?",
                    "carts.map(largest): List<Money<Inr>?>",
                ],
            ),
            // By something that has an order.
            (
                "List<Money<Currency>> byCode = amounts.sortedBy((Money<Currency> a) => a.currency.code)",
                &[
                    "amounts: List<Money<Currency>>",
                    "a: Money<Currency>",
                    "a.currency: Currency",
                    "a.currency.code: string",
                    "(Money<Currency> a) => a.currency.code: (Money<Currency>) => string",
                    "amounts.sortedBy((Money<Currency> a) => a.currency.code): List<Money<Currency>>",
                ],
            ),
        ],
        vec![
            ("Money<Currency>? most = «amounts.max()»", no_order()),
            (
                "List<Pii<Money<Currency>>> rising = «incomes.sorted()»",
                no_order(),
            ),
            (
                "Pii<Money<Currency>>? most = «largest(incomes)»",
                no_order(),
            ),
            (
                "List<Money<Currency>?> most = many.map(«largest»)",
                no_order(),
            ),
            (
                "List<Money<Currency>> same = «amounts.sortedBy((Money<Currency> a) => a)»",
                no_order(),
            ),
        ],
    );
}

/// The currency of a `Money<C>` is one that only the caller knows, so it may be `Currency`.
#[test]
fn amounts_in_the_currency_of_a_type_parameter_have_no_order() {
    let whole = Around {
        path: "lib/a.lr",
        item: "most",
        before: LARGEST,
        after: "",
    };
    assert_rows(
        whole,
        &[(
            "function Money<C>? most<C>(List<Money<C>> all) { return all.first }",
            &["all: List<Money<C>>", "all.first: Money<C>?"],
        )],
        vec![
            (
                "function Money<C>? most<C>(List<Money<C>> all) { return «largest(all)» }",
                no_order(),
            ),
            (
                "function List<Money<C>> most<C>(List<Money<C>> all) { return «all.sorted()» }",
                no_order(),
            ),
        ],
    );
}

/// What the error says to write.
#[test]
#[ignore = "waits for the functions of `Money`, like `converted`"]
fn amounts_in_several_currencies_are_sorted_by_what_they_are_worth_in_one() {
    let in_show = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
function number rateOf(Currency from) { return if (from is Inr) 1 else 90 }
function void show(List<Money<Currency>> amounts) {
  ",
        after: "\n}\n",
    };
    let sorted = "List<Money<Currency>> rising = amounts.sortedBy((Money<Currency> a) => a.converted(to: Inr, rate: rateOf(a.currency), rounding: Nearest))";
    assert_rows(in_show, &[], vec![(sorted, vec![])]);
}
