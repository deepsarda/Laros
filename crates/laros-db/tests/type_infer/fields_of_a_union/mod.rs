//! "A field that every case of a union has, with the same type, can be read without a test" (Language specification →
//! Types → A field that every case has). Any other field needs one, and "narrowing to a new case … lets you read that
//! case's fields by name" (Expressions → is, rules 4 and 6).

mod copied_with_other_values;
mod set_without_a_test;
mod that_need_a_test;
mod without_a_test;

pub(crate) use without_a_test::fields;

use laros_diagnostics::messages::T014;
use laros_types::FieldStands;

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

/// The same with objects of a package, which nothing in them tells apart.
const IN_A_DRAWING: InProject<'static> = InProject {
    path: "lib/draw.client.lr",
    before: "\
import { Mark, Bar, Line, Style } from \"~/bindings/marks.ts\"
record Box { Style style; string title }
union Shape = type Bar | type Box",
    beside: &[(
        "bindings/marks.ts",
        "export interface Style { color: string }
export interface Bar { style: Style; width: number }
export interface Line { style: Style; points: number[] }
export type Mark = Bar | Line;
",
    )],
    ..UNIONS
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

/// Where a field that every case has is in the value of the union, for the code that's made from it.
const fn says_where(stands: FieldStands) -> &'static str {
    match stands {
        FieldStands::InCase => "in the case",
        FieldStands::InValue => "in its value",
        FieldStands::ByTag => "by the tag",
    }
}
