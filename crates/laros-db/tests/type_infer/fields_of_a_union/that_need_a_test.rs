//! What needs a test first: a field that a case lacks or that has two types, and a method.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T014, T034};

use super::{UNIONS, not_in_every_case};
use crate::programs::Says;
use crate::rows_in_a_project::assert_files;

/// The error at anything else behind a dot, which isn't a field.
fn needs_a_test(r#type: &str, name: &str) -> Says {
    T014::FieldNotOnUnion { r#type, name }.into()
}

#[test]
fn a_field_with_more_than_one_type_needs_a_test() {
    UNIONS.assert_mistakes(vec![(
        "function string work(Account who) { return \"Level @{«who.level»}\" }",
        T014::FieldOfTwoTypes {
            r#type: "Account",
            name: "level",
            first: "number",
            case: "User",
            second: "string",
            other: "Admin",
            value: "who",
        }
        .into(),
        "function string work(Account who) { return if (who is User) \"Level @{who.level}\" else who.level }",
    )]);
}

#[test]
fn a_field_that_a_case_lacks_needs_a_test() {
    UNIONS.assert_mistakes(vec![
        (
            "function number work(Account who) { return «who.permissions».length }",
            not_in_every_case("Account", "permissions", "User", ("who", "Admin")),
            "function number work(Account who) { return if (who is Admin) who.permissions.length else 0 }",
        ),
        (
            "function string work(Visitor who) { return «who.name» }",
            not_in_every_case("Visitor", "name", "Guest", ("who", "User")),
            "function string work(Visitor who) { return match (who) { User u => u.name; Admin a => a.name; Guest g => g.nickname } }",
        ),
        // Two cases lack it, and the first one is named.
        (
            "function string work(Visitor who) { return «who.nickname» }",
            not_in_every_case("Visitor", "nickname", "User", ("who", "Guest")),
            "function string work(Visitor who) { return if (who is Guest) who.nickname else who.id }",
        ),
        (
            "function string work(Entry entry) { return «entry.by» }",
            not_in_every_case("Entry", "by", "User", ("entry", "Invited")),
            "function string work(Entry entry) { return if (entry is Invited) entry.by else \"\" }",
        ),
        (
            "function string work(Actor actor) { return «actor.name» }",
            not_in_every_case("Actor", "name", "Guest", ("actor", "User")),
            "function string work(Actor actor) { return if (actor is Guest) actor.nickname else actor.id }",
        ),
        // A type parameter and a list have no fields at all.
        (
            "function string work<T>(Found<T> found) { return «found.id» }",
            not_in_every_case("Found<T>", "id", "T", ("found", "Guest")),
            "function string work(Found<User> found) { return found.id }",
        ),
        (
            "function string work(Column column) { return «column.title» }",
            not_in_every_case("Column", "title", "List<string>", ("column", "Titled")),
            "function string work(Column column) { return if (column is Titled) column.title else \"\" }",
        ),
        // A case that holds nothing.
        (
            "function string work(Seat seat) { return «seat.id» }",
            not_in_every_case("Seat", "id", "Nobody", ("seat", "Mine")),
            "function string work(Seat seat) { return match (seat) { Mine(id) | Yours(id) => id; Nobody => \"\" } }",
        ),
        // Two cases are left, and only those are named.
        (
            "function string work(Visitor who) {\n  if (who is User) { return who.name }\n  return «who.name»\n}",
            not_in_every_case("Visitor", "name", "Guest", ("who", "Admin")),
            "function string work(Visitor who) {\n  if (who is User) { return who.name }\n  return who.id\n}",
        ),
    ]);
}

#[test]
fn a_name_that_no_case_has_is_no_member() {
    UNIONS.assert_mistakes(vec![
        (
            "function string work(Account who) { return «who.nmae» }",
            T014::Near {
                ty: "Account",
                name: "nmae",
                near: "name",
            }
            .into(),
            "function string work(Account who) { return who.name }",
        ),
        (
            "function string work(Account who) { return «who.colour» }",
            T014::NoSuchMember {
                ty: "Account",
                name: "colour",
            }
            .into(),
            "function string work(Account who) { return who.id }",
        ),
    ]);
}

/// "A method isn't called this way either." The same goes for what a list or a newtype has.
#[test]
fn a_method_or_a_fact_that_each_member_has_needs_a_test() {
    UNIONS.assert_mistakes(vec![
        (
            "function string work(Account who) { return «who.label»() }",
            needs_a_test("Account", "label"),
            "function string work(Account who) { return match (who) { User u => u.label(); Admin a => a.label() } }",
        ),
        // A method of one member, and a field of the other.
        (
            "function string work(Owner owner) { return «owner.label» }",
            needs_a_test("Owner", "label"),
            "function string work(Owner owner) { return if (owner is Team) owner.label else owner.label() }",
        ),
        (
            "function number work(Lines lines) { return «lines.length» }",
            needs_a_test("Lines", "length"),
            "function number work(Lines lines) { return match (lines) { List<string> words => words.length; List<number> numbers => numbers.length } }",
        ),
    ]);
}

#[test]
fn behind_a_test_a_field_of_the_other_case_is_not_there() {
    let not_in = |ty, name| -> Says { T014::NoSuchMember { ty, name }.into() };
    UNIONS.assert_mistakes(vec![
        (
            "function string work(Order order) { return if (order is Paid) «order.why» else \"\" }",
            not_in("Paid", "why"),
            "function string work(Order order) { return if (order is Paid) order.id else order.why }",
        ),
        (
            "function number work(Order order) {\n  if (order is Paid) { return 0 }\n  return «order.sum»\n}",
            not_in("Open", "sum"),
            "function number work(Order order) {\n  if (order is Paid) { return order.sum }\n  return order.id.length\n}",
        ),
        (
            "function number work(Account who) { return if (who is User) «who.permissions».length else 0 }",
            not_in("User", "permissions"),
            "function number work(Account who) { return if (who is Admin) who.permissions.length else who.level }",
        ),
    ]);
}

/// "Unresolved names and invalid types become `Unknown`", so nobody knows what that case has.
#[test]
fn nothing_more_is_said_about_a_union_with_a_misspelled_type_in_it() {
    let a_case = "\
record User { string name; string id }
record Admin { string name; string role }
union Account = type User | type «Admn»
function string name(Account who) { return who.name }
function string role(Account who) { return who.role }
function string setName(Account who) {
  mut Account own = who
  own.name = \"Asha\"
  return own.name
}
";
    let a_field = "\
record Post { string title }
record Draft { «strng» title }
union Page = type Post | type Draft
function string title(Page page) { return page.title }
";
    let near = |name, near| -> Message { F034::Near { name, near }.into() };
    assert_files(
        &[],
        vec![
            ("lib/a.lr", a_case, vec![near("Admn", "Admin")]),
            ("lib/a.lr", a_field, vec![near("strng", "string")]),
        ],
    );
}

/// Each of the two would be in the other one without end. "No value may fit two members", so both are refused.
#[test]
fn a_field_of_two_unions_that_hold_each_other_is_looked_up_once_in_each() {
    let file = "\
record User { string name; string id }
record Guest { string name }
union Account = type User | type «Visitor»
union Visitor = type Guest | type «Account»
function string name(Account who) { return who.name }
function string id(Visitor who) { return «who.id» }
";
    let fits_both = |ty, union, [first, second]: [&str; 2]| -> Message {
        T034::FitsBoth {
            ty,
            union,
            first,
            second,
        }
        .into()
    };
    let no_id = T014::FieldNotInEachCase {
        r#type: "Visitor",
        name: "id",
        none: "Guest",
        value: "who",
        case: "User",
    };
    let says = vec![
        fits_both("User", "Account", ["User", "Visitor"]),
        fits_both("Guest", "Visitor", ["Guest", "Account"]),
        no_id.into(),
    ];
    assert_files(&[], vec![("lib/a.lr", file, says)]);
}

/// "The result carries the label" (Types → Labels, rule 1): a member `type Pii<User>` has it on each of its fields.
#[test]
fn a_field_of_a_labeled_member_has_its_label() {
    UNIONS.assert_mistakes(vec![(
        "union Contact = type Pii<User> | type Team | Nobody(string id)
function string work(Contact contact) { return «contact.id» }",
        T014::FieldOfTwoTypes {
            r#type: "Contact",
            name: "id",
            first: "Pii<string>",
            case: "Pii<User>",
            second: "string",
            other: "Team",
            value: "contact",
        }
        .into(),
        "union Contact = type Pii<User> | type Team | Nobody(string id)
function Pii<string> work(Contact contact) { return if (contact is Pii<User>) contact.id else contact.id }",
    )]);
    UNIONS.assert_types(&[(
        "union Contact = type Pii<User> | type Pii<Admin>
function Pii<string> work(Contact contact) { return contact.id }",
        &["contact: Contact", "contact.id: Pii<string>"],
    )]);
}
