//! "The same letters in another case are always close enough, and closer than any other name" (Compiler → 12.
//! Diagnostics → A nearest name): a constant of another language and a code of ISO 4217 are in capitals throughout.

use laros_diagnostics::messages::{F007, F034, T012, T014, T015};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; number shoeSize }
union Plan = Free | Pro
function void show(User user, List<User> users, string userId, Plan plan, Money<Currency> total) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn ty(name: &str, near: &str) -> Says {
    F034::Near { name, near }.into()
}

fn value(name: &str, near: &str) -> Says {
    F007::Near { name, near }.into()
}

fn case(target: &str, found: &str, near: &str) -> Says {
    T012::NotMemberNear {
        target,
        found,
        near,
    }
    .into()
}

#[test]
fn a_name_in_capitals_throughout_is_the_one_that_laros_writes_another_way() {
    IN_SHOW.assert_mistakes(vec![
        (
            "Money<«INR»> fee = Money(500, Inr)",
            ty("INR", "Inr"),
            "Money<Inr> fee = Money(500, Inr)",
        ),
        (
            "Money<«usd»> fee = Money(500, Usd)",
            ty("usd", "Usd"),
            "Money<Usd> fee = Money(500, Usd)",
        ),
        (
            "List<«USER»> all = users",
            ty("USER", "User"),
            "List<User> all = users",
        ),
        (
            "string id = «userid»",
            value("userid", "userId"),
            "string id = userId",
        ),
        (
            "User one = User { name: \"Asha\", «SHOESIZE»: 4 }",
            T015::NearField {
                record: "User",
                field: "SHOESIZE",
                near: "shoeSize",
            }
            .into(),
            "User one = User { name: \"Asha\", shoeSize: 4 }",
        ),
        (
            "Money<Inr> fee = Money(500, «INR»)",
            case("INR", "Currency", "Inr"),
            "Money<Inr> fee = Money(500, Inr)",
        ),
        (
            "Currency paid = «INR»",
            case("INR", "Currency", "Inr"),
            "Currency paid = Inr",
        ),
        (
            "boolean isInr = total.currency == «INR»",
            case("INR", "Currency", "Inr"),
            "boolean isInr = total.currency == Inr",
        ),
        (
            "Plan next = «FREE»",
            case("FREE", "Plan", "Free"),
            "Plan next = Free",
        ),
        (
            "HttpMethod method = «POST»",
            case("POST", "HttpMethod", "Post"),
            "HttpMethod method = Post",
        ),
        (
            "number size = «user.SHOESIZE»",
            T014::Near {
                ty: "User",
                name: "SHOESIZE",
                near: "shoeSize",
            }
            .into(),
            "number size = user.shoeSize",
        ),
    ]);
}

/// Two of three letters are others, and two of four.
#[test]
fn a_name_with_other_letters_is_offered_only_where_its_close() {
    let unknown = |name| Says::from(F034::Unknown { name });
    IN_SHOW.assert_mistakes(vec![
        (
            "Money<«Ixx»> fee = Money(500, Inr)",
            unknown("Ixx"),
            "Money<Inr> fee = Money(500, Inr)",
        ),
        (
            "List<«Uxxr»> all = users",
            unknown("Uxxr"),
            "List<User> all = users",
        ),
        (
            "Plan next = «Fxxe»",
            does_not_fit("Fxxe", "Plan").into(),
            "Plan next = Free",
        ),
    ]);
}

/// `INR` is a name like any other where no currency is expected.
#[test]
fn a_currency_in_capitals_is_offered_only_where_one_is_expected() {
    IN_SHOW.assert_mistakes(vec![(
        "List<«INR»> all = []",
        F034::Unknown { name: "INR" }.into(),
        "List<Money<Inr>> all = []",
    )]);
}
