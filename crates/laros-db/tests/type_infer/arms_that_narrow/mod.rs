//! "An arm narrows the matched value as `is` does" (Language specification → Patterns → Pattern forms, rule 11). So most
//! rows stand here twice: in a `match`, and behind the test with `is` that says the same.

mod behind_a_match;
mod behind_every_branch;
mod code_that_may_not_run;
mod how_long_it_lasts;
mod in_an_arm;
mod mistakes_in_an_arm;
mod what_is_recorded;

use laros_diagnostics::messages::T014;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row stands in a function that has a value of each kind.
const WORK: InProject<'static> = InProject {
    path: "lib/work.lr",
    item: "work",
    before: "\
record User { string id; string name; string phone; number level }
record Admin { string id; string name; string? phone; string level; List<string> permissions }
record Guest { string id; string city; string phone; number level }
union Account = type User | type Admin
union Visitor = type User | type Admin | type Guest
union Actor = type Account | type Guest
union Plan = Free | Pro(number seats) | Team(number seats, string owner)
union Entry = type User | Invited(string name, string by) | Blocked(string by, string why)
union Price = type Money<Currency> | OnRequest
union Page<T> = Full(number total, List<T> items) | Partial(List<T> items) | Empty
record Post { string title; Visitor author }
function void greet(User user) { log.info(\"hello\", name: user.name) }
function void work(
  Visitor who, Visitor other, Visitor? maybe, Actor actor, Plan plan, Plan? choice, Entry entry, Price price,
  Page<User> page, Post post, Post? found, string? text, List<Visitor> everyone, List<string> words, boolean isOpen,
  WaitReason waiting, Pii<string>? secret, List<string>? tags, Map<string, string>? labels,
) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

/// Behind a row that leaves where the `text` is `null`.
const LENGTH: (&str, &[&str]) = (
    "number length = text.length",
    &["text: string", "text.length: number"],
);

/// `name` can't be read from the `value`, since a `none` may be left. `case` is one that has it.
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

fn guest_has_no_name(value: &str) -> Says {
    not_in_every_case("Visitor", "name", "Guest", (value, "User"))
}

/// Of a `string?` whose `length` is read.
fn may_be_null() -> Says {
    T014::NullableReceiver {
        inner: "string",
        name: "length",
    }
    .into()
}
