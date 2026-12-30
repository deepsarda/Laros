//! "A field that each of them has can be read" (rule 4): "behind a test, only the cases that are left count" (Types → A
//! field that every case has, rule 1), in the errors too.

use laros_diagnostics::messages::T014;

use super::VISITORS;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

#[test]
fn a_field_has_the_type_that_it_has_in_the_cases_left() {
    VISITORS.assert_types(&[
        // An `Admin` has a text there, and its phone may be missing.
        (
            "function number work(Visitor who) {\n  if (who is Admin) { return 0 }\n  return who.level\n}",
            &[
                "who: Visitor",
                "who is Admin: boolean",
                "0: number",
                "who: Visitor",
                "who.level: number",
            ],
        ),
        (
            "function string work(Visitor who) { return if (who is Admin) \"\" else who.phone }",
            &[
                "who: Visitor",
                "who is Admin: boolean",
                "\"\": string",
                "who: Visitor",
                "who.phone: string",
                "if (who is Admin) \"\" else who.phone: string",
            ],
        ),
        (
            "function string? work(Visitor who) { return if (who is Guest) null else who.phone }",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "null: string?",
                "who: Visitor",
                "who.phone: string?",
                "if (who is Guest) null else who.phone: string?",
            ],
        ),
        (
            "function List<User> work(Page<User> page) {\n  if (page is Empty) { return [] }\n  return page.items\n}",
            &[
                "page: Page<User>",
                "page is Empty: boolean",
                "[]: List<User>",
                "page: Page<User>",
                "page.items: List<User>",
            ],
        ),
        // It may still be missing, so it takes a `?.`.
        (
            "function string? work(Visitor? who) { return if (who is Guest) null else who?.name }",
            &[
                "who: Visitor?",
                "who is Guest: boolean",
                "null: string?",
                "who: Visitor?",
                "who?.name: string?",
                "if (who is Guest) null else who?.name: string?",
            ],
        ),
        (
            "function number? work(Visitor? who) { return if (who is Admin) null else who?.level }",
            &[
                "who: Visitor?",
                "who is Admin: boolean",
                "null: number?",
                "who: Visitor?",
                "who?.level: number?",
                "if (who is Admin) null else who?.level: number?",
            ],
        ),
        // A label stays.
        (
            "function Pii<string> work(Pii<Visitor> who) { return if (who is Guest) who.city else who.name }",
            &[
                "who: Pii<Visitor>",
                "who is Guest: boolean",
                "who: Pii<Guest>",
                "who.city: Pii<string>",
                "who: Pii<Visitor>",
                "who.name: Pii<string>",
                "if (who is Guest) who.city else who.name: Pii<string>",
            ],
        ),
    ]);
}

/// "Only a name or a field path narrows", and "a `?.` in the path makes no difference".
#[test]
fn a_test_of_a_field_rules_out_a_case_of_that_field() {
    VISITORS.assert_types(&[
        (
            "function string work(Post post) { return if (post.author is Guest) \"\" else post.author.name }",
            &[
                "post: Post",
                "post.author: Visitor",
                "post.author is Guest: boolean",
                "\"\": string",
                "post: Post",
                "post.author: Visitor",
                "post.author.name: string",
                "if (post.author is Guest) \"\" else post.author.name: string",
            ],
        ),
        (
            "function string? work(Post? post) { return if (post?.author is Guest) null else post?.author?.name }",
            &[
                "post: Post?",
                "post?.author: Visitor?",
                "post?.author is Guest: boolean",
                "null: string?",
                "post: Post?",
                "post?.author: Visitor?",
                "post?.author?.name: string?",
                "if (post?.author is Guest) null else post?.author?.name: string?",
            ],
        ),
    ]);
    VISITORS.assert_mistakes(vec![(
        "function string work(Post post, Post other) { return if (post.author is Guest) \"\" else «other.author.name» }",
        T014::FieldNotInEachCase {
            r#type: "Visitor",
            name: "name",
            none: "Guest",
            value: "other.author",
            case: "User",
        }
        .into(),
        "function string work(Post post, Post other) { return if (other.author is Guest) \"\" else other.author.name }",
    )]);
}

#[test]
fn a_method_of_the_union_rules_out_a_case_of_self() {
    let in_an_impl = InProject {
        before: "\
record User { string name }
record Admin { string name }
record Guest { string city }
union Visitor = type User | type Admin | type Guest
impl Visitor {",
        after: "}",
        ..VISITORS
    };
    in_an_impl.assert_types(&[(
        "function string work() { return if (self is Guest) self.city else self.name }",
        &[
            "self: Visitor",
            "self is Guest: boolean",
            "self: Guest",
            "self.city: string",
            "self: Visitor",
            "self.name: string",
            "if (self is Guest) self.city else self.name: string",
        ],
    )]);
}

pub(super) fn not_in_every_case(
    union: &str,
    name: &str,
    none: &str,
    (value, case): (&str, &str),
) -> Says {
    T014::FieldNotInEachCase {
        r#type: union,
        name,
        none,
        value,
        case,
    }
    .into()
}

#[test]
fn an_error_names_only_cases_that_are_left() {
    VISITORS.assert_mistakes(vec![
        (
            "function string work(Visitor who) {\n  if (who is User) { return who.name }\n  return «who.name»\n}",
            not_in_every_case("Visitor", "name", "Guest", ("who", "Admin")),
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return who.name\n}",
        ),
        (
            "function string work(Reader who) {\n  if (who is Guest) { return who.city }\n  return «who.name»\n}",
            not_in_every_case("Reader", "name", "Bot", ("who", "User")),
            "function string work(Reader who) {\n  if (who is Guest || who is Bot) { return \"\" }\n  return who.name\n}",
        ),
        (
            "function number work(Plan plan) {\n  if (plan is Pro) { return plan.seats }\n  return «plan.seats»\n}",
            not_in_every_case("Plan", "seats", "Free", ("plan", "Team")),
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return plan.seats\n}",
        ),
        // Inside the union in it, only an `Admin` is left.
        (
            "function string work(Actor who) {\n  if (who is User) { return who.name }\n  return «who.city»\n}",
            not_in_every_case("Actor", "city", "Admin", ("who", "Guest")),
            "function string work(Actor who) {\n  if (who is Account) { return who.name }\n  return who.city\n}",
        ),
        (
            "function number work(Visitor who) {\n  if (who is User) { return who.level }\n  return «who.level»\n}",
            T014::FieldOfTwoTypes {
                r#type: "Visitor",
                name: "level",
                first: "string",
                case: "Admin",
                second: "number",
                other: "Guest",
                value: "who",
            }
            .into(),
            "function number work(Visitor who) {\n  if (who is Admin) { return 0 }\n  return who.level\n}",
        ),
    ]);
}

#[test]
fn a_name_that_no_case_left_has_is_no_member() {
    VISITORS.assert_mistakes(vec![
        // Only a `Guest` has a city.
        (
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return «who.city»\n}",
            T014::NoSuchMember {
                ty: "Visitor",
                name: "city",
            }
            .into(),
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return who.name\n}",
        ),
        // The nearest name is one that can be read there.
        (
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return «who.nmae»\n}",
            T014::Near {
                ty: "Visitor",
                name: "nmae",
                near: "name",
            }
            .into(),
            "function string work(Visitor who) {\n  if (who is Guest) { return who.city }\n  return who.name\n}",
        ),
        (
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return «plan.seat»\n}",
            T014::Near {
                ty: "Plan",
                name: "seat",
                near: "seats",
            }
            .into(),
            "function number work(Plan plan) {\n  if (plan is Free) { return 0 }\n  return plan.seats\n}",
        ),
    ]);
}

/// "Behind a test, the cases that are left decide here as well" (Types → A field that every case has, rule 3).
#[test]
fn a_field_of_all_the_cases_left_is_set_and_any_other_is_not() {
    VISITORS.assert_right(&[
        "function void work(Visitor who) {\n  mut Visitor next = who\n  if (next is Guest) { return }\n  next.name = \"Asha\"\n}",
        "function void work(Plan plan) {\n  mut Plan next = plan\n  if (next is Free) { return }\n  next.seats += 1\n}",
    ]);
    VISITORS.assert_mistakes(vec![(
        "function void work(Visitor who) {\n  mut Visitor next = who\n  if (next is Guest) { return }\n  «next.level» = 3\n}",
        T014::FieldOfTwoTypes {
            r#type: "Visitor",
            name: "level",
            first: "number",
            case: "User",
            second: "string",
            other: "Admin",
            value: "next",
        }
        .into(),
        "function void work(Visitor who) {\n  mut Visitor next = who\n  if (next is Admin) { return }\n  next.level = 3\n}",
    )]);
}
