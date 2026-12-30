//! "A currency's name is written bare only where a currency is expected … Anywhere else it's qualified: `Currency.Inr`"
//! (Language specification → Types → Money and Currency, rule 2). The names in front of a `.` are in `name_errors`.

use laros_diagnostics::messages::T010;

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Show = All | Open | Finished
function void show(Money<Inr> price, Money<Currency> total, Show shown) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn not_expected(name: &'static str) -> Says {
    T010::CurrencyNotExpected { name }.into()
}

#[test]
fn a_currency_is_written_alone_where_one_is_expected_and_behind_its_union_elsewhere() {
    IN_SHOW.assert_types(&[
        (
            "string code = Currency.Inr.code",
            &[
                "Currency: no type",
                "Currency.Inr: Inr",
                "Currency.Inr.code: string",
            ],
        ),
        ("Currency chosen = Inr", &["Inr: Inr"]),
        (
            "boolean isInr = total.currency == Inr",
            &[
                "total: Money<Currency>",
                "total.currency: Currency",
                "Inr: Inr",
                "total.currency == Inr: boolean",
            ],
        ),
        // An amount in one currency expects that one.
        (
            "boolean isInr = price.currency == Inr",
            &[
                "price: Money<Inr>",
                "price.currency: Inr",
                "Inr: Inr",
                "price.currency == Inr: boolean",
            ],
        ),
    ]);
}

#[test]
fn a_currency_alone_where_nothing_expects_it_is_an_error() {
    IN_SHOW.assert_mended(vec![(
        "log.info(\"paid\", code: «Usd»)",
        not_expected("Usd"),
        "log.info(\"paid\", code: Currency.Usd)",
    )]);
    // Another one than the amount's.
    IN_SHOW.assert_mistakes(vec![(
        "boolean isUsd = price.currency == «Usd»",
        does_not_fit("Usd", "Inr").into(),
        "boolean isUsd = total.currency == Usd",
    )]);
}

/// "Your own `union Show = All | Open | Finished` keeps its case `All`, though `All` is also a currency: the Albanian
/// lek." Where nothing says which of the two it is, the error names both.
#[test]
fn a_case_of_a_union_can_have_the_name_of_a_currency() {
    IN_SHOW.assert_types(&[
        ("Show first = All", &["All: Show"]),
        (
            "boolean isAll = shown == All",
            &["shown: Show", "All: Show", "shown == All: boolean"],
        ),
        (
            "string word = match (shown) { All => \"all\"; Open => \"open\"; Finished => \"finished\" }",
            &[
                "shown: Show",
                "\"all\": string",
                "\"open\": string",
                "\"finished\": string",
                "match (shown) { All => \"all\"; Open => \"open\"; Finished => \"finished\" }: string",
            ],
        ),
    ]);
    IN_SHOW.assert_mistakes(vec![(
        "log.info(\"listed\", show: «All»)",
        not_expected("All"),
        "log.info(\"listed\", show: Show.All)",
    )]);
}
