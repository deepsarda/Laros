//! "A currency's name is written bare only where a currency is expected …. Anywhere else it's qualified: `Currency.Inr`"
//! (Language specification → Types → Money and Currency, rule 2). In a type, only `Money` expects one.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T002, T010};

use crate::marked_rows::{Around, assert_one_error_each, assert_rows};

const LIBRARY: Around<'_> = Around {
    path: "lib/a.lr",
    above: "record Price<C> { Money<C> amount }\n",
    beside: &[],
};

/// Each place of a type that isn't in `Money`'s `< >`, with a `§` for the currency.
const NOT_IN_MONEY: [&str; 8] = [
    "function void show(Price<§> value) {}",
    "function void show(List<§> value) {}",
    "function void show(Map<string, §> value) {}",
    "function void show(§ value) {}",
    "function void show(§? value) {}",
    "function void show(List<Price<§>> value) {}",
    "record Wallet { § paid }",
    "union Wallet = Paid(§ paid) | Open",
];

#[test]
fn a_currency_has_its_dot_in_each_type_but_money() {
    let right = NOT_IN_MONEY.map(|place| place.replace('§', "Currency.Usd"));
    assert_rows(
        LIBRARY,
        right.iter().map(|row| (row.as_str(), vec![])).collect(),
    );

    let (name, near) = ("Usd", "Currency.Usd");
    let says = || Message::from(F034::Near { name, near });
    let wrong = NOT_IN_MONEY.map(|place| (place.replace('§', "«Usd»"), says()));
    assert_one_error_each(LIBRARY, &wrong);
}

#[test]
fn a_currency_has_no_dot_in_money() {
    let alone = || {
        Message::from(T002::Alone {
            name: "Usd",
            of: "Currency",
        })
    };
    assert_rows(
        LIBRARY,
        vec![
            ("function void show(Money<Usd> value) {}", vec![]),
            (
                "function void show(Money<«Currency.Usd»> value) {}",
                vec![alone()],
            ),
            ("function void show(List<Money<Usd>> value) {}", vec![]),
            (
                "function void show(List<Money<«Currency.Usd»>> value) {}",
                vec![alone()],
            ),
        ],
    );
}

/// The amount in a `Price<Currency.Usd>` is a `Money<Usd>`.
#[test]
fn a_currency_behind_its_dot_is_the_same_type_as_without_one() {
    let (found, expected) = ("Money<Usd>", "Money<Inr>");
    assert_rows(
        LIBRARY,
        vec![
            (
                "function Money<Usd> amount(Price<Currency.Usd> value) { return value.amount }",
                vec![],
            ),
            (
                "function Money<Inr> amount(Price<Currency.Usd> value) { return «value.amount» }",
                vec![T010::Mismatch { found, expected }.into()],
            ),
            (
                "function Price<Currency.Usd> price() { return Price { amount: Money(500, Usd) } }",
                vec![],
            ),
            ("function Currency.Usd paid() { return Usd }", vec![]),
        ],
    );
}

#[test]
fn a_misspelled_currency_is_offered_only_where_one_is_expected() {
    let near = |name, near| F034::Near { name, near }.into();
    assert_rows(
        LIBRARY,
        vec![
            (
                "function void show(Money<«Eurr»> value) {}",
                vec![near("Eurr", "Eur")],
            ),
            (
                "function void show(Money<«INR»> value) {}",
                vec![near("INR", "Inr")],
            ),
            (
                "function void show(List<«Eurr»> value) {}",
                vec![F034::Unknown { name: "Eurr" }.into()],
            ),
            (
                "function void show(List<«INR»> value) {}",
                vec![F034::Unknown { name: "INR" }.into()],
            ),
        ],
    );
}
