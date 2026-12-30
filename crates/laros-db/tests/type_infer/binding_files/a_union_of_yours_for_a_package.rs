//! A union of your own, given to a package that takes texts: it "fits when each of its cases is one of those texts, and
//! goes as its text" (API reference → 7.3 → Building a package's object, and receiving into your types).

use laros_diagnostics::messages::T010;

use crate::rows_in_a_project::InProject;

use super::texts_as_a_union_of_yours::{PLANS, mismatch};

const GIVEN: InProject<'static> = InProject {
    before: "\
import { plan, pay, payAll, payMaybe, payShort, buy, charge, choose, byName, note } from \"~/bindings/plans.ts\"
tag Shop
union Plan = Free | Paid
union Trial = Free
union Wide = Free | Paid | Team
union Bought = Free | Paid(number years)
record Buyer { string id; Plan plan }
record Guest { string id; Wide plan }",
    ..PLANS
};

#[test]
fn a_union_of_yours_goes_where_each_of_its_cases_is_a_text() {
    GIVEN.assert_right(&[
        "function Result<void, JsError> load(Plan now) { return pay(now) }",
        "function Result<void, JsError> load() { Plan now = plan()?\n return pay(now) }",
        "function Result<void, JsError> load(List<Plan> all) { return payAll(all) }",
        "function Result<void, JsError> load(Plan now) { return payAll([now, Paid]) }",
        "function Result<void, JsError> load(Plan? last) { return payMaybe(last) }",
        "function Result<void, JsError> load(Plan now) { return charge({ id: \"a\", plan: now }) }",
        "function Result<void, JsError> load(Plan? last) { return charge({ id: \"a\", plan: last }) }",
        "function Result<void, JsError> load(Buyer buyer) { return buy(buyer) }",
        "function Result<void, JsError> load(Map<string, Plan> all) { return byName(all) }",
        "function Result<void, JsError> load(Plan now) { return byName({ asha: now }) }",
        "function Result<void, JsError> load(Plan now) { return choose((number at) => now) }",
        // The package takes a text that yours never is.
        "function Result<void, JsError> load(Trial now) { return pay(now) }",
    ]);
    InProject {
        path: "db/plans.lr",
        ..GIVEN
    }
    .assert_right(&[
        "@writes(Shop)\nfunction void load(Plan now) { pay(now)? }",
        "@writes(Shop)\nfunction void load(Buyer buyer) { buy(buyer)? }",
    ]);
}

#[test]
fn a_union_of_yours_with_another_case_does_not_go_to_a_package() {
    GIVEN.assert_mistakes(vec![
        (
            "function Result<void, JsError> load(Wide now) { return pay(«now») }",
            mismatch("Wide", "\"Free\" | \"Paid\""),
            "function Result<void, JsError> load(Plan now) { return pay(now) }",
        ),
        // Its `Paid` holds a number, and a text holds nothing.
        (
            "function Result<void, JsError> load(Bought now) { return pay(«now») }",
            mismatch("Bought", "\"Free\" | \"Paid\""),
            "function Result<void, JsError> load(Bought now) { return pay(if (now is Free) \"Free\" else \"Paid\") }",
        ),
        // A case goes as its name, to the letter.
        (
            "function Result<void, JsError> load(Plan now) { return payShort(«now») }",
            mismatch("Plan", "\"free\" | \"paid\""),
            "function Result<void, JsError> load(Plan now) { return payShort(if (now is Free) \"free\" else \"paid\") }",
        ),
        (
            "function Result<void, JsError> load(List<Wide> all) { return payAll(«all») }",
            mismatch("List<Wide>", "List<\"Free\" | \"Paid\">"),
            "function Result<void, JsError> load(List<Plan> all) { return payAll(all) }",
        ),
        (
            "function Result<void, JsError> load(Wide now) { return charge({ id: \"a\", plan: «now» }) }",
            mismatch("Wide", "\"Free\" | \"Paid\"?"),
            "function Result<void, JsError> load(Plan now) { return charge({ id: \"a\", plan: now }) }",
        ),
        (
            "function Result<void, JsError> load(Guest guest) { return buy(«guest») }",
            T010::FieldDiffers {
                from: "Guest",
                field: "plan",
                found: "Wide",
                to: "PlanRow",
                expected: "\"Free\" | \"Paid\"",
            }
            .into(),
            "function Result<void, JsError> load(Buyer buyer) { return buy(buyer) }",
        ),
        (
            "function Result<void, JsError> load(Wide now) { return choose((number at) => «now») }",
            mismatch("Wide", "\"Free\" | \"Paid\""),
            "function Result<void, JsError> load(Plan now) { return choose((number at) => now) }",
        ),
        // Only a union of texts takes one of yours.
        (
            "function Result<void, JsError> load(Plan now) { return note(«now») }",
            mismatch("Plan", "string"),
            "function Result<void, JsError> load(Plan now) { return note(if (now is Free) \"Free\" else \"Paid\") }",
        ),
        (
            "function Result<void, JsError> load(Plan? last) { return pay(«last») }",
            mismatch("Plan?", "Plan"),
            "function Result<void, JsError> load(Plan? last) { return pay(last ?? Free) }",
        ),
    ]);
}
