//! The lint `withdrawnCurrency`: code that makes a new amount in a currency that's no longer used, and the `@allow` that
//! says why (API reference → 1.9 `Money<C>`, `Currency` and `Rounding`, under `Currency`; Language specification →
//! Attributes → Silencing a lint).

use laros_db::{ItemId, file_items, infer, placed_diagnostics, suppress_allowed};
use laros_diagnostics::messages::{T010, T041};
use laros_diagnostics::{CommandKind, Message, NoSource};

use crate::programs::{assert_no_row_is_wrong, unmarked};
use crate::{fp, make_db, render_diags};

/// Checks whole files: one message for each `«…»` in a file, in their order, once every `@allow` has silenced its own.
fn assert_files(rows: Vec<(&str, &str, Vec<Message>)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (path, marked, says) in rows {
        let (source, places) = unmarked(marked);
        assert_eq!(places.len(), says.len(), "a place for each message");
        let db = make_db(&[(path, &source)]);
        let front_end = placed_diagnostics(&db, CommandKind::Check);
        assert!(front_end.is_empty(), "{source}\n{front_end:?}");

        let file = db.laros_file(&fp(path)).expect("a Laros file");
        let items = file_items(&db, file);
        let of_bodies = items.all_items().flat_map(|item| {
            let inferred = infer(&db, ItemId::new(&db, item.key.clone()));
            inferred.diagnostics.clone()
        });
        let mut left = of_bodies.collect();
        suppress_allowed(&db, &mut left);
        let mut found: Vec<_> = render_diags(&db, &left)
            .into_iter()
            .map(|e| (e.range.expect("a place"), e.message, e.fix))
            .collect();
        found.sort_by_key(|(place, ..)| place.start);

        let expected = places.into_iter().zip(&says);
        let expected: Vec<_> = expected
            .map(|(place, m)| (place, m.text(&NoSource), m.help(&NoSource)))
            .collect();
        if found != expected {
            wrong.push(format!("{marked}\n  has {found:#?}"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

const LR: &str = "lib/a.lr";

fn withdrawn(currency: &'static str) -> Vec<Message> {
    vec![T041 { currency }.into()]
}

#[test]
fn a_new_amount_in_a_withdrawn_currency_has_a_warning() {
    assert_files(vec![
        (LR, "Money<Bgn> fee = Money(500, «Bgn»)\n", withdrawn("Bgn")),
        (LR, "Money<Eur> fee = Money(500, Eur)\n", vec![]),
        (
            LR,
            "function Money<Hrk>? read(string text) { return Money.of(text, «Hrk») }\n",
            withdrawn("Hrk"),
        ),
        (
            LR,
            "function Money<Eur>? read(string text) { return Money.of(text, Eur) }\n",
            vec![],
        ),
        (
            LR,
            "function Money<Bgn> pay(Money<Bgn> fee = Money(5, «Bgn»)) { return fee }\n",
            withdrawn("Bgn"),
        ),
        // The currency comes from somewhere else: nothing here names an old one.
        (
            LR,
            "function Money<Currency> amount(Currency of) { return Money(500, of) }\n",
            vec![],
        ),
    ]);
}

/// "It doesn't warn on a type, a `match` arm or an `is` test: reading old money is the point."
#[test]
fn old_money_is_read_without_a_warning() {
    let rows = [
        "record Order { Money<Bgn> total; Money<Currency> paid }\n",
        "function Money<Bgn> twice(Money<Bgn> total) { return total + total }\n",
        "function string sign(Currency of) {\n  return match (of) {\n    Bgn => \"лв\"\n    _ => of.code\n  }\n}\n",
        "function boolean isOld(Money<Currency> total) { return total.currency is Bgn }\n",
        "function boolean isOld(Money<Currency> total) { return total.currency == Bgn }\n",
        "function Currency? read() { return Currency.parse(\"BGN\") }\n",
        "function boolean isOld() { return Currency.Bgn.withdrawn }\n",
    ];
    assert_files(rows.map(|row| (LR, row, vec![])).into());
}

#[test]
fn an_allow_silences_the_warning_in_the_declaration_behind_it() {
    let rows = [
        (
            LR,
            "@allow(withdrawnCurrency, \"an invoice from 2024\")\nMoney<Bgn> fee = Money(500, Bgn)\n",
        ),
        (
            LR,
            "@allow(withdrawnCurrency, \"an invoice from 2024\")\nfunction Money<Bgn> fee(boolean isLarge) {\n  if (isLarge) { return Money(900, Bgn) }\n  return Money(500, Bgn)\n}\n",
        ),
        (
            LR,
            "record Order { string id }\nimpl Order {\n  @allow(withdrawnCurrency, \"an invoice from 2024\")\n  function Money<Bgn> fee() { return Money(500, Bgn) }\n}\n",
        ),
        // On everything declared inside.
        (
            LR,
            "@allow(withdrawnCurrency, \"an invoice from 2024\")\nrecord Order { Money<Bgn> fee = Money(500, Bgn) }\n",
        ),
        (
            "ui/bill.component.lr",
            "@allow(withdrawnCurrency, \"an invoice from 2024\")\ncomponent Bill() {\n  <p>@{Money(500, Bgn).decimal}</p>\n}\n",
        ),
    ];
    assert_files(rows.map(|(path, row)| (path, row, vec![])).into());
}

#[test]
fn an_allow_silences_nothing_else() {
    assert_files(vec![
        // The declaration beside it.
        (
            LR,
            "@allow(withdrawnCurrency, \"an invoice from 2024\")\nMoney<Bgn> old = Money(500, Bgn)\nMoney<Bgn> fee = Money(500, «Bgn»)\n",
            withdrawn("Bgn"),
        ),
        (
            LR,
            "function void show() {\n  @allow(withdrawnCurrency, \"an invoice from 2024\")\n  Money<Bgn> old = Money(500, Bgn)\n  Money<Bgn> fee = Money(500, «Bgn»)\n  log.info(\"seen\", value: (old + fee).decimal)\n}\n",
            withdrawn("Bgn"),
        ),
        (
            LR,
            "record Order {\n  @allow(withdrawnCurrency, \"an invoice from 2024\") Money<Bgn> old = Money(500, Bgn)\n  Money<Bgn> fee = Money(500, «Bgn»)\n}\n",
            withdrawn("Bgn"),
        ),
        // One for another lint.
        (
            LR,
            "@allow(suspiciousInputField, \"an invoice from 2024\")\nMoney<Bgn> fee = Money(500, «Bgn»)\n",
            withdrawn("Bgn"),
        ),
        // An error in the same declaration.
        (
            LR,
            "@allow(withdrawnCurrency, \"an invoice from 2024\")\nfunction boolean isDue(string name) {\n  log.info(\"seen\", value: Money(500, Bgn).decimal)\n  return «name»\n}\n",
            vec![
                T010::Mismatch {
                    found: "string",
                    expected: "boolean",
                }
                .into(),
            ],
        ),
    ]);
}

/// "Any declaration, or a field of a record" may have an `@allow`.
#[test]
fn an_allow_may_stand_on_a_variable_a_field_and_a_mut() {
    let rows = [
        (
            LR,
            "function void show() {\n  @allow(withdrawnCurrency, \"an invoice from 2024\")\n  Money<Bgn> fee = Money(500, Bgn)\n  log.info(\"seen\", decimal: fee.decimal)\n}\n",
        ),
        (
            LR,
            "function void show() {\n  @allow(withdrawnCurrency, \"an invoice from 2024\")\n  function Money<Bgn> fee() { return Money(500, Bgn) }\n  log.info(\"seen\", value: fee().decimal)\n}\n",
        ),
        (
            LR,
            "record Order {\n  @allow(withdrawnCurrency, \"an invoice from 2024\") Money<Bgn> fee = Money(500, Bgn)\n}\n",
        ),
        (
            "lib/till.store.lr",
            "store Till {\n  @allow(withdrawnCurrency, \"an invoice from 2024\")\n  mut Money<Bgn> fee = Money(500, Bgn)\n}\n",
        ),
    ];
    assert_files(rows.map(|(path, row)| (path, row, vec![])).into());
}

#[test]
fn a_conversion_into_a_withdrawn_currency_has_a_warning() {
    assert_files(vec![
        (
            LR,
            "function Money<Bgn> old(Money<Eur> price) {\n  return price.converted(to: «Bgn», rate: 1.95583, rounding: Nearest)\n}\n",
            withdrawn("Bgn"),
        ),
        (
            LR,
            "function Money<Eur> today(Money<Bgn> price) {\n  return price.converted(to: Eur, rate: 0.51129, rounding: Nearest)\n}\n",
            vec![],
        ),
    ]);
}
