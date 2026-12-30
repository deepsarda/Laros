//! `Inr.code`: "A currency's name is written bare only where a currency is expected … Anywhere else it's qualified:
//! `Currency.Inr`" (Language specification → Types → Money and Currency, rule 2). Nothing in front of a `.` expects
//! one. The other places wait for the type that's expected.

use laros_diagnostics::messages::T010;

use crate::{Expected, assert_errors, error, unknown_component};

fn not_expected(name: &str) -> Expected {
    let right = format!("Currency.{name}");
    error(T010::CurrencyNotExpected { name }).rewritten_to_do(&right)
}

#[test]
fn a_currency_in_front_of_a_dot_is_told_its_unions_name() {
    let in_a_function =
        |code: &str| format!("function void show() {{ log.info(\"a\", b: {code}) }}\n");
    for (code, name) in [
        ("«Inr».code", "Inr"),
        // The design's own line, without its `Currency.`.
        ("«Jpy».minorDigits", "Jpy"),
        // A word, too.
        ("«All».code", "All"),
    ] {
        println!("{code}");
        assert_errors(&[("lib/a.lr", &in_a_function(code))], &[not_expected(name)]);
    }
    for code in ["Currency.Inr.code", "Currency.Jpy.minorDigits"] {
        println!("{code}");
        assert_errors(&[("lib/a.lr", &in_a_function(code))], &[]);
    }
    let shown = "component A() { <p>@{«Inr».code} @{Currency.Inr.code}</p> }\n";
    assert_errors(&[("ui/a.component.lr", shown)], &[not_expected("Inr")]);
}

/// `Cup` is the Cuban peso, and `Top` the Tongan paʻanga.
#[test]
fn a_store_or_a_component_can_have_the_name_of_a_currency() {
    let store = ("ui/cup.store.lr", "store Cup { mut number size = 1 }\n");
    let right = concat!(
        "import { Cup } from \"./cup.store\"\n",
        "component Top() uses Cup { <p>@{Cup.size}</p> }\n",
        "component Shown() { <Top /> }\n",
    );
    assert_errors(&[store, ("ui/a.component.lr", right)], &[]);
    // One that nothing declares is a component that's missing, and no currency.
    assert_errors(
        &[("ui/a.component.lr", "component Shown() { <«Top» /> }\n")],
        &[unknown_component("Top")],
    );
}
