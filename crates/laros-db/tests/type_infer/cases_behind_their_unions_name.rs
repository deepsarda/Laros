//! A case behind its union's name, as in `Plan.Free` (Language specification → Types → Unions). A slip in its name is
//! told the case that's near, like one in a case alone.

use laros_base::Name;
use laros_diagnostics::messages::T014;
use laros_diagnostics::{Arg, NoteId};
use laros_hir::CurrencyId;

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Plan = Free | Pro
union Shape = Circle(number radius) | Square(number side)
union SaveError = Full
function void show(Plan plan) {
  ",
    after: "\n}\n",
};

fn near(ty: &'static str, name: &'static str, near: &'static str) -> Vec<Says> {
    vec![T014::Near { ty, name, near }.into()]
}

fn no_such(ty: &'static str, name: &'static str) -> Vec<Says> {
    vec![T014::NoSuchMember { ty, name }.into()]
}

/// What a union's name says of a case that's near none of what it `has`.
fn no_case<'a>(
    r#type: &'static str,
    name: &'static str,
    has: impl IntoIterator<Item = &'a str>,
) -> Vec<Says> {
    let cases = Arg::names(NoteId::Names, has.into_iter().map(Name::new));
    vec![
        T014::NoSuchCase {
            r#type,
            name,
            cases,
        }
        .into(),
    ]
}

#[test]
fn a_slip_in_a_case_behind_its_unions_name_is_told_the_case_that_is_near() {
    let currencies = CurrencyId::all().map(CurrencyId::name);
    assert_rows(
        IN_SHOW,
        &[
            (
                "Plan other = Plan.Free",
                &["Plan: no type", "Plan.Free: Plan"],
            ),
            (
                "Shape shape = Shape.Circle(2)",
                &["Shape: no type", "2: number", "Shape.Circle(2): Shape"],
            ),
            (
                "Currency paid = Currency.Usd",
                &["Currency: no type", "Currency.Usd: Usd"],
            ),
            (
                "Currency? paid = Currency.parse(\"USD\")",
                &[
                    "Currency: no type",
                    "\"USD\": string",
                    "Currency.parse(\"USD\"): Currency?",
                ],
            ),
            (
                "Result<number, SaveError> saved = Result.Ok(1)",
                &[
                    "Result: no type",
                    "1: number",
                    "Result.Ok(1): Result<number, SaveError>",
                ],
            ),
        ],
        vec![
            ("Plan other = «Plan.Fre»", near("Plan", "Fre", "Free")),
            (
                "Shape shape = «Shape.Circl»(2)",
                near("Shape", "Circl", "Circle"),
            ),
            (
                "Currency paid = «Currency.Uds»",
                near("Currency", "Uds", "Usd"),
            ),
            (
                "Currency? paid = «Currency.prase»(\"USD\")",
                near("Currency", "prase", "parse"),
            ),
            (
                "Result<number, SaveError> saved = «Result.Okk»(1)",
                near("Result", "Okk", "Ok"),
            ),
            // Where nothing says which type is expected.
            (
                "log.info(\"signed up\", plan: «Plan.Fre»)",
                near("Plan", "Fre", "Free"),
            ),
            // What's near nothing.
            (
                "Plan other = «Plan.Gold»",
                no_case("Plan", "Gold", ["Free", "Pro"]),
            ),
            (
                "Shape shape = «Shape.Hexagon»(2)",
                no_case("Shape", "Hexagon", ["Circle", "Square"]),
            ),
            (
                "Currency paid = «Currency.Rupees»",
                no_case("Currency", "Rupees", currencies.chain(["parse"])),
            ),
            (
                "Result<number, SaveError> saved = «Result.Success»(1)",
                no_such("Result", "Success"),
            ),
        ],
    );
}

/// A value has one case, and code asks which with `is` or `match`.
#[test]
fn a_case_behind_a_value_is_told_to_ask_which_one_it_is() {
    let asks = T014::FieldNotOnUnion {
        r#type: "Plan",
        name: "Free",
    };
    let no_member = T014::NoSuchMember {
        ty: "Plan",
        name: "Fre",
    };
    assert_rows(
        IN_SHOW,
        &[(
            "boolean free = plan is Free",
            &["plan: Plan", "plan is Free: boolean"],
        )],
        vec![
            ("boolean free = «plan.Free»", vec![asks.into()]),
            ("boolean free = «plan.Fre»", vec![no_member.into()]),
        ],
    );
}
