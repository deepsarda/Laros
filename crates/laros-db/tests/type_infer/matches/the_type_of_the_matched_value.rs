//! `User(u)` takes a case that holds a `User` out of a union. Where the value is a `User` itself, or a `User?`, there's no
//! such case: a name for it goes behind its type, `User u` (Language specification → Patterns → Pattern forms).

use laros_diagnostics::messages::T012;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const PEOPLE: InProject<'static> = InProject {
    path: "lib/people.lr",
    item: "work",
    before: "\
record User { string name; string id }
record Admin { string name }
record Guest { string city }
union Account = type User | type Admin
union Actor = type Account | type Guest",
    after: "",
    beside: &[],
    without_a_type: &[],
};

fn no_case(name: &str, example: &str) -> Says {
    T012::TypeOfTheValue { name, example }.into()
}

#[test]
fn a_value_that_is_no_case_has_its_name_behind_its_type() {
    PEOPLE.assert_mistakes(vec![
        (
            "function string work(User? user) { return match (user) { null => \"\"; «User(it)» => it.name } }",
            no_case("User", "User it"),
            "function string work(User? user) { return match (user) { null => \"\"; User it => it.name } }",
        ),
        (
            "function string work(User user) { return match (user) { «User(it)» => it.name } }",
            no_case("User", "User it"),
            "function string work(User user) { return match (user) { User it => it.name } }",
        ),
        // Its fields, as if it were a case that holds them.
        (
            "function string work(User? user) { return match (user) { null => \"\"; «User(name, id)» => name } }",
            no_case("User", "User value"),
            "function string work(User? user) { return match (user) { null => \"\"; User value => value.name } }",
        ),
        (
            "function string work(Account? who) { return match (who) { null => \"\"; «Account(it)» => it.name } }",
            no_case("Account", "Account it"),
            "function string work(Account? who) { return match (who) { null => \"\"; Account it => it.name } }",
        ),
        (
            "function string work(string? nick) { return match (nick) { null => \"\"; «string(it)» => it } }",
            no_case("string", "string it"),
            "function string work(string? nick) { return match (nick) { null => \"\"; string it => it } }",
        ),
        // The name alone stands there, and what goes in front of `it` is the whole type.
        (
            "function number work(List<string>? tags) { return match (tags) { null => 0; «List(it)» => it.length } }",
            no_case("List", "List<string> it"),
            "function number work(List<string>? tags) { return match (tags) { null => 0; List<string> it => it.length } }",
        ),
    ]);
}

/// Another type isn't the value's either way.
#[test]
fn a_type_that_the_value_never_has_isnt_told_to_lose_its_parentheses() {
    PEOPLE.assert_mistakes(vec![(
        "function string work(User? user) { return match (user) { null => \"\"; «Guest(it)» => it.city } }",
        T012::NotMember {
            target: "Guest",
            found: "User",
        }
        .into(),
        "function string work(User? user) { return match (user) { null => \"\"; User it => it.name } }",
    )]);
}

#[test]
fn a_member_of_a_union_is_named_in_parentheses_or_behind_its_type() {
    PEOPLE.assert_types(&[
        (
            "function string work(Account who) { return match (who) { User(u) => u.name; Admin a => a.name } }",
            &[
                "who: Account",
                "u: User",
                "u.name: string",
                "a: Admin",
                "a.name: string",
                "match (who) { User(u) => u.name; Admin a => a.name }: string",
            ],
        ),
        (
            "function string work(Actor who) { return match (who) { Account(it) => it.name; Guest(guest) => guest.city } }",
            &[
                "who: Actor",
                "it: Account",
                "it.name: string",
                "guest: Guest",
                "guest.city: string",
                "match (who) { Account(it) => it.name; Guest(guest) => guest.city }: string",
            ],
        ),
        (
            "function string work(User? user) { return match (user) { null => \"\"; User => \"a user\" } }",
            &[
                "user: User?",
                "\"\": string",
                "\"a user\": string",
                "match (user) { null => \"\"; User => \"a user\" }: string",
            ],
        ),
    ]);
}
