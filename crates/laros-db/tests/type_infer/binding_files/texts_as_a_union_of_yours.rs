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
import { plan, plans, lastPlan, first, short, shortPlans, shortRow, rows, currency } from \"~/bindings/plans.ts\"
import { oldPlan, oldRows, planOrYears, PlanRow, OldRow } from \"~/bindings/plans.ts\"
tag Shop
union Plan = Free | Paid
union Wide = Free | Paid | Team
union Short = @named(\"free\") Free | @named(\"paid\") Paid
union Bought = Free | Paid(number years)
record Buyer { string id; Plan plan }
record ShortBuyer { string id; Short plan }",
    after: "",
    beside: &[("bindings/plans.ts", include_str!("plans.ts"))],
    without_a_type: &[],
};

/// `Plan` as the help writes it for the texts of `short` and `ShortRow`.
const NAMED_PLAN: &str = "union Plan = @named(\"free\") Free | @named(\"paid\") Paid";

pub(super) fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

/// Texts that are the cases of the union `expected` in other letters. `line` is that union with a `@named` for each.
fn not_named(found: &'static str, expected: &'static str, line: &'static str) -> Says {
    T010::TextsNotNamed {
        found,
        expected,
        line,
    }
    .into()
}

fn a_plan_of_buyers_in_other_letters() -> Says {
    T010::FieldTextsNotNamed {
        from: "ShortRow",
        field: "plan",
        found: "\"free\" | \"paid\"",
        to: "Buyer",
        expected: "Plan",
        line: NAMED_PLAN,
    }
    .into()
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

/// A text is its case's name to the letter, and `@named("…")` in front of a case is the text that it has outside the code
/// (Language specification → Types → Unions, rule 8). `Short` has them.
#[test]
fn texts_that_are_the_cases_in_other_letters_say_how_to_name_them() {
    let texts = "\"free\" | \"paid\"";
    PLANS.assert_mistakes(vec![
        (
            "function Result<Plan, JsError> load() { Plan now = «short()?»\n return Ok(now) }",
            not_named(texts, "Plan", NAMED_PLAN),
            "function Result<Short, JsError> load() { Short now = short()?\n return Ok(now) }",
        ),
        (
            "function Result<List<Plan>, JsError> load() { List<Plan> all = «shortPlans()?»\n return Ok(all) }",
            not_named("List<\"free\" | \"paid\">", "List<Plan>", NAMED_PLAN),
            "function Result<List<Short>, JsError> load() { List<Short> all = shortPlans()?\n return Ok(all) }",
        ),
        (
            "function Result<Buyer, JsError> load() { Buyer one = «shortRow()?»\n return Ok(one) }",
            a_plan_of_buyers_in_other_letters(),
            "function Result<ShortBuyer, JsError> load() { ShortBuyer one = shortRow()?\n return Ok(one) }",
        ),
        // A case that's no text's stays as it is.
        (
            "function Result<Wide, JsError> load() { Wide now = «short()?»\n return Ok(now) }",
            not_named(
                texts,
                "Wide",
                "union Wide = @named(\"free\") Free | @named(\"paid\") Paid | Team",
            ),
            "function Result<Wide, JsError> load() { Wide now = plan()?\n return Ok(now) }",
        ),
        // `Paid` holds a number here, so its name alone wouldn't help.
        (
            "function Result<Bought, JsError> load() { Bought now = «short()?»\n return Ok(now) }",
            mismatch(texts, "Bought"),
            "function Result<Short, JsError> load() { Short now = short()?\n return Ok(now) }",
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
        (
            "@reads(Shop)\nfunction Plan load() { return «short()?» }",
            not_named("\"free\" | \"paid\"", "Plan", NAMED_PLAN),
            "@reads(Shop)\nfunction Short load() { return short()? }",
        ),
        (
            "@reads(Shop)\nfunction Buyer load() { return «shortRow()?» }",
            a_plan_of_buyers_in_other_letters(),
            "@reads(Shop)\nfunction ShortBuyer load() { return shortRow()? }",
        ),
    ]);
}
