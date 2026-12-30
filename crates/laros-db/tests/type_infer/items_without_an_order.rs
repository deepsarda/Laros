//! `sorted`, `sort`, `min` and `max` of items that have no order, like records. The error writes the call that says what
//! to go by, or asks for an `impl Comparable` (API reference → 1.4 `List<T>`, below its tables).

use laros_diagnostics::messages::T013;

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Role = Reader | Writer
record User { Role role; string username; number age }
record Score { number points }
impl Comparable for Score { function number compare(Score other) { return self.points - other.points } }
function void show(List<User> users, List<number> numbers, List<Score> scores) {
  mut List<User> people = users
  mut List<number> ages = numbers
",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

const IN_EVENTS: InProject<'static> = InProject {
    item: "plan",
    before: "\
record Event { boolean isPublic; PlainDate day; string title }
function void plan(List<Event> events) {",
    ..IN_SHOW
};

/// By the first field that has an order, and a union has none.
#[test]
fn the_error_of_sorted_writes_both_calls_that_say_what_to_go_by() {
    for (line, callee) in [
        ("List<User> rising = «users.sorted()»", "sorted"),
        ("«people.sort()»", "sort"),
    ] {
        let by = format!("{callee}By");
        let says = || T013::NoOrder {
            callee,
            ty: "User",
            by: by.as_str(),
            item: "u",
            field: "username",
        };
        for advice in [
            format!("{callee}By((User u) => u.username)"),
            format!("{callee}With((User a, User b) => a.username.compare(b.username))"),
        ] {
            let followed = line.replace(&format!("{callee}()"), &advice);
            let followed = followed.replace(['«', '»'], "");
            IN_SHOW.assert_mistakes(vec![(line, says().into(), &followed)]);
        }
    }
}

/// `min` and `max` have no form that takes two items.
#[test]
fn the_error_of_min_and_max_writes_the_call_that_says_what_to_go_by() {
    for (line, callee, by) in [
        ("User? first = «users.min()»", "min", "minBy"),
        ("User? last = «users.max()»", "max", "maxBy"),
    ] {
        let says = T013::NoOrderToPick {
            callee,
            ty: "User",
            by,
            item: "u",
            field: "username",
        };
        let advice = format!("{by}((User u) => u.username)");
        let followed = line.replace(&format!("{callee}()"), &advice);
        let followed = followed.replace(['«', '»'], "");
        IN_SHOW.assert_mistakes(vec![(line, says.into(), &followed)]);
    }
}

/// The two that `sortedWith` compares can be dates.
#[test]
fn a_date_says_which_of_two_comes_first() {
    IN_EVENTS.assert_mistakes(vec![(
        "List<Event> next = «events.sorted()»",
        T013::NoOrder {
            callee: "sorted",
            ty: "Event",
            by: "sortedBy",
            item: "e",
            field: "day",
        }
        .into(),
        "List<Event> next = events.sortedWith((Event a, Event b) => a.day.compare(b.day))",
    )]);
}

/// Numbers, and a record with the `impl` that the error names too.
#[test]
fn items_with_an_order_are_sorted_as_they_are() {
    IN_SHOW.assert_right(&[
        "List<number> rising = numbers.sorted()",
        "ages.sort()",
        "number? first = numbers.min()",
        "List<Score> rising = scores.sorted()",
        "Score? last = scores.max()",
    ]);
}
