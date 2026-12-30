//! "A case that a test rules out stays ruled out" (Language specification → Expressions → is, rule 4): what the code
//! behind the test can read, which arms a `match` there needs, and how long it lasts.

mod comparisons_with_a_case;
mod fields_of_the_cases_left;
mod how_long_it_lasts;
mod matches_on_the_cases_left;
mod one_type_behind_the_null;
mod tests_that_add_up;
mod the_null_of_the_owner;
mod what_a_test_leaves_as_it_was;
mod what_is_recorded;

use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
pub(crate) const VISITORS: InProject<'static> = InProject {
    path: "lib/visitors.lr",
    item: "work",
    before: "\
record User { string id; string name; string phone; number level }
record Admin { string id; string name; string? phone; string level; List<string> permissions }
record Guest { string id; string city; string phone; number level }
record Bot { string maker }
union Account = type User | type Admin
union Visitor = type User | type Admin | type Guest
union Actor = type Account | type Guest
union Reader = type User | type Admin | type Guest | type Bot
union Plan = Free | Pro(number seats) | Team(number seats, string owner)
union Entry = type User | Invited(string name, string by) | Blocked(string by, string why)
union Price = type Money<Currency> | OnRequest
union Page<T> = Full(number total, List<T> items) | Partial(List<T> items) | Empty
record Post { string title; Visitor author }
function Visitor? find(string id) { return null }",
    after: "",
    beside: &[],
    without_a_type: &[],
};
