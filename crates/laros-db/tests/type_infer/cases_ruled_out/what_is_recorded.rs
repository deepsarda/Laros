//! What the result keeps about the cases that are left: on both sides of each test (Compiler → Type checking →
//! Narrowing), and of each value that a `match` goes through (The match check).

use laros_db::LarosDb;
use laros_diagnostics::BodyPart;
use laros_hir::ExprId;
use laros_types::BodyTypes;

use super::VISITORS;
use crate::narrowing::{cases_left, says};

fn assert_says(rows: &[(&str, &[&str])]) {
    let says_in_work = |db: &LarosDb, types: &BodyTypes| says(&VISITORS, db, types);
    VISITORS.assert_kept(BodyPart::Block, says_in_work, rows);
}

/// "On top of what the tests before it have ruled out."
#[test]
fn a_second_test_says_what_is_left_of_what_the_first_one_left() {
    assert_says(&[
        (
            "function User? work(Visitor who) {\n  if («who is Guest») { return null }\n  if («who is Admin») { return null }\n  return who\n}",
            &[
                "true: who is Guest; false: who is Visitor with User | Admin left",
                "true: who is Admin; false: who is User",
            ],
        ),
        (
            "function string work(Reader who) {\n  if («who is Guest») { return \"\" }\n  if («who is User») { return \"\" }\n  if («who is Bot») { return \"\" }\n  return who.level\n}",
            &[
                "true: who is Guest; false: who is Reader with User | Admin | Bot left",
                "true: who is User; false: who is Reader with Admin | Bot left",
                "true: who is Bot; false: who is Admin",
            ],
        ),
        // A new case has no type of its own.
        (
            "function number work(Plan plan) {\n  if («plan is Free») { return 0 }\n  if («plan is Pro») { return plan.seats }\n  return plan.seats\n}",
            &[
                "true: plan is Plan with Free left; false: plan is Plan with Pro | Team left",
                "true: plan is Plan with Pro left; false: plan is Plan with Team left",
            ],
        ),
        (
            "function string work(Entry entry) {\n  if («entry is Invited») { return entry.by }\n  if («entry is Blocked») { return entry.by }\n  return entry.id\n}",
            &[
                "true: entry is Entry with Invited left; false: entry is Entry with User | Blocked left",
                "true: entry is Entry with Blocked left; false: entry is User",
            ],
        ),
        (
            "function string work(Post post) {\n  if («post.author is Guest») { return \"\" }\n  return post.author.name\n}",
            &["true: post.author is Guest; false: post.author is Visitor with User | Admin left"],
        ),
    ]);
}

#[test]
fn a_null_is_one_of_the_cases_that_are_left() {
    assert_says(&[
        (
            "function string work(Visitor? who) {\n  if («who is Guest») { return \"\" }\n  if («who == null») { return \"\" }\n  return who.name\n}",
            &[
                "true: who is Guest; false: who is Visitor? with null | Visitor(User | Admin) left",
                "true: who is Visitor? with null left; false: who is Visitor with User | Admin left",
            ],
        ),
        (
            "function string work(Visitor? who) {\n  if («who == null») { return \"\" }\n  if («who is Guest») { return \"\" }\n  return who.name\n}",
            &[
                "true: who is Visitor? with null left; false: who is Visitor",
                "true: who is Guest; false: who is Visitor with User | Admin left",
            ],
        ),
        // The `null` alone.
        (
            "function string work(Account? who) {\n  if («who is User») { return \"\" }\n  if («who is Admin») { return \"\" }\n  return who?.name ?? \"\"\n}",
            &[
                "true: who is User; false: who is Admin?",
                "true: who is Admin; false: who is Admin? with null left",
            ],
        ),
    ]);
}

/// "A union inside the union counts by its own cases."
#[test]
fn what_is_left_of_a_union_inside_the_union_stands_in_its_case() {
    assert_says(&[
        (
            "function string work(Actor who) {\n  if («who is User») { return \"\" }\n  if («who is Guest») { return \"\" }\n  return who.level\n}",
            &[
                "true: who is User; false: who is Actor with Account(Admin) | Guest left",
                "true: who is Guest; false: who is Admin",
            ],
        ),
        // The last one of `Account` takes `Account` with it.
        (
            "function string work(Actor who) {\n  if («who is User») { return \"\" }\n  if («who is Admin») { return \"\" }\n  return who.city\n}",
            &[
                "true: who is User; false: who is Actor with Account(Admin) | Guest left",
                "true: who is Admin; false: who is Guest",
            ],
        ),
        (
            "function string work(Actor who) {\n  if («who is Guest») { return \"\" }\n  if («who is User») { return \"\" }\n  return who.level\n}",
            &[
                "true: who is Guest; false: who is Account",
                "true: who is User; false: who is Admin",
            ],
        ),
        // A test for the union inside finds what's left of it.
        (
            "function string work(Actor who) {\n  if («who is User») { return \"\" }\n  if («who is Account») { return who.level }\n  return who.city\n}",
            &[
                "true: who is User; false: who is Actor with Account(Admin) | Guest left",
                "true: who is Admin; false: who is Guest",
            ],
        ),
        (
            "function string work(Actor who) {\n  if («who is Account») { return who.name }\n  return who.city\n}",
            &["true: who is Account; false: who is Guest"],
        ),
    ]);
}

/// "What's left of each place is what's left in one of the two."
#[test]
fn an_or_and_an_and_leave_what_is_left_in_one_of_the_two() {
    assert_says(&[
        (
            "function string work(Visitor who) { return if (««who is User» || «who is Admin»») who.name else who.city }",
            &[
                "true: who is Visitor with User | Admin left; false: who is Visitor with Admin | Guest left, who is Guest",
                "true: who is User; false: who is Visitor with Admin | Guest left",
                "true: who is Admin; false: who is Guest",
            ],
        ),
        // Both cases of the union inside are all of it.
        (
            "function string work(Actor who) { return if (««who is User» || «who is Admin»») who.name else who.city }",
            &[
                "true: who is Account; false: who is Actor with Account(Admin) | Guest left, who is Guest",
                "true: who is User; false: who is Actor with Account(Admin) | Guest left",
                "true: who is Admin; false: who is Guest",
            ],
        ),
        (
            "function string work(Visitor who) { return if (««!(«who is User»)» && «!(«who is Admin»)»») who.city else who.name }",
            &[
                "true: who is Visitor with Admin | Guest left, who is Guest; false: who is Visitor with User | Admin left",
                "true: who is Visitor with Admin | Guest left; false: who is User",
                "true: who is User; false: who is Visitor with Admin | Guest left",
                "true: who is Guest; false: who is Admin",
                "true: who is Admin; false: who is Guest",
            ],
        ),
        // The `null` and a case of the value.
        (
            "function string work(Account? who) { return if (««who == null» || «who is User»») \"\" else who.level }",
            &[
                "true: who is User?; false: who is Account, who is Admin",
                "true: who is Account? with null left; false: who is Account",
                "true: who is User; false: who is Admin",
            ],
        ),
        (
            "function number work(Plan? plan) { return if (««plan == null» || «plan is Free»») 0 else plan.seats }",
            &[
                "true: plan is Plan? with null | Plan(Free) left; false: plan is Plan, plan is Plan with Pro | Team left",
                "true: plan is Plan? with null left; false: plan is Plan",
                "true: plan is Plan with Free left; false: plan is Plan with Pro | Team left",
            ],
        ),
    ]);
}

/// "`==` with a value that's never `null`" only says that there is one.
#[test]
fn a_comparison_with_a_case_says_nothing_about_the_cases() {
    assert_says(&[
        (
            "function number work(Plan plan) {\n  if (plan == Free) { return 0 }\n  return 1\n}",
            &[],
        ),
        (
            "function number work(Plan? plan) {\n  if («plan == Free») { return 0 }\n  return 1\n}",
            &["true: plan is Plan"],
        ),
    ]);
}

/// What's left of each value that a `match` goes through, where something is ruled out.
pub(super) fn left_of_matched_values(db: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let left = types.cases_left.iter();
    left.map(|(value, left)| (*value, cases_left(db, &types.expr_ty[*value], left)))
        .collect()
}

/// "The cases that a test in front of the `match` has ruled out count as taken."
#[test]
fn a_matched_value_is_kept_with_the_cases_that_are_left() {
    VISITORS.assert_kept(
        BodyPart::Block,
        left_of_matched_values,
        &[
            (
                "function string work(Visitor who) {\n  if (who is Guest) { return \"\" }\n  return match («who») { User u => u.name; Admin a => a.name }\n}",
                &["User | Admin"],
            ),
            (
                "function number work(Plan plan) {\n  if (plan is Free || plan is Pro) { return 0 }\n  return match («plan») { Team(seats, _) => seats }\n}",
                &["Team"],
            ),
            (
                "function string work(Actor who) {\n  if (who is User) { return \"\" }\n  return match («who») { Admin a => a.name; Guest g => g.city }\n}",
                &["Account(Admin) | Guest"],
            ),
            (
                "function string work(Visitor? who) {\n  if (who is Guest) { return \"\" }\n  return match («who») { null => \"\"; User u => u.name; Admin a => a.name }\n}",
                &["null | Visitor(User | Admin)"],
            ),
            (
                "function string work(Post post) {\n  if (post.author is Guest) { return \"\" }\n  return match («post.author») { User u => u.name; Admin a => a.name }\n}",
                &["User | Admin"],
            ),
            // In each branch, its own.
            (
                "function string work(Reader who) {\n  return if (who is User || who is Admin) match («who») { User u => u.name; Admin a => a.name } else match («who») { Guest g => g.city; Bot b => b.maker }\n}",
                &["User | Admin", "Guest | Bot"],
            ),
            // Nothing is ruled out: no test, tests that leave all, one of another value, and one that the variable was
            // assigned behind.
            (
                "function string work(Account who) { return match (who) { User u => u.name; Admin a => a.name } }",
                &[],
            ),
            (
                "function string work(Account who) { return if (who is User || who is Admin) match (who) { User u => u.name; Admin a => a.name } else \"\" }",
                &[],
            ),
            (
                "function string work(Visitor other, Account who) {\n  if (other is Guest) { return \"\" }\n  return match (who) { User u => u.name; Admin a => a.name }\n}",
                &[],
            ),
            (
                "function string work(Visitor who, Visitor other) {\n  mut Visitor own = who\n  if (own is Guest) { return \"\" }\n  own = other\n  return match (own) { User u => u.name; Admin a => a.name; Guest g => g.city }\n}",
                &[],
            ),
        ],
    );
}
