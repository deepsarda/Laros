//! "`next.name = "Asha"`, with a `mut Account next`, changes it in place" (Types → A field that every case has, rule
//! 3). What may be set, and by whom, is as for the field of a record.

use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T010, T014, T016, T027};

use super::without_a_test::fields;
use super::{IN_A_DRAWING, UNIONS, not_in_every_case};
use crate::rows_in_a_project::InProject;

#[test]
fn a_field_that_every_case_has_is_set_without_a_test() {
    UNIONS.assert_types(&[
        (
            "function Account work(Account who) {\n  mut Account next = who\n  next.name = \"Asha\"\n  return next\n}",
            &[
                "who: Account",
                "next: Account",
                "next.name: string",
                "\"Asha\": string",
                "next: Account",
            ],
        ),
        (
            "function void work(Question q) {\n  mut Question next = q\n  next.text = \"Why?\"\n}",
            &[
                "q: Question",
                "next: Question",
                "next.text: string",
                "\"Why?\": string",
            ],
        ),
        // It's set to a `string`, and read as a `string?`.
        (
            "function string? work(Account who, string phone) {\n  mut Account next = who\n  next.phone = phone\n  return next.phone\n}",
            &[
                "who: Account",
                "next: Account",
                "next.phone: string",
                "phone: string",
                "next: Account",
                "next.phone: string?",
            ],
        ),
    ]);
    UNIONS.assert_right(&[
        "function void work(Entry entry) {\n  mut Entry next = entry\n  next.name = \"Asha\"\n}",
        "function void work(Actor actor) {\n  mut Actor next = actor\n  next.id = \"a\"\n}",
        "function void work(Page<User> page) {\n  mut Page<User> next = page\n  next.items = []\n}",
        // A part of it, and a union that's a part itself.
        "function void work(Account who) {\n  mut Account next = who\n  next.tags[0] = \"new\"\n}",
        "function void work(Account who) {\n  mut Account next = who\n  next.tags.append(\"new\")\n}",
        "function void work(List<Account> all) {\n  mut List<Account> next = all\n  next[0].name = \"Asha\"\n}",
    ]);
}

/// "The new value has to fit the field in each case, so `null` goes only where each of them has the `?`."
#[test]
fn a_value_that_is_set_fits_the_field_in_each_case() {
    UNIONS.assert_right(&[
        "function void work(Entry entry) {\n  mut Entry next = entry\n  next.phone = null\n}",
        "function void work(Entry entry) {\n  mut Entry next = entry\n  if (next.phone != null) { next.phone = null }\n}",
    ]);
    UNIONS.assert_mistakes(vec![
        (
            "function void work(Account who, string? phone) {\n  mut Account next = who\n  next.phone = «phone»\n}",
            T010::MaybeNull { found: "string?" }.into(),
            "function void work(Account who, string? phone) {\n  mut Account next = who\n  next.phone = phone ?? \"none\"\n}",
        ),
        (
            "function void work(Account who) {\n  mut Account next = who\n  next.phone = «null»\n}",
            T010::NullNotTaken { expected: "string" }.into(),
            "function void work(Account who) {\n  mut Account next = who\n  if (next is User) { next.phone = null }\n}",
        ),
        (
            "function void work(Account who) {\n  mut Account next = who\n  next.name = «5»\n}",
            T010::NumberForText {}.into(),
            "function void work(Account who) {\n  mut Account next = who\n  next.name = \"5\"\n}",
        ),
    ]);
}

#[test]
fn a_field_that_cannot_be_read_without_a_test_is_not_set_without_one() {
    UNIONS.assert_mistakes(vec![
        (
            "function void work(Visitor who) {\n  mut Visitor next = who\n  «next.name» = \"Asha\"\n}",
            not_in_every_case("Visitor", "name", "Guest", ("next", "User")),
            "function void work(Visitor who) {\n  mut Visitor next = who\n  if (next is Admin) { next.name = \"Asha\" }\n}",
        ),
        (
            "function void work(Account who) {\n  mut Account next = who\n  «next.level» = 3\n}",
            T014::FieldOfTwoTypes {
                r#type: "Account",
                name: "level",
                first: "number",
                case: "User",
                second: "string",
                other: "Admin",
                value: "next",
            }
            .into(),
            "function void work(Account who) {\n  mut Account next = who\n  if (next is User) { next.level = 3 }\n}",
        ),
    ]);
}

/// "Assigning a part ends only the narrowing of that part" (Expressions → is), so what a test found out about the value
/// itself or another field still counts.
#[test]
fn a_test_counts_after_another_field_is_set() {
    UNIONS.assert_right(&[
        "function Visitor work(Visitor who) {\n  mut Visitor next = who\n  if (next is Guest) { return next }\n  next.name = \"Asha\"\n  next.name = next.name.trim()\n  return next\n}",
        "function string work(Account who) {\n  mut Account next = who\n  if (next.phone == null) { return \"\" }\n  next.name = \"Asha\"\n  return next.phone\n}",
    ]);
    UNIONS.assert_mistakes(vec![(
        "function string work(Entry entry, string? phone) {\n  mut Entry next = entry\n  if (next.phone == null) { return \"\" }\n  next.phone = phone\n  return «next.phone»\n}",
        T010::MaybeNull { found: "string?" }.into(),
        "function string work(Entry entry, string? phone) {\n  mut Entry next = entry\n  if (next.phone == null) { return \"\" }\n  return next.phone\n}",
    )]);
}

#[test]
fn only_the_owner_of_a_mut_sets_a_field_of_it() {
    UNIONS.assert_mistakes(vec![(
        "function void work(Account who) { «who.name» = \"Asha\" }",
        T016::NotMutable { name: "who" }.into(),
        "function void work(Account who) {\n  mut Account next = who\n  next.name = \"Asha\"\n}",
    )]);
}

/// "Setting a field of a package's object … sets the library's own field, in place" (Handles).
#[test]
fn a_field_that_every_object_of_a_package_has_is_set_in_place() {
    IN_A_DRAWING.assert_types(&[
        (
            "function void work(Mark mark, Style style) { mark.style = style }",
            &["mark: Bar | Line", "mark.style: Style", "style: Style"],
        ),
        (
            "function void work(Mark mark) { mark.style.color = \"red\" }",
            &[
                "mark: Bar | Line",
                "mark.style: Style",
                "mark.style.color: string",
                "\"red\": string",
            ],
        ),
    ]);
    IN_A_DRAWING.assert_mistakes(vec![(
        "function void work(Mark mark) { «mark.width» = 2 }",
        not_in_every_case("Bar | Line", "width", "Line", ("mark", "Bar")),
        "function void work(Mark mark) { if (mark is Bar) { mark.width = 2 } }",
    )]);
}

/// "`field` assigns its target whenever the input changes" (Markup → field, rule 1).
#[test]
fn a_component_sets_such_a_field_of_its_state_and_so_does_a_control() {
    let in_a_component = InProject {
        path: "ui/card.component.lr",
        item: "Card",
        before: "\
record User { string name; string? nick; number? age }
record Admin { string name; string nick; number age }
union Account = type User | type Admin
component Card(Account who, List<Account> all) {
  mut Account next = who",
        after: "}\n",
        ..UNIONS
    };
    in_a_component.assert_right(&[
        "<p title=@{next.name}>@{who.name}</p>",
        "<ul>@for (Account a of all; key a.name) { <li>@{a.name}</li> }</ul>",
        "<label>Name <input field=@{next.name} /></label>",
        // Only one of them has the type that the control needs.
        "if (next is Admin) { <label>Nickname <input field=@{next.nick} /></label> }",
        "if (next is User) { <label>Age <input type=\"number\" field=@{next.age} /></label> }",
        "<button on:click=@{() => next.name = \"Asha\"}>Rename</button>",
    ]);
    in_a_component.assert_mistakes(vec![
        (
            "<label>Name <input field=@{«who.name»} /></label>",
            T016::Prop {
                name: "who",
                component: "Card",
            }
            .into(),
            "<label>Name <input field=@{next.name} /></label>",
        ),
        // A control shows the value and sets it. The one of a `User` may be `null`, and that of an `Admin` may not.
        (
            "<label>Nickname <input field=@{«next.nick»} /></label>",
            T027::OtherType {
                control: "<input>",
                expected: "string",
                found: "string?",
            }
            .into(),
            "<label>Name <input field=@{next.name} /></label>",
        ),
        (
            "<label>Age <input type=\"number\" field=@{«next.age»} /></label>",
            T027::OtherType {
                control: "<input type=\"number\">",
                expected: "number?",
                found: "number",
            }
            .into(),
            "if (next is User) { <label>Age <input type=\"number\" field=@{next.age} /></label> }",
        ),
    ]);
}

#[test]
fn a_field_that_is_set_is_kept_as_one_that_is_read() {
    UNIONS.assert_kept(
        BodyPart::Block,
        fields,
        &[
            (
                "function void work(Account who, Question q, Actor actor) {\n  mut Account a = who\n  «a.name» = \"Asha\"\n  mut Question b = q\n  «b.text» = \"Why?\"\n  mut Actor c = actor\n  «c.id» = \"a\"\n}",
                &[
                    "name of every Account, in its value",
                    "text of every Question, in the case",
                    "id of every Actor, by the tag",
                ],
            ),
        ],
    );
}
