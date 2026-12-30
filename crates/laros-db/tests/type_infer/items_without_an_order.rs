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

/// By the first field that has an order, and a union has none.
#[test]
fn the_error_writes_the_call_that_says_what_to_go_by() {
    for (line, callee, by) in [
        ("List<User> rising = «users.sorted()»", "sorted", "sortedBy"),
        ("«people.sort()»", "sort", "sortBy"),
        ("User? first = «users.min()»", "min", "minBy"),
        ("User? last = «users.max()»", "max", "maxBy"),
    ] {
        let says = T013::NoOrder {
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
