//! "`plan == Free` says as much as `plan is Free`, and `plan != Free` the opposite: a case without fields has only one
//! value" (Language specification → Expressions → is, rule 3). So each row here runs with `is` and with the comparisons
//! that say the same.

use laros_db::LarosDb;
use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T014, T025};
use laros_types::BodyTypes;

use super::VISITORS;
use super::fields_of_the_cases_left::not_in_every_case;
use crate::narrowing::says;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const PLANS: InProject<'static> = InProject {
    path: "lib/plans.lr",
    item: "work",
    before: "\
union Plan = Free | Pro(number seats) | Team(number seats, string owner)
union Toggle = On | Off
union Setting = type Toggle | Custom(string name)
record Busy {}
record Broken { string why }
union Trouble = type Busy | type Broken
union Price = type Money<Currency> | OnRequest
union Page<T> = Full(number total, List<T> items) | Partial(List<T> items) | Empty
record Shop { string name; Plan plan }
function Plan load() { return Free }",
    after: "",
    beside: &[],
    without_a_type: &[],
};

/// The parameter of `work`, the tests that say the same about it, and what holds where they're true and where they aren't.
type Tests<'a> = (&'a str, &'a [&'a str], &'a str, &'a str);

/// Checks what each test of `rows` keeps. The `!=` of each `==` has to say the opposite.
fn assert_says(rows: &[Tests<'_>]) {
    let mut programs = Vec::new();
    for (parameter, tests, yes, no) in rows {
        let row = |test: &str, yes: &str, no: &str| {
            let program =
                format!("function number work({parameter}) {{ return if («{test}») 1 else 0 }}");
            (program, format!("true: {yes}; false: {no}"))
        };
        for test in *tests {
            programs.push(row(test, yes, no));
            if test.contains(" == ") {
                programs.push(row(&test.replace(" == ", " != "), no, yes));
            }
        }
    }
    let expected: Vec<_> = programs.iter().map(|(_, says)| [says.as_str()]).collect();
    let rows = programs.iter().zip(&expected);
    let rows: Vec<(&str, &[&str])> = rows
        .map(|((row, _), says)| (row.as_str(), &says[..]))
        .collect();
    assert_keeps(&rows);
}

#[test]
fn a_comparison_with_a_case_says_what_a_test_for_it_says() {
    assert_says(&[
        (
            "Plan plan",
            &[
                "plan is Free",
                "plan == Free",
                "Free == plan",
                "plan == Plan.Free",
                "Plan.Free == plan",
            ],
            "plan is Plan with Free left",
            "plan is Plan with Pro | Team left",
        ),
        // The last case left is the value's own.
        (
            "Toggle toggle",
            &["toggle is On", "toggle == On", "On == toggle"],
            "toggle is Toggle with On left",
            "toggle is Toggle with Off left",
        ),
        (
            "Price price",
            &[
                "price is OnRequest",
                "price == OnRequest",
                "OnRequest == price",
            ],
            "price is Price with OnRequest left",
            "price is Money<Currency>",
        ),
        (
            "Page<number> page",
            &[
                "page is Empty",
                "page == Empty",
                "Empty == page",
                "page == Page.Empty",
            ],
            "page is Page<number> with Empty left",
            "page is Page<number> with Full | Partial left",
        ),
        // A field.
        (
            "Shop shop",
            &[
                "shop.plan is Free",
                "shop.plan == Free",
                "Free == shop.plan",
            ],
            "shop.plan is Plan with Free left",
            "shop.plan is Plan with Pro | Team left",
        ),
        // A record without fields has only one value too.
        (
            "Trouble trouble",
            &["trouble is Busy", "trouble == Busy", "Busy == trouble"],
            "trouble is Busy",
            "trouble is Broken",
        ),
    ]);
}

#[test]
fn a_value_that_may_be_null_is_there_where_it_equals_a_case() {
    assert_says(&[
        (
            "Plan? plan",
            &[
                "plan is Free",
                "plan == Free",
                "Free == plan",
                "plan == Plan.Free",
            ],
            "plan is Plan with Free left",
            "plan is Plan? with null | Plan(Pro | Team) left",
        ),
        (
            "Trouble? trouble",
            &["trouble is Busy", "trouble == Busy", "Busy == trouble"],
            "trouble is Busy",
            "trouble is Broken?",
        ),
        // So is what stands in front of the `?.`.
        (
            "Shop? shop",
            &[
                "shop?.plan is Free",
                "shop?.plan == Free",
                "Free == shop?.plan",
            ],
            "shop.plan is Plan with Free left, shop is Shop",
            "shop.plan is Plan? with null | Plan(Pro | Team) left",
        ),
    ]);
}

/// "A union inside the union counts by its own cases" (rule 4). No `is` asks for a case in there, since "a bare case isn't
/// read through members".
#[test]
fn a_comparison_with_a_case_of_a_union_inside_the_union_rules_out_that_one() {
    assert_says(&[
        (
            "Setting setting",
            &["setting == Toggle.On", "Toggle.On == setting"],
            "setting is Toggle with On left",
            "setting is Setting with Toggle(Off) | Custom left",
        ),
        (
            "Setting? setting",
            &["setting == Toggle.On", "Toggle.On == setting"],
            "setting is Toggle with On left",
            "setting is Setting? with null | Setting(Toggle(Off) | Custom) left",
        ),
    ]);
    PLANS.assert_right(&[
        "function string work(Setting setting) {\n  if (setting == Toggle.On) { return \"on\" }\n  return match (setting) { Toggle(Off) => \"off\"; Custom(name) => name }\n}",
        "function string work(Setting setting) {\n  if (setting == Toggle.On || setting == Toggle.Off) { return \"\" }\n  return setting.name\n}",
    ]);
}

/// The ways to write `plan is Free`.
const SAME: [&str; 5] = [
    "plan is Free",
    "plan == Free",
    "Free == plan",
    "!(plan != Free)",
    "!(Plan.Free != plan)",
];

/// Each program with each test of [`SAME`] in place of its `plan is Free`.
fn in_each_way(program: &str) -> [String; 5] {
    assert!(program.contains(SAME[0]), "a test in {program}");
    SAME.map(|test| program.replace(SAME[0], test))
}

#[test]
fn the_code_behind_a_comparison_needs_no_arm_for_the_case_and_reads_what_the_others_have() {
    let rows = [
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { Pro(seats) => seats; Team(seats, _) => seats }\n}",
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return plan.seats\n}",
        "function number work(Plan plan) { return if (plan is Free) 0 else plan.seats }",
        "function number work(Plan plan) { return if (!(plan is Free)) plan.seats else 0 }",
        "function boolean work(Plan plan) { return !(plan is Free) && plan.seats > 3 }",
        "function boolean work(Plan plan) { return plan is Free || plan.seats > 3 }",
        // One with a label.
        "function Pii<number> work(Pii<Plan> plan) {\n  if (plan is Free) { return 0 }\n  return plan.seats\n}",
        // With another test.
        "function string work(Plan plan) {\n  if (plan is Free || plan is Pro) { return \"\" }\n  return plan.owner\n}",
        "function string work(Plan plan) {\n  if (plan is Pro) { return \"\" }\n  if (plan is Free) { return \"\" }\n  return plan.owner\n}",
        "function number work(List<Plan> plans) {\n  mut number seats = 0\n  for (Plan plan of plans) {\n    if (plan is Free) { continue }\n    seats += plan.seats\n  }\n  return seats\n}",
        // One that may be `null`.
        "function number work(Plan? plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { null => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
        "function number work(Plan? plan) {\n  if (plan == null || plan is Free) { return 0 }\n  return plan.seats\n}",
        "function Plan work(Plan? plan) { return if (plan is Free) plan else load() }",
    ];
    let rows: Vec<_> = rows.into_iter().flat_map(in_each_way).collect();
    PLANS.assert_right(&rows.iter().map(String::as_str).collect::<Vec<_>>());
}

/// The same for a mistake, with the program beside it that's right.
fn assert_mistake_in_each_way(mistake: &str, says: impl Fn() -> Says, right: &str) {
    let programs = in_each_way(mistake).into_iter().zip(in_each_way(right));
    let programs: Vec<_> = programs.collect();
    let rows = programs.iter();
    let rows = rows.map(|(mistake, right)| (mistake.as_str(), says(), right.as_str()));
    PLANS.assert_mistakes(rows.collect());
}

#[test]
fn the_code_behind_a_comparison_has_the_errors_of_a_ruled_out_case() {
    assert_mistake_in_each_way(
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { «Free» => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
        || T025::NeverMatches {}.into(),
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { Pro(seats) => seats; Team(seats, _) => seats }\n}",
    );
    assert_mistake_in_each_way(
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return «match (plan) { Pro(seats) => seats }»\n}",
        || left_out("`Team`", "Team(seats, owner)"),
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { Pro(seats) => seats; Team(seats, owner) => seats }\n}",
    );
    // The `null` is still there.
    assert_mistake_in_each_way(
        "function number work(Plan? plan) {\n  if (plan is Free) { return 0 }\n  return «plan.seats»\n}",
        || {
            T014::NullableReceiver {
                inner: "Plan",
                name: "seats",
            }
            .into()
        },
        "function number work(Plan? plan) {\n  if (plan is Free) { return 0 }\n  return plan?.seats ?? 0\n}",
    );
    // It may be `Free` again.
    assert_mistake_in_each_way(
        "function number work(Plan first, Plan next) {\n  mut Plan plan = first\n  if (plan is Free) { return 0 }\n  plan = next\n  return «plan.seats»\n}",
        || not_in_every_case("Plan", "seats", "Free", ("plan", "Pro")),
        "function number work(Plan first, Plan next) {\n  mut Plan plan = first\n  plan = next\n  if (plan is Free) { return 0 }\n  return plan.seats\n}",
    );
}

/// "Every currency is a record with no fields, and `Currency` is the union of them" (API reference → `Money<C>`,
/// `Currency` and `Rounding` → `Currency`).
#[test]
fn a_comparison_with_a_currency_says_which_one_it_is() {
    for test in [
        "currency is Inr",
        "currency == Inr",
        "Inr == currency",
        "currency == Currency.Inr",
        "!(currency != Inr)",
    ] {
        let row = |code: &str| code.replace("currency is Inr", test);
        // The amount has the currency of its argument.
        PLANS.assert_right(&[
            &row("function Money<Inr>? work(Currency currency, number paise) { return if (currency is Inr) Money(paise, currency) else null }"),
            &row("function Money<Inr>? work(Currency? currency, number paise) { return if (currency is Inr) Money(paise, currency) else null }"),
        ]);
        PLANS.assert_mistakes(vec![(
            &row("function number work(Currency currency) {\n  if (currency is Inr) { return 1 }\n  return match (currency) { «Inr» => 1; Usd => 90; _ => 0 }\n}"),
            T025::NeverMatches {}.into(),
            &row("function number work(Currency currency) {\n  if (currency is Inr) { return 1 }\n  return match (currency) { Usd => 90; _ => 0 }\n}"),
        )]);
    }
}

/// Rule 3 of How long a narrowing lasts: "narrowed only in markup and in initializers".
#[test]
fn a_comparison_narrows_state_in_markup() {
    let card = InProject {
        path: "ui/card.component.lr",
        item: "Card",
        before: "\
union Plan = Free | Pro(number seats) | Team(number seats, string owner)
component Card(Plan first) {
  mut Plan plan = first",
        after: "  <button on:click=@{() => plan = first}>Again</button>\n}\n",
        ..PLANS
    };
    let rows = [
        "<p>@if (plan is Free) { <b>Free</b> } else { <b>@{plan.seats}</b> }</p>",
        "derived number seats = if (plan is Free) 1 else plan.seats\n  <p>@{seats}</p>",
    ];
    let rows: Vec<_> = rows.into_iter().flat_map(in_each_way).collect();
    card.assert_right(&rows.iter().map(String::as_str).collect::<Vec<_>>());
}

fn left_out(cases: &'static str, example: &'static str) -> Says {
    T025::LeftOut { cases, example }.into()
}

/// What isn't equal to another value may be in the same case all the same: a `Pro` with more seats, or a `Free` where the
/// other one is a `Team`.
#[test]
fn a_comparison_with_another_value_rules_nothing_out() {
    VISITORS.assert_right(&[
        "function number work(Plan plan) {\n  if (plan == Pro(1)) { return 1 }\n  return match (plan) { Free => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
        "function number work(Plan plan, Plan other) {\n  if (plan == other) { return 1 }\n  return match (plan) { Free => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
        "function number work(Plan plan) {\n  Plan least = Free\n  if (plan == least) { return 0 }\n  return match (plan) { Free => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
    ]);
    VISITORS.assert_mistakes(vec![
        (
            "function number work(Plan plan) {\n  if (plan == Pro(1)) { return 1 }\n  return «match (plan) { Free => 0; Team(seats, _) => seats }»\n}",
            left_out("`Pro`", "Pro(seats)"),
            "function number work(Plan plan) {\n  if (plan is Pro) { return 1 }\n  return match (plan) { Free => 0; Team(seats, _) => seats }\n}",
        ),
        (
            "function number work(Plan plan, Plan other) {\n  if (plan == other) { return 0 }\n  return «match (plan) { Pro(seats) => seats; Team(seats, _) => seats }»\n}",
            left_out("`Free`", "Free"),
            "function number work(Plan plan, Plan other) {\n  if (plan == Free) { return 0 }\n  return match (plan) { Pro(seats) => seats; Team(seats, _) => seats }\n}",
        ),
        // It's one variable that never changes, and still a variable.
        (
            "function number work(Plan plan) {\n  Plan least = Free\n  if (plan == least) { return 0 }\n  return «plan.seats»\n}",
            not_in_every_case("Plan", "seats", "Free", ("plan", "Pro")),
            "function number work(Plan plan) {\n  if (plan == Free) { return 0 }\n  return plan.seats\n}",
        ),
    ]);
}

fn assert_keeps(rows: &[(&str, &[&str])]) {
    let says_in_work = |db: &LarosDb, types: &BodyTypes| says(&PLANS, db, types);
    PLANS.assert_kept(BodyPart::Block, says_in_work, rows);
}

#[test]
fn a_comparison_with_another_value_says_only_that_there_is_one() {
    let is_there = &["true: plan is Plan"][..];
    assert_keeps(&[
        (
            "function boolean work(Plan plan, Plan other) { return plan == other }",
            &[],
        ),
        // There are many `Broken`s.
        (
            "function boolean work(Trouble trouble, Broken other) { return trouble == other }",
            &[],
        ),
        (
            "function boolean work(Plan plan) { return plan == Pro(1) }",
            &[],
        ),
        (
            "function boolean work(Plan plan) { return plan != Pro(1) }",
            &[],
        ),
        (
            "function boolean work(Plan? plan, Plan other) { return «plan == other» }",
            is_there,
        ),
        (
            "function boolean work(Plan? plan) { return «plan == Pro(1)» }",
            is_there,
        ),
        (
            "function boolean work(Plan? plan, Plan? other) { return plan == other }",
            &[],
        ),
    ]);
}

/// "Only a name or a field path narrows" (rule 5).
#[test]
fn a_comparison_of_a_call_or_an_index_says_nothing() {
    assert_keeps(&[
        ("function boolean work() { return load() == Free }", &[]),
        (
            "function boolean work(List<Plan> plans) { return plans[0] == Free }",
            &[],
        ),
    ]);
}
