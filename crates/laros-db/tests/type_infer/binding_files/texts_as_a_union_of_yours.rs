//! A package's union of texts, held as a union of your own (API reference → 7.3 → Building a package's object, and
//! receiving into your types): it "fits a union of yours when every literal names one of its cases, in a `db/` file as
//! anywhere else".

use laros_diagnostics::messages::T010;

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

pub(super) const PLANS: InProject<'static> = InProject {
    path: "lib/plans.server.lr",
    item: "load",
    before: "\
import { plan, plans, lastPlan, first, short, rows, currency } from \"~/bindings/plans.ts\"
import { oldPlan, oldRows, planOrYears, PlanRow, OldRow } from \"~/bindings/plans.ts\"
tag Shop
union Plan = Free | Paid
union Wide = Free | Paid | Team
union Short = @named(\"free\") Free | @named(\"paid\") Paid
union Bought = Free | Paid(number years)
record Buyer { string id; Plan plan }",
    after: "",
    beside: &[("bindings/plans.ts", include_str!("plans.ts"))],
    without_a_type: &[],
};

pub(super) fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn a_plan_that_buyers_lack() -> Says {
    T010::FieldDiffers {
        from: "OldRow",
        field: "plan",
        found: "\"Free\" | \"Gone\"",
        to: "Buyer",
        expected: "Plan",
    }
    .into()
}

#[test]
fn texts_that_are_all_cases_of_a_union_of_yours_fit_it() {
    PLANS.assert_right(&[
        "function Result<Plan, JsError> load() { Plan now = plan()?\n return Ok(now) }",
        "function Plan load(PlanRow row) { return row.plan }",
        "function Result<Plan, JsError> load() { Plan now = first()?\n return Ok(now) }",
        "function Result<Plan?, JsError> load() { Plan? last = lastPlan()?\n return Ok(last) }",
        "function Result<List<Plan>, JsError> load() { List<Plan> all = plans()?\n return Ok(all) }",
        "function Buyer load(PlanRow row) { return row }",
        "function Result<List<Buyer>, JsError> load() { List<Buyer> all = rows()?\n return Ok(all) }",
        // It may have a case that the package never gives.
        "function Result<Wide, JsError> load() { Wide now = plan()?\n return Ok(now) }",
        // `@named` is a case's name everywhere outside the code.
        "function Result<Short, JsError> load() { Short now = short()?\n return Ok(now) }",
    ]);
    PLANS.assert_mistakes(vec![
        (
            "function Result<Plan, JsError> load() { Plan now = «oldPlan()?»\n return Ok(now) }",
            mismatch("\"Free\" | \"Gone\"", "Plan"),
            "function Result<Plan, JsError> load() { Plan now = plan()?\n return Ok(now) }",
        ),
        // A text is its case's name to the letter.
        (
            "function Result<Plan, JsError> load() { Plan now = «short()?»\n return Ok(now) }",
            mismatch("\"free\" | \"paid\"", "Plan"),
            "function Result<Short, JsError> load() { Short now = short()?\n return Ok(now) }",
        ),
        (
            "function Result<Plan, JsError> load() { Plan now = «planOrYears()?»\n return Ok(now) }",
            mismatch("\"Free\" | \"Paid\" | number", "Plan"),
            "function Result<Plan, JsError> load() { Plan now = plan()?\n return Ok(now) }",
        ),
        // `Paid` holds a number here, which no text gives it.
        (
            "function Result<Bought, JsError> load() { Bought now = «plan()?»\n return Ok(now) }",
            mismatch("\"Free\" | \"Paid\"", "Bought"),
            "function Result<Plan, JsError> load() { Plan now = plan()?\n return Ok(now) }",
        ),
        (
            "function Result<Plan, JsError> load() { Plan now = «lastPlan()?»\n return Ok(now) }",
            mismatch("\"Free\" | \"Paid\"?", "\"Free\" | \"Paid\""),
            "function Result<Plan?, JsError> load() { Plan? now = lastPlan()?\n return Ok(now) }",
        ),
        (
            "function Buyer load(OldRow row) { return «row» }",
            a_plan_that_buyers_lack(),
            "function Buyer load(PlanRow row) { return row }",
        ),
    ]);
}

/// The same in a `db/` file, where each value is decoded.
#[test]
fn a_database_reads_texts_as_a_union_of_yours_only_if_each_is_a_case() {
    let database = InProject {
        path: "db/plans.lr",
        ..PLANS
    };
    database.assert_right(&[
        "@reads(Shop)\nfunction Plan? load() { return lastPlan()? }",
        "@reads(Shop)\nfunction List<Plan> load() { return plans()? }",
        "@reads(Shop)\nfunction Wide load() { return plan()? }",
        "@reads(Shop)\nfunction Short load() { return short()? }",
        // A currency's text form is its code.
        "@reads(Shop)\nfunction Currency load() { return currency()? }",
    ]);
    database.assert_mistakes(vec![
        (
            "@reads(Shop)\nfunction Plan load() { return «oldPlan()?» }",
            mismatch("\"Free\" | \"Gone\"", "Plan"),
            "@reads(Shop)\nfunction Plan load() { return plan()? }",
        ),
        (
            "@reads(Shop)\nfunction List<Buyer> load() { return «oldRows()?» }",
            a_plan_that_buyers_lack(),
            "@reads(Shop)\nfunction List<Buyer> load() { return rows()? }",
        ),
        (
            "@reads(Shop)\nfunction Plan load() { return «planOrYears()?» }",
            mismatch("\"Free\" | \"Paid\" | number", "Plan"),
            "@reads(Shop)\nfunction Plan load() { return first()? }",
        ),
        (
            "@reads(Shop)\nfunction Bought load() { return «plan()?» }",
            mismatch("\"Free\" | \"Paid\"", "Bought"),
            "@reads(Shop)\nfunction Plan load() { return plan()? }",
        ),
    ]);
}
