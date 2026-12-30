//! "Tests add up": one behind another, a `null` among them, both sides of `!`, `&&` and `||`, and a union inside the
//! union.

use laros_diagnostics::messages::{T010, T014};

use super::VISITORS;
use crate::programs::Says;

/// "One: the value is that one", with a type of its own. "Several: the value keeps its type."
#[test]
fn each_test_takes_one_more_case_away_and_the_last_type_left_is_the_values_own() {
    VISITORS.assert_types(&[
        (
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return who.name\n}",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "who: Guest",
                "who.city: string",
                "who: Visitor",
                "who.name: string",
            ],
        ),
        (
            "function User? work(Visitor who) {\n  if (who is Guest) { return null }\n  if (who is Admin) { return null }\n  return who\n}",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "null: User?",
                "who: Visitor",
                "who is Admin: boolean",
                "null: User?",
                "who: User",
            ],
        ),
        (
            "function string work(Reader who) {\n  if (who is User) { return who.name }\n  if (who is Admin) { return who.name }\n  if (who is Guest) { return who.city }\n  return who.maker\n}",
            &[
                "who: Reader",
                "who is User: boolean",
                "who: User",
                "who.name: string",
                "who: Reader",
                "who is Admin: boolean",
                "who: Admin",
                "who.name: string",
                "who: Reader",
                "who is Guest: boolean",
                "who: Guest",
                "who.city: string",
                "who: Bot",
                "who.maker: string",
            ],
        ),
        // One after the other in an `else`.
        (
            "function string work(Visitor who) { return if (who is Guest) who.city else if (who is Admin) who.level else who.name }",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "who: Guest",
                "who.city: string",
                "who: Visitor",
                "who is Admin: boolean",
                "who: Admin",
                "who.level: string",
                "who: User",
                "who.name: string",
                "if (who is Admin) who.level else who.name: string",
                "if (who is Guest) who.city else if (who is Admin) who.level else who.name: string",
            ],
        ),
    ]);
}

/// A new case has no type of its own, so the value stays a `Plan`, and its fields can be read by name.
#[test]
fn the_last_new_case_left_gives_its_fields() {
    VISITORS.assert_types(&[
        (
            "function string work(Plan plan) {\n  if (plan is Free) { return \"\" }\n  if (plan is Pro) { return \"@{plan.seats}\" }\n  return plan.owner\n}",
            &[
                "plan: Plan",
                "plan is Free: boolean",
                "\"\": string",
                "plan: Plan",
                "plan is Pro: boolean",
                "plan: Plan",
                "plan.seats: number",
                "\"@{plan.seats}\": string",
                "plan: Plan",
                "plan.owner: string",
            ],
        ),
        // Types and new cases in one union.
        (
            "function string work(Entry entry) {\n  if (entry is User) { return entry.id }\n  if (entry is Invited) { return entry.by }\n  return entry.why\n}",
            &[
                "entry: Entry",
                "entry is User: boolean",
                "entry: User",
                "entry.id: string",
                "entry: Entry",
                "entry is Invited: boolean",
                "entry: Entry",
                "entry.by: string",
                "entry: Entry",
                "entry.why: string",
            ],
        ),
        (
            "function User? work(Entry entry) {\n  if (entry is Invited) { return null }\n  if (entry is Blocked) { return null }\n  return entry\n}",
            &[
                "entry: Entry",
                "entry is Invited: boolean",
                "null: User?",
                "entry: Entry",
                "entry is Blocked: boolean",
                "null: User?",
                "entry: User",
            ],
        ),
    ]);
}

/// "For a nullable, `null` counts as one."
#[test]
fn a_null_is_ruled_out_before_the_other_cases_or_after_them() {
    VISITORS.assert_types(&[
        (
            "function string work(Visitor? who) {\n  if (who == null) { return \"\" }\n  if (who is Guest) { return who.city }\n  return who.name\n}",
            &[
                "who: Visitor?",
                "null: Visitor?",
                "who == null: boolean",
                "\"\": string",
                "who: Visitor",
                "who is Guest: boolean",
                "who: Guest",
                "who.city: string",
                "who: Visitor",
                "who.name: string",
            ],
        ),
        (
            "function string work(Visitor? who) {\n  if (who is Guest) { return who.city }\n  if (who == null) { return \"\" }\n  return who.name\n}",
            &[
                "who: Visitor?",
                "who is Guest: boolean",
                "who: Guest",
                "who.city: string",
                "who: Visitor?",
                "null: Visitor?",
                "who == null: boolean",
                "\"\": string",
                "who: Visitor",
                "who.name: string",
            ],
        ),
        // A `User` or `null` is two, so it's a `Visitor?` until the `null` is gone too.
        (
            "function User? work(Visitor? who) {\n  if (who is Guest || who is Admin) { return null }\n  Visitor? now = who\n  return if (who == null) null else who\n}",
            &[
                "who: Visitor?",
                "who is Guest: boolean",
                "who: Visitor?",
                "who is Admin: boolean",
                "who is Guest || who is Admin: boolean",
                "null: User?",
                "who: Visitor?",
                "who: Visitor?",
                "null: Visitor?",
                "who == null: boolean",
                "null: User?",
                "who: User",
                "if (who == null) null else who: User?",
            ],
        ),
    ]);
    VISITORS.assert_mistakes(vec![(
        "function string work(Visitor? who) {\n  if (who is Guest) { return who.city }\n  return «who.name»\n}",
        T014::NullableReceiver {
            inner: "Visitor",
            name: "name",
        }
        .into(),
        "function string work(Visitor? who) {\n  if (who == null || who is Guest) { return \"\" }\n  return who.name\n}",
    )]);
}

#[test]
fn a_not_an_and_and_an_or_leave_the_cases_that_one_of_their_sides_leaves() {
    VISITORS.assert_types(&[
        // "Where `who is User || who is Admin` is true, `who` is one of the two."
        (
            "function string work(Visitor who) { return if (who is User || who is Admin) who.name else who.city }",
            &[
                "who: Visitor",
                "who is User: boolean",
                "who: Visitor",
                "who is Admin: boolean",
                "who is User || who is Admin: boolean",
                "who: Visitor",
                "who.name: string",
                "who: Guest",
                "who.city: string",
                "if (who is User || who is Admin) who.name else who.city: string",
            ],
        ),
        (
            "function string work(Visitor who) { return if (!(who is User) && !(who is Admin)) who.city else who.name }",
            &[
                "who: Visitor",
                "who is User: boolean",
                "!(who is User): boolean",
                "who: Visitor",
                "who is Admin: boolean",
                "!(who is Admin): boolean",
                "!(who is User) && !(who is Admin): boolean",
                "who: Guest",
                "who.city: string",
                "who: Visitor",
                "who.name: string",
                "if (!(who is User) && !(who is Admin)) who.city else who.name: string",
            ],
        ),
        // The design's own: `null` or a `User` is left where it's false, so without the `null` it's a `User`.
        (
            "function User? work(Account? who) {\n  if (who != null && who is Admin) { return null }\n  if (who == null) { return null }\n  return who\n}",
            &[
                "who: Account?",
                "null: Account?",
                "who != null: boolean",
                "who: Account",
                "who is Admin: boolean",
                "who != null && who is Admin: boolean",
                "null: User?",
                "who: Account?",
                "null: Account?",
                "who == null: boolean",
                "null: User?",
                "who: User",
            ],
        ),
    ]);
    VISITORS.assert_right(&[
        "function string work(Visitor who) { return if (!(who is Guest)) who.name else who.city }",
        "function string work(Visitor who, boolean isOpen) {\n  if (who is Guest || isOpen) { return \"\" }\n  return who.name\n}",
        "function boolean work(Visitor who) { return who is Guest || who.name == \"Asha\" }",
        "function boolean work(Visitor who) { return !(who is Guest) && who.name == \"Asha\" }",
        "function string work(Visitor? who) { return if (who != null && !(who is Guest)) who.name else \"\" }",
        "function string work(Plan plan) { return if (plan is Pro || plan is Team) \"@{plan.seats}\" else \"\" }",
        "function string work(Reader who) { return if (who is User || who is Admin || who is Guest) who.id else who.maker }",
        // Each side has two tests of the same value, and what the second one says counts.
        "function string work(Visitor? who) { return if ((who != null && who is User) || (who != null && who is Admin)) who.name else \"\" }",
    ]);
    let no_name = |case| -> Says {
        T014::FieldNotInEachCase {
            r#type: "Visitor",
            name: "name",
            none: "Guest",
            value: "who",
            case,
        }
        .into()
    };
    VISITORS.assert_mistakes(vec![
        // Where the test is false, it can still be a `Guest`, while it's not open.
        (
            "function string work(Visitor who, boolean isOpen) {\n  if (who is Guest && isOpen) { return \"\" }\n  return «who.name»\n}",
            no_name("User"),
            "function string work(Visitor who, boolean isOpen) {\n  if (who is Guest || isOpen) { return \"\" }\n  return who.name\n}",
        ),
        (
            "function string work(Visitor who, boolean isOpen) { return if (who is User || isOpen) «who.name» else \"\" }",
            no_name("User"),
            "function string work(Visitor who, boolean isOpen) { return if (who is User && isOpen) who.name else \"\" }",
        ),
        (
            "function string work(Visitor who) { return if (who is Admin || who is Guest) «who.name» else \"\" }",
            no_name("Admin"),
            "function string work(Visitor who) { return if (who is Admin || who is User) who.name else \"\" }",
        ),
    ]);
}

/// "On an `Actor`, `a is User` being false leaves an `Admin` or a `Guest`."
#[test]
fn a_union_inside_the_union_counts_by_its_own_cases() {
    VISITORS.assert_types(&[
        (
            "function Admin? work(Actor who) {\n  if (who is User) { return null }\n  string id = who.id\n  if (who is Guest) { return null }\n  return who\n}",
            &[
                "who: Actor",
                "who is User: boolean",
                "null: Admin?",
                "who: Actor",
                "who.id: string",
                "who: Actor",
                "who is Guest: boolean",
                "null: Admin?",
                "who: Admin",
            ],
        ),
        // The other way round, it's an `Account` in between.
        (
            "function Admin? work(Actor who) {\n  if (who is Guest) { return null }\n  Account one = who\n  if (who is User) { return null }\n  return who\n}",
            &[
                "who: Actor",
                "who is Guest: boolean",
                "null: Admin?",
                "who: Account",
                "who: Account",
                "who is User: boolean",
                "null: Admin?",
                "who: Admin",
            ],
        ),
        // One test for both of its cases.
        (
            "function Guest? work(Actor who) {\n  if (who is Account) { return null }\n  return who\n}",
            &[
                "who: Actor",
                "who is Account: boolean",
                "null: Guest?",
                "who: Guest",
            ],
        ),
        (
            "function Guest? work(Actor who) {\n  if (who is User || who is Admin) { return null }\n  return who\n}",
            &[
                "who: Actor",
                "who is User: boolean",
                "who: Actor",
                "who is Admin: boolean",
                "who is User || who is Admin: boolean",
                "null: Guest?",
                "who: Guest",
            ],
        ),
    ]);
}

#[test]
fn a_second_test_for_a_case_that_is_gone_is_no_error_and_brings_nothing_back() {
    VISITORS.assert_types(&[
        (
            "function string work(Visitor who) {\n  if (who is Guest) { return \"\" }\n  boolean again = who is Guest\n  return who.name\n}",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "\"\": string",
                "who: Visitor",
                "who is Guest: boolean",
                "who: Visitor",
                "who.name: string",
            ],
        ),
        (
            "function User? work(Visitor who) {\n  if (who is Guest || who is Admin) { return null }\n  if (who is Admin) { return null }\n  return who\n}",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "who: Visitor",
                "who is Admin: boolean",
                "who is Guest || who is Admin: boolean",
                "null: User?",
                "who: Visitor",
                "who is Admin: boolean",
                "null: User?",
                "who: User",
            ],
        ),
    ]);
    VISITORS.assert_right(&[
        "function string work(Visitor who) {\n  if (who is Guest) { return \"\" }\n  if (who is Guest) { return who.city }\n  return who.name\n}",
        "function string work(Visitor who) {\n  if (who is Guest) { return \"\" }\n  if (who is Admin) { log.info(\"seen\", id: who.id) }\n  return who.name\n}",
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  if (plan is Free) { return 1 }\n  return plan.seats\n}",
        // A test for the last one that's left always holds, and is no error either.
        "function string work(Visitor who) {\n  if (who is User) { return who.name }\n  if (who is Admin) { return who.level }\n  if (who is Guest) { return who.city }\n  return \"\"\n}",
        "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  if (plan is Pro) { return plan.seats }\n  if (plan is Team) { return plan.owner.length }\n  return 1\n}",
    ]);
}

/// "A value with cases ruled out still has its union's type … a `match` gives you the one it is."
#[test]
fn a_visitor_that_can_only_be_a_user_or_an_admin_is_no_account() {
    VISITORS.assert_mistakes(vec![(
        "function Account? work(Visitor who) {\n  if (who is Guest) { return null }\n  return «who»\n}",
        T010::Mismatch {
            found: "Visitor",
            expected: "Account?",
        }
        .into(),
        "function Account? work(Visitor who) {\n  if (who is Guest) { return null }\n  return match (who) { User u => u; Admin a => a }\n}",
    )]);
}
