//! `scores.sorted((number a, number b) => b - a)`, as in JavaScript. In Laros a function goes to `sortedWith` when it
//! says which of two items comes first, and to `sortedBy` when it gives what one item is sorted by (API reference → 1.4
//! `List<T>`). The error names the right one of them.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T014, T015};

use crate::programs::{Around, assert_rows_alone, does_not_fit};
use crate::rows_in_a_project::InProject;

const BEFORE: &str = "\
record User { string name; number age }
function number oldestFirst(User a, User b) { return b.age - a.age }
function number ageOf(User user) { return user.age }
function void show(List<User> users, List<number> numbers, ((User, User) => number) order, User first) {
  mut List<User> people = users
  mut List<number> ages = numbers
";

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: BEFORE,
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn of_two(callee: &str, other: &str) -> Message {
    let count = "two items";
    T015::FunctionForAnother {
        callee,
        other,
        count,
    }
    .into()
}

fn of_one(callee: &str, other: &str) -> Message {
    let count = "one item";
    T015::FunctionForAnother {
        callee,
        other,
        count,
    }
    .into()
}

#[test]
fn a_function_of_two_items_goes_to_sorted_with() {
    let sorted = || of_two("sorted", "sortedWith").into();
    let sort = || of_two("sort", "sortWith").into();
    IN_SHOW.assert_mended(vec![
        (
            "List<number> falling = numbers.«sorted»((number a, number b) => b - a)",
            sorted(),
            "List<number> falling = numbers.sortedWith((number a, number b) => b - a)",
        ),
        (
            "ages.«sort»((number a, number b) => b - a)",
            sort(),
            "ages.sortWith((number a, number b) => b - a)",
        ),
        // Items that have no order of their own don't need one for that.
        (
            "List<User> oldest = users.«sorted»((User a, User b) => b.age - a.age)",
            sorted(),
            "List<User> oldest = users.sortedWith((User a, User b) => b.age - a.age)",
        ),
        (
            "people.«sort»((User a, User b) => b.age - a.age)",
            sort(),
            "people.sortWith((User a, User b) => b.age - a.age)",
        ),
        // One that has a name, or came in as a parameter.
        (
            "List<User> oldest = users.«sorted»(oldestFirst)",
            sorted(),
            "List<User> oldest = users.sortedWith(oldestFirst)",
        ),
        (
            "List<User> oldest = users.«sorted»(order)",
            sorted(),
            "List<User> oldest = users.sortedWith(order)",
        ),
        (
            "List<User> oldest = users.«sortedBy»((User a, User b) => b.age - a.age)",
            of_two("sortedBy", "sortedWith").into(),
            "List<User> oldest = users.sortedWith((User a, User b) => b.age - a.age)",
        ),
        // The next line of a chain goes on with the sorted list.
        (
            "\
  List<string> names = users
    .filter((User u) => u.age > 17)
    .«sorted»((User a, User b) => b.age - a.age)
    .take(3)
    .map((User u) => u.name)",
            sorted(),
            "\
  List<string> names = users
    .filter((User u) => u.age > 17)
    .sortedWith((User a, User b) => b.age - a.age)
    .take(3)
    .map((User u) => u.name)",
        ),
    ]);
}

#[test]
fn a_function_of_one_item_goes_to_sorted_by() {
    let sorted = || of_one("sorted", "sortedBy").into();
    IN_SHOW.assert_mended(vec![
        (
            "List<User> youngest = users.«sorted»((User u) => u.age)",
            sorted(),
            "List<User> youngest = users.sortedBy((User u) => u.age)",
        ),
        (
            "List<User> youngest = users.«sorted»(ageOf)",
            sorted(),
            "List<User> youngest = users.sortedBy(ageOf)",
        ),
        (
            "List<User> oldest = users.«sorted»((User u) => u.age, descending: true)",
            sorted(),
            "List<User> oldest = users.sortedBy((User u) => u.age, descending: true)",
        ),
        (
            "people.«sort»((User u) => u.age)",
            of_one("sort", "sortBy").into(),
            "people.sortBy((User u) => u.age)",
        ),
        (
            "User? oldest = users.«max»((User u) => u.age)",
            of_one("max", "maxBy").into(),
            "User? oldest = users.maxBy((User u) => u.age)",
        ),
        (
            "User? youngest = users.«min»((User u) => u.age)",
            of_one("min", "minBy").into(),
            "User? youngest = users.minBy((User u) => u.age)",
        ),
        (
            "List<User> one = users.«distinct»((User u) => u.name)",
            of_one("distinct", "distinctBy").into(),
            "List<User> one = users.distinctBy((User u) => u.name)",
        ),
        (
            "\
  List<string> names = users
    .«sorted»((User u) => u.name)
    .map((User u) => u.name)",
            sorted(),
            "\
  List<string> names = users
    .sortedBy((User u) => u.name)
    .map((User u) => u.name)",
        ),
    ]);
}

/// What the right function gives counts behind the mistake too, so the next one has an error of its own.
#[test]
fn what_stands_behind_the_mistake_has_the_types_that_it_will_have() {
    const AROUND: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: BEFORE,
        after: "\n}\n",
    };
    assert_rows_alone(
        AROUND,
        &[],
        vec![
            (
                "List<string> best = «users.«sorted»((User a, User b) => b.age - a.age).take(3)»",
                vec![
                    does_not_fit("List<User>", "List<string>").into(),
                    of_two("sorted", "sortedWith").into(),
                ],
            ),
            (
                "string oldest = «users.«max»((User u) => u.age)»",
                vec![
                    does_not_fit("User?", "string").into(),
                    of_one("max", "maxBy").into(),
                ],
            ),
        ],
    );
}

/// `sorted` itself takes only `descending`, and that by its name.
#[test]
fn each_function_that_sorts_takes_what_is_meant_for_it() {
    IN_SHOW.assert_types(&[
        (
            "List<number> falling = numbers.sorted(descending: true)",
            &[
                "users: List<User>",
                "numbers: List<number>",
                "numbers: List<number>",
                "true: boolean",
                "numbers.sorted(descending: true): List<number>",
            ],
        ),
        (
            "List<User> oldest = users.sortedBy((User u) => u.age, descending: true)",
            &[
                "users: List<User>",
                "numbers: List<number>",
                "users: List<User>",
                "u: User",
                "u.age: number",
                "(User u) => u.age: (User) => number",
                "true: boolean",
                "users.sortedBy((User u) => u.age, descending: true): List<User>",
            ],
        ),
        (
            "List<User> oldest = users.sortedWith(oldestFirst)",
            &[
                "users: List<User>",
                "numbers: List<number>",
                "users: List<User>",
                "oldestFirst: (User, User) => number",
                "users.sortedWith(oldestFirst): List<User>",
            ],
        ),
    ]);
    let (name, callee) = ("descending", "sorted");
    IN_SHOW.assert_mended(vec![(
        "List<number> falling = numbers.sorted(«true»)",
        T015::OptionByPosition { name, callee }.into(),
        "List<number> falling = numbers.sorted(descending: true)",
    )]);
}

/// The value is read to see whether it's a function, and a mistake in it is still said once.
#[test]
fn a_mistake_in_what_is_given_to_sorted_by_has_one_error() {
    let near = T014::Near {
        ty: "User",
        name: "agee",
        near: "age",
    };
    IN_SHOW.assert_mistakes(vec![(
        "List<User> youngest = users.sortedBy(«first.agee»)",
        near.into(),
        "List<User> youngest = users.sortedBy((User u) => u.age)",
    )]);
}
