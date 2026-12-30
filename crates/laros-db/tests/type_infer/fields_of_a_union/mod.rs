//! "A field that every case of a union has, with the same type, can be read without a test" (Language specification →
//! Types → A field that every case has). Any other field needs one, and "narrowing to a new case … lets you read that
//! case's fields by name" (Expressions → is, rules 4 and 6).

mod that_need_a_test;
mod without_a_test;

use laros_diagnostics::messages::T014;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const UNIONS: InProject<'static> = InProject {
    path: "lib/people.lr",
    item: "work",
    before: "\
record User { string id; string name; string? phone; Pii<string> email; number level; List<string> tags }
record Admin { List<string> permissions; string id; string name; string phone; Pii<string>? email; string level; List<string> tags }
record Guest { string id; string nickname }
record Team { string id; string label }
impl User { function string label() { return self.name } }
impl Admin { function string label() { return self.name } }
union Account = type User | type Admin
union Visitor = type User | type Admin | type Guest
union Actor = type Account | type Guest
union Owner = type User | type Team
union Entry = type User | Invited(string name, string? phone, string by)
union Question = Choice(string text, List<string> options) | YesNo(string text)
union Order = Paid(number sum, string id) | Open(string why, string id)
union Seat = Mine(string id) | Yours(string id) | Nobody
union Page<T> = Full(number total, List<T> items) | Partial(List<T> items)
union Found<T> = type T | type Guest
union Column = List<string> | List<number> | Titled(string title)
union Lines = List<string> | List<number>",
    after: "",
    beside: &[],
    without_a_type: &[],
};

/// What's said at a field `name` of `union` that the case `none` lacks. The help tests the `value` for a `case` that has it.
fn not_in_every_case(union: &str, name: &str, none: &str, (value, case): (&str, &str)) -> Says {
    T014::FieldNotInEachCase {
        r#type: union,
        name,
        none,
        value,
        case,
    }
    .into()
}
