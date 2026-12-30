//! A value whose cases or items go one by one into what's expected: "a `List<User>` isn't a `List<Account>`: each item
//! would need its tag, so the conversion is a real copy, and you write it where it happens" (Language specification →
//! Types → Using one type where another is expected), and "one union doesn't widen into another" (What can be a
//! member).

use laros_diagnostics::messages::T010;

use super::far_off;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
record Admin { string name }
record Guest { string name }
record Team { List<User> people }
union Account = type User | type Admin
union Anyone = type User | type Admin | type Guest
function List<Guest> guests() { return [] }
function number count(List<Account> all) { return all.length }
function void show(List<User> users, Team team, List<string> names, List<User?> perhaps, Account account, Anyone anyone, User user) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn items_into_cases(value: &'static str) -> Says {
    T010::ItemsIntoCases {
        found: "List<User>",
        expected: "List<Account>",
        value,
        item: "User",
        name: "u",
        r#union: "Account",
    }
    .into()
}

/// The error writes the line that's right.
#[test]
fn a_list_goes_into_a_list_of_a_union_item_by_item() {
    IN_SHOW.assert_mistakes(vec![
        (
            "List<Account> all = «users»",
            items_into_cases("users"),
            "List<Account> all = users.map((User u) => Account(u))",
        ),
        (
            "List<Account> all = «team.people»",
            items_into_cases("team.people"),
            "List<Account> all = team.people.map((User u) => Account(u))",
        ),
        (
            "number all = count(«users»)",
            items_into_cases("users"),
            "number all = count(users.map((User u) => Account(u)))",
        ),
        (
            "List<Anyone> all = «guests()»",
            T010::ItemsIntoCases {
                found: "List<Guest>",
                expected: "List<Anyone>",
                value: "guests()",
                item: "Guest",
                name: "g",
                r#union: "Anyone",
            }
            .into(),
            "List<Anyone> all = guests().map((Guest g) => Anyone(g))",
        ),
    ]);
}

#[test]
fn a_union_goes_into_another_case_by_case() {
    IN_SHOW.assert_mistakes(vec![
        (
            "Anyone who = «account»",
            T010::UnionForUnion {
                found: "Account",
                expected: "Anyone",
                value: "account",
            }
            .into(),
            "Anyone who = match (account) {\n  User u => Anyone(u)\n  Admin a => Anyone(a)\n}",
        ),
        // With a case that the other one doesn't have.
        (
            "Account who = «anyone»",
            T010::UnionForUnion {
                found: "Anyone",
                expected: "Account",
                value: "anyone",
            }
            .into(),
            "Account? who = match (anyone) {\n  User u => Account(u)\n  Admin a => Account(a)\n  Guest(_) => null\n}",
        ),
    ]);
}

/// Nothing is said about cases where the items have no case there, where it's one value, or where one of two unions is
/// the library's.
#[test]
fn what_no_case_takes_has_the_general_sentence() {
    let far_off = |found, expected| far_off(found, expected).remove(0);
    IN_SHOW.assert_mistakes(vec![
        (
            "List<Account> all = «names»",
            far_off("List<string>", "List<Account>"),
            "List<Account> all = [user, account]",
        ),
        (
            "List<Account> all = «guests()»",
            far_off("List<Guest>", "List<Account>"),
            "List<Guest> all = guests()",
        ),
        (
            "List<string?> all = «names»",
            far_off("List<string>", "List<string?>"),
            "List<string> all = names",
        ),
        (
            "Account who = «guests()[0]»",
            far_off("Guest?", "Account"),
            "Account who = user",
        ),
        (
            "AfterSubmit after = «account»",
            far_off("Account", "AfterSubmit"),
            "AfterSubmit after = Keep",
        ),
    ]);
}
