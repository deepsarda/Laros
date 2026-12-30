//! `all.filter((Account a) => a is Person)` gives "the items that pass" (API reference → 1.4 `List<T>`), and each is
//! still an `Account`. For a `List<Person>`, each item is tested and given on as what the test found.

use laros_diagnostics::messages::T010;

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const ACCOUNTS: InProject<'static> = InProject {
    path: "lib/accounts.lr",
    item: "work",
    before: "\
record Person { string name; number age }
record Company { string name }
record Robot { string name }
union Account = type Person | type Company
function List<string> names(List<Person> people) { return people.map((Person p) => p.name) }",
    after: "",
    beside: &[],
    without_a_type: &[],
};

/// The error of a `List<Account>` where a list of its `member` goes.
fn keep_only(expected: &str, member: &str) -> Says {
    T010::ItemsToKeep {
        found: "List<Account>",
        expected,
        item: "Account",
        member,
    }
    .into()
}

#[test]
fn a_list_of_one_member_keeps_what_a_test_finds() {
    let people = || keep_only("List<Person>", "Person");
    ACCOUNTS.assert_mistakes(vec![
        (
            "function List<Person> work(List<Account> all) {\n  List<Person> people = «all.filter((Account a) => a is Person)»\n  return people\n}",
            people(),
            "function List<Person> work(List<Account> all) {\n  List<Person> people = all.map((Account x) => if (x is Person) x else null).withoutNulls()\n  return people\n}",
        ),
        (
            "function List<string> work(List<Account> all) { return names(«all.filter((Account a) => a is Person)») }",
            people(),
            "function List<string> work(List<Account> all) { return names(all.map((Account x) => if (x is Person) x else null).withoutNulls()) }",
        ),
        // With no `filter` at all, and for the other member.
        (
            "function List<Company> work(List<Account> all) { return «all» }",
            keep_only("List<Company>", "Company"),
            "function List<Company> work(List<Account> all) { return all.map((Account x) => if (x is Company) x else null).withoutNulls() }",
        ),
    ]);
}

#[test]
fn a_list_of_what_no_item_can_be_has_no_such_advice() {
    ACCOUNTS.assert_mistakes(vec![(
        "function List<Robot> work(List<Account> all) { return «all.filter((Account a) => a is Person)» }",
        does_not_fit("List<Account>", "List<Robot>").into(),
        "function List<Robot> work(List<Account> all) { return all.map((Account a) => Robot { name: a.name }) }",
    )]);
}

#[test]
fn a_list_that_a_test_has_filtered_holds_what_it_held() {
    ACCOUNTS.assert_types(&[
        (
            "function List<Account> work(List<Account> all) {\n  List<Account> people = all.filter((Account a) => a is Person)\n  return people\n}",
            &[
                "all: List<Account>",
                "a: Account",
                "a is Person: boolean",
                "(Account a) => a is Person: (Account) => boolean",
                "all.filter((Account a) => a is Person): List<Account>",
                "people: List<Account>",
            ],
        ),
        // Only how many there are.
        (
            "function number work(List<Account> all) { return all.filter((Account a) => a is Person).length }",
            &[
                "all: List<Account>",
                "a: Account",
                "a is Person: boolean",
                "(Account a) => a is Person: (Account) => boolean",
                "all.filter((Account a) => a is Person): List<Account>",
                "all.filter((Account a) => a is Person).length: number",
            ],
        ),
        (
            "function List<Person> work(List<Person> all) { return all.filter((Person p) => p.age >= 18) }",
            &[
                "all: List<Person>",
                "p: Person",
                "p.age: number",
                "18: number",
                "p.age >= 18: boolean",
                "(Person p) => p.age >= 18: (Person) => boolean",
                "all.filter((Person p) => p.age >= 18): List<Person>",
            ],
        ),
    ]);
}
