//! "The ones that a test in front of the `match` has ruled out need no arm" (Language specification → Patterns →
//! Exhaustiveness), and an arm for one of them "can never match" (Arms, rule 2).

use laros_diagnostics::messages::T025;

use super::VISITORS;
use crate::programs::Says;

fn left_out(cases: &'static str, example: &'static str) -> Says {
    T025::LeftOut { cases, example }.into()
}

fn never_matches() -> Says {
    T025::NeverMatches {}.into()
}

#[test]
fn a_match_needs_arms_only_for_the_cases_left() {
    VISITORS.assert_types(&[(
        "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return match (who) { User u => u.name; Admin a => a.level }\n}",
        &[
            "who: Visitor",
            "who is Guest: boolean",
            "who: Guest",
            "who.city: string",
            "who: Visitor",
            "u: User",
            "u.name: string",
            "a: Admin",
            "a.level: string",
            "match (who) { User u => u.name; Admin a => a.level }: string",
        ],
    )]);
    VISITORS.assert_right(&[
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { Pro(seats) => seats; Team(seats, _) => seats }\n}",
        "function string work(Entry entry) {\n  if (entry is User) { return entry.name }\n  return match (entry) { Invited(name, _) => name; Blocked(_, why) => why }\n}",
        // The one new case that's left.
        "function number work(Plan plan) {\n  if (plan is Free || plan is Pro) { return 0 }\n  return match (plan) { Team(seats, _) => seats }\n}",
        // In the condition's own branch, and in an `else`.
        "function string work(Visitor who) { return if (who is User || who is Admin) match (who) { User u => u.name; Admin a => a.name } else \"\" }",
        "function string work(Visitor who) { return if (who is Guest) \"\" else match (who) { User u => u.name; Admin a => a.name } }",
        // A `null` is one of the cases.
        "function string work(Visitor? who) {\n  if (who is Guest) { return \"\" }\n  return match (who) { null => \"\"; User u => u.name; Admin a => a.name }\n}",
        "function string work(Visitor? who) {\n  if (who == null || who is Guest) { return \"\" }\n  return match (who) { User u => u.name; Admin a => a.name }\n}",
        // A field.
        "function string work(Post post) {\n  if (post.author is Guest) { return \"\" }\n  return match (post.author) { User u => u.name; Admin a => a.name }\n}",
        // A name may take all that are left, since no arm names a case.
        "function string work(Visitor who) {\n  if (who is Guest) { return \"\" }\n  return match (who) { other => other.id }\n}",
        // One side of a `|` may be gone already, as behind an arm that takes it.
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { Free | Pro => 1; Team(seats, _) => seats }\n}",
    ]);
}

#[test]
fn a_match_on_a_union_inside_the_union_needs_no_arm_for_a_case_that_is_gone_there() {
    VISITORS.assert_right(&[
        "function string work(Actor who) {\n  if (who is User) { return \"\" }\n  return match (who) { Admin a => a.name; Guest g => g.city }\n}",
        "function string work(Actor who) {\n  if (who is User) { return \"\" }\n  return match (who) { Account(Admin a) => a.name; Guest g => g.city }\n}",
        // No arm names a case of `Account`, so `a` may take what's left of it.
        "function string work(Actor who) {\n  if (who is User) { return \"\" }\n  return match (who) { Account a => a.name; Guest g => g.city }\n}",
    ]);
    VISITORS.assert_mistakes(vec![
        (
            "function string work(Actor who) {\n  if (who is User) { return \"\" }\n  return «match (who) { Guest g => g.city }»\n}",
            left_out("`Account`", "Account(value)"),
            "function string work(Actor who) {\n  if (who is User) { return \"\" }\n  return match (who) { Guest g => g.city; Account(value) => value.name }\n}",
        ),
        (
            "function string work(Actor who) {\n  if (who is User) { return \"\" }\n  return match (who) { «User u» => u.name; Admin a => a.name; Guest g => g.city }\n}",
            never_matches(),
            "function string work(Actor who) {\n  return match (who) { User u => u.name; Admin a => a.name; Guest g => g.city }\n}",
        ),
    ]);
}

#[test]
fn a_missing_arm_is_named_without_the_cases_that_are_gone() {
    VISITORS.assert_mistakes(vec![
        (
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return «match (who) { User u => u.name }»\n}",
            left_out("`Admin`", "Admin(value)"),
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return match (who) { User u => u.name; Admin a => a.name }\n}",
        ),
        (
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return «match (plan) { Pro(seats) => seats }»\n}",
            left_out("`Team`", "Team(seats, owner)"),
            "function number work(Plan plan) {\n  if (plan is Free || plan is Team) { return 0 }\n  return match (plan) { Pro(seats) => seats }\n}",
        ),
        // The `null` is still there.
        (
            "function string work(Visitor? who) {\n  if (who is Guest) { return \"\" }\n  return «match (who) { User u => u.name; Admin a => a.name }»\n}",
            left_out("`null`", "null"),
            "function string work(Visitor? who) {\n  if (who == null || who is Guest) { return \"\" }\n  return match (who) { User u => u.name; Admin a => a.name }\n}",
        ),
        (
            "function string work(Visitor? who) {\n  if (who is Guest) { return \"\" }\n  return «match (who) { null => \"\" }»\n}",
            left_out("`User` and `Admin`", "User(value)"),
            "function string work(Visitor? who) {\n  if (who is Guest) { return \"\" }\n  return match (who) { null => \"\"; User u => u.name; Admin a => a.name }\n}",
        ),
        // Another value was tested.
        (
            "function string work(Visitor who, Visitor other) {\n  if (other is Guest) { return \"\" }\n  return «match (who) { User u => u.name; Admin a => a.name }»\n}",
            left_out("`Guest`", "Guest(value)"),
            "function string work(Visitor who, Visitor other) {\n  if (other is Guest) { return \"\" }\n  return match (other) { User u => u.name; Admin a => a.name }\n}",
        ),
    ]);
}

#[test]
fn an_arm_for_a_case_that_is_gone_never_matches() {
    VISITORS.assert_mistakes(vec![
        (
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return match (who) { «Guest g» => g.city; User u => u.name; Admin a => a.name }\n}",
            never_matches(),
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return match (who) { User u => u.name; Admin a => a.name }\n}",
        ),
        (
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { «Free» => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
            never_matches(),
            "function number work(Plan plan) {\n  return match (plan) { Free => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
        ),
        // Both sides of the `|`.
        (
            "function number work(Plan plan) {\n  if (plan is Free || plan is Pro) { return 0 }\n  return match (plan) { «Free | Pro» => 1; Team(seats, _) => seats }\n}",
            never_matches(),
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { Free | Pro => 1; Team(seats, _) => seats }\n}",
        ),
        // Every case has an arm, so nothing is left for the last one.
        (
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return match (who) { User u => u.name; Admin a => a.name; «_» => \"\" }\n}",
            never_matches(),
            "function string work(Visitor? who) {\n  if (who is Guest) { return who.city }\n  return match (who) { User u => u.name; Admin a => a.name; _ => \"\" }\n}",
        ),
    ]);
}

/// "If any arm names a case of a union, every case of that union must be named" (Name every case).
#[test]
fn a_catch_all_beside_a_named_case_catches_only_the_others_that_are_left() {
    let mistakes = ["«other» => other.id", "«_» => \"\""].map(|arm| {
        format!("function string work(Visitor who) {{\n  if (who is Guest) {{ return who.city }}\n  return match (who) {{ User u => u.name; {arm} }}\n}}")
    });
    let mistakes = mistakes.iter().map(|mistake| {
        let says = T025::AlsoCatches {
            cases: "`Admin`",
            example: "Admin(value)",
        };
        let right = "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return match (who) { User u => u.name; Admin(other) => other.id }\n}";
        (mistake.as_str(), says.into(), right)
    });
    VISITORS.assert_mistakes(mistakes.collect());
}

/// The case may hold a sum in another currency.
#[test]
fn a_test_for_one_currency_takes_no_arm_away() {
    VISITORS.assert_right(&[
        "function string work(Price price) {\n  if (price is Money<Usd>) { return \"dollars\" }\n  return match (price) { Money<Currency> sum => sum.decimal; OnRequest => \"\" }\n}",
    ]);
}

/// An `==` "with a value that's never `null`" says that there is one (Compiler → Type checking → Narrowing), and nothing
/// about its case.
#[test]
fn a_comparison_with_a_case_rules_nothing_out() {
    VISITORS.assert_right(&[
        "function number work(Plan plan) {\n  if (plan == Free) { return 0 }\n  return match (plan) { Free => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
        "function number work(Plan plan) {\n  if (plan == Pro(1)) { return 1 }\n  return match (plan) { Free => 0; Pro(seats) => seats; Team(seats, _) => seats }\n}",
    ]);
    VISITORS.assert_mistakes(vec![
        (
            "function number work(Plan plan) {\n  if (plan == Free) { return 0 }\n  return «match (plan) { Pro(seats) => seats; Team(seats, _) => seats }»\n}",
            left_out("`Free`", "Free"),
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return match (plan) { Pro(seats) => seats; Team(seats, _) => seats }\n}",
        ),
        (
            "function number work(Plan plan) {\n  if (plan == Free) { return 0 }\n  return «plan.seats»\n}",
            super::fields_of_the_cases_left::not_in_every_case("Plan", "seats", "Free", ("plan", "Pro")),
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return plan.seats\n}",
        ),
    ]);
}
