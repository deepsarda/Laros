//! "`who.with(name: "Asha")` gives an `Account` that's the same case with another `name`" (Types → A field that every
//! case has, rule 3): for each union that such a field can be read of, with the same words where it can't.

use laros_db::LarosDb;
use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T010, T014, T015};
use laros_hir::ExprId;
use laros_types::{BodyTypes, MemberRef};

use super::{IN_A_DRAWING, UNIONS, not_in_every_case, says_where};
use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

#[test]
fn a_union_is_copied_with_other_values_of_the_fields_that_every_case_has() {
    UNIONS.assert_types(&[
        // All cases are types, all are new ones, and one of each.
        (
            "function Account work(Account who) { return who.with(name: \"Asha\") }",
            &[
                "who: Account",
                "\"Asha\": string",
                "who.with(name: \"Asha\"): Account",
            ],
        ),
        (
            "function Question work(Question q) { return q.with(text: \"Why?\") }",
            &[
                "q: Question",
                "\"Why?\": string",
                "q.with(text: \"Why?\"): Question",
            ],
        ),
        (
            "function Entry work(Entry entry) { return entry.with(name: \"Asha\") }",
            &[
                "entry: Entry",
                "\"Asha\": string",
                "entry.with(name: \"Asha\"): Entry",
            ],
        ),
        // A member that's a union itself has what each of its own cases has.
        (
            "function Actor work(Actor actor) { return actor.with(id: \"a\") }",
            &["actor: Actor", "\"a\": string", "actor.with(id: \"a\"): Actor"],
        ),
        (
            "function Account work(Account who) { return who.with(name: \"Asha\", tags: []) }",
            &[
                "who: Account",
                "\"Asha\": string",
                "[]: List<string>",
                "who.with(name: \"Asha\", tags: []): Account",
            ],
        ),
        // Each may be left out, as in the `.with(…)` of a record.
        (
            "function Account work(Account who) { return who.with() }",
            &["who: Account", "who.with(): Account"],
        ),
        (
            "function List<Account> work(List<Account> all) { return all.map((Account a) => a.with(name: \"Asha\")) }",
            &[
                "all: List<Account>",
                "a: Account",
                "\"Asha\": string",
                "a.with(name: \"Asha\"): Account",
                "(Account a) => a.with(name: \"Asha\"): (Account) => Account",
                "all.map((Account a) => a.with(name: \"Asha\")): List<Account>",
            ],
        ),
        (
            "function Page<User> work(Page<User> page) { return page.with(items: []) }",
            &[
                "page: Page<User>",
                "[]: List<User>",
                "page.with(items: []): Page<User>",
            ],
        ),
        // One `?` for the whole.
        (
            "function Account? work(Account? who) { return who?.with(name: \"Asha\") }",
            &[
                "who: Account?",
                "\"Asha\": string",
                "who?.with(name: \"Asha\"): Account?",
            ],
        ),
    ]);
}

/// "Behind a test, the cases that are left decide here as well", and one of a new case "gives a value of the same
/// union".
#[test]
fn behind_a_test_it_takes_the_fields_of_the_cases_left() {
    UNIONS.assert_types(&[
        (
            "function Order work(Order order) { return if (order is Paid) order.with(sum: 2) else order }",
            &[
                "order: Order",
                "order is Paid: boolean",
                "order: Order",
                "2: number",
                "order.with(sum: 2): Order",
                "order: Order",
                "if (order is Paid) order.with(sum: 2) else order: Order",
            ],
        ),
        // A type case is its record there.
        (
            "function Admin? work(Account who) { return if (who is Admin) who.with(permissions: []) else null }",
            &[
                "who: Account",
                "who is Admin: boolean",
                "who: Admin",
                "[]: List<string>",
                "who.with(permissions: []): Admin",
                "null: Admin?",
                "if (who is Admin) who.with(permissions: []) else null: Admin?",
            ],
        ),
        // Two cases are left, and only those need the field.
        (
            "function Visitor work(Visitor who) {\n  if (who is Guest) { return who }\n  return who.with(name: \"Asha\")\n}",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "who: Guest",
                "who: Visitor",
                "\"Asha\": string",
                "who.with(name: \"Asha\"): Visitor",
            ],
        ),
        (
            "function Seat work(Seat seat) {\n  if (seat is Nobody) { return seat }\n  return seat.with(id: \"a\")\n}",
            &[
                "seat: Seat",
                "seat is Nobody: boolean",
                "seat: Seat",
                "seat: Seat",
                "\"a\": string",
                "seat.with(id: \"a\"): Seat",
            ],
        ),
        // One is left, by its own type.
        (
            "function User? work(Visitor who) {\n  if (who is Guest || who is Admin) { return null }\n  return who.with(level: 2)\n}",
            &[
                "who: Visitor",
                "who is Guest: boolean",
                "who: Visitor",
                "who is Admin: boolean",
                "who is Guest || who is Admin: boolean",
                "null: User?",
                "who: User",
                "2: number",
                "who.with(level: 2): User",
            ],
        ),
    ]);
}

/// `who.with` alone is the function, for a record as for a union. Each field that it takes may be left out, so its type
/// is that of a function without parameters, as for `u.shortened` with its option.
#[test]
fn a_copy_is_made_by_a_call() {
    UNIONS.assert_mistakes(vec![
        (
            "function User work(User user) { return «user.with» }",
            T010::NotCalled { value: "user.with" }.into(),
            "function User work(User user) { return user.with(name: \"Asha\") }",
        ),
        (
            "function Account work(Account who) { return «who.with» }",
            T010::NotCalled { value: "who.with" }.into(),
            "function Account work(Account who) { return who.with(name: \"Asha\") }",
        ),
        (
            "function string work(User user) { return \"@{«user.with.name»}\" }",
            T014::NoSuchMember {
                ty: "() => User",
                name: "name",
            }
            .into(),
            "function string work(User user) { return \"@{user.with(name: \"Asha\").name}\" }",
        ),
        (
            "function List<User> work(User user) { return [user].map(«user.with») }",
            does_not_fit("() => User", "(User) => User").into(),
            "function List<User> work(User user) { return [user].map((User one) => one.with(name: \"Asha\")) }",
        ),
    ]);
    // "Functions are values."
    UNIONS.assert_types(&[(
        "function (() => User) work(User user) { return user.with }",
        &["user: User", "user.with: () => User"],
    )]);
}

/// "The new value has to fit the field in each case, so `null` goes only where each of them has the `?`."
#[test]
fn a_new_value_fits_the_field_in_each_case() {
    UNIONS.assert_right(&[
        // The phone of an `Admin` can't be missing, and that of nobody in an `Entry` has to be there.
        "function Account work(Account who, string phone) { return who.with(phone: phone) }",
        "function Entry work(Entry entry, string? phone) { return entry.with(phone: phone) }",
        "function Entry work(Entry entry) { return entry.with(phone: null) }",
        "function Account work(Account who, Pii<string> email) { return who.with(email: email) }",
    ]);
    UNIONS.assert_mistakes(vec![
        (
            "function Account work(Account who, string? phone) { return who.with(phone: «phone») }",
            T010::MaybeNull { found: "string?" }.into(),
            "function Account work(Account who, string? phone) { return who.with(phone: phone ?? \"none\") }",
        ),
        (
            "function Account work(Account who) { return who.with(phone: «null») }",
            T010::NullNotTaken { expected: "string" }.into(),
            "function Account work(Account who) { return if (who is User) who.with(phone: null) else who }",
        ),
        // The other way around, with the `?` in the last case.
        (
            "union Turned = type Admin | type User\nfunction Turned work(Turned who) { return who.with(phone: «null») }",
            T010::NullNotTaken { expected: "string" }.into(),
            "union Turned = type Admin | type User\nfunction Turned work(Turned who) { return if (who is User) who.with(phone: null) else who }",
        ),
        (
            "function Account work(Account who) { return who.with(name: «5») }",
            T010::NumberForText {}.into(),
            "function Account work(Account who) { return who.with(name: \"5\") }",
        ),
        // A number for a `User`, and a text for an `Admin`.
        (
            "function Account work(Account who) { return who.with(«level»: 3) }",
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
            "function Account work(Account who) { return if (who is User) who.with(level: 3) else who.with(level: \"3\") }",
        ),
    ]);
}

#[test]
fn a_field_that_a_case_lacks_needs_a_test_first() {
    UNIONS.assert_mistakes(vec![
        (
            "function Visitor work(Visitor who) { return who.with(«name»: \"Asha\") }",
            not_in_every_case("Visitor", "name", "Guest", ("who", "User")),
            "function Visitor work(Visitor who) { return if (who is Guest) who.with(nickname: \"Asha\") else who.with(name: \"Asha\") }",
        ),
        (
            "function Order work(Order order) { return order.with(«sum»: 2) }",
            not_in_every_case("Order", "sum", "Open", ("order", "Paid")),
            "function Order work(Order order) { return if (order is Paid) order.with(sum: 2) else order }",
        ),
        // A case that holds nothing.
        (
            "function Seat work(Seat seat) { return seat.with(«id»: \"a\") }",
            not_in_every_case("Seat", "id", "Nobody", ("seat", "Mine")),
            "function Seat work(Seat seat) { return if (seat is Nobody) seat else seat.with(id: \"a\") }",
        ),
        // The other argument is right.
        (
            "function Visitor work(Visitor who) { return who.with(id: \"a\", «name»: \"Asha\") }",
            not_in_every_case("Visitor", "name", "Guest", ("who", "User")),
            "function Visitor work(Visitor who) { return who.with(id: \"a\") }",
        ),
    ]);
}

#[test]
fn an_argument_is_written_with_the_name_of_a_field_that_there_is() {
    UNIONS.assert_mistakes(vec![
        (
            "function Account work(Account who) { return who.with(«nmae»: \"Asha\") }",
            T015::NearField {
                record: "Account",
                field: "nmae",
                near: "name",
            }
            .into(),
            "function Account work(Account who) { return who.with(name: \"Asha\") }",
        ),
        // It names what every case has, so no `level` and no `permissions`.
        (
            "function Account work(Account who) { return who.with(«colour»: \"red\") }",
            T015::UnknownField {
                record: "Account",
                field: "colour",
                fields: "`id`, `name`, `phone`, `email` and `tags`",
            }
            .into(),
            "function Account work(Account who) { return who.with(name: \"red\") }",
        ),
        (
            "function Question work(Question q) { return q.with(«\"Why?\"») }",
            T015::OptionByPosition {
                name: "text",
                callee: "with",
            }
            .into(),
            "function Question work(Question q) { return q.with(text: \"Why?\") }",
        ),
        (
            "function Account work(Account? who) { return «who.with»(name: \"Asha\") }",
            T014::NullableReceiver {
                inner: "Account",
                name: "with",
            }
            .into(),
            "function Account? work(Account? who) { return who?.with(name: \"Asha\") }",
        ),
    ]);
}

/// "A label sticks through everything" (Types → Labels, rule 1).
#[test]
fn a_copy_of_personal_data_has_its_label() {
    UNIONS.assert_types(&[
        (
            "function Pii<Account> work(Pii<Account> who) { return who.with(name: \"Asha\") }",
            &[
                "who: Pii<Account>",
                "\"Asha\": string",
                "who.with(name: \"Asha\"): Pii<Account>",
            ],
        ),
        (
            "function Pii<Question> work(Pii<Question> q) { return q.with(text: \"Why?\") }",
            &[
                "q: Pii<Question>",
                "\"Why?\": string",
                "q.with(text: \"Why?\"): Pii<Question>",
            ],
        ),
    ]);
    UNIONS.assert_mistakes(vec![(
        "function Account work(Pii<Account> who) { return «who.with(name: \"Asha\")» }",
        T010::LabelNeedsReveal { inner: "Account" }.into(),
        "function Pii<Account> work(Pii<Account> who) { return who.with(name: \"Asha\") }",
    )]);
}

#[test]
fn a_method_of_the_union_copies_self() {
    let in_an_impl = InProject {
        before: "\
union Question = Choice(string text, List<string> options) | YesNo(string text)
impl Question {",
        after: "}",
        ..UNIONS
    };
    in_an_impl.assert_types(&[(
        "function Question work(string text) { return self.with(text: text) }",
        &[
            "self: Question",
            "text: string",
            "self.with(text: text): Question",
        ],
    )]);
}

/// "A method of the union with the same name wins."
#[test]
fn a_method_called_with_wins() {
    let with_a_method = InProject {
        before: "\
record User { string name }
record Admin { string name }
union Account = type User | type Admin
impl Account { function string with(string greeting) { return \"@{greeting} @{self.name}\" } }",
        ..UNIONS
    };
    with_a_method.assert_types(&[(
        "function string work(Account who) { return who.with(\"Hi\") }",
        &["who: Account", "\"Hi\": string", "who.with(\"Hi\"): string"],
    )]);
    // Without that method, the arguments are fields.
    UNIONS.assert_mistakes(vec![(
        "function Question work(Question q) { return q.with(«greeting»: \"Hi\") }",
        T015::UnknownField {
            record: "Question",
            field: "greeting",
            fields: "`text`",
        }
        .into(),
        "function Question work(Question q) { return q.with(text: \"Hi\") }",
    )]);
}

/// Only a record has a `.with(…)` (API reference → 1.7), and an object of a package is none.
#[test]
fn a_union_with_an_object_of_a_package_has_no_with() {
    IN_A_DRAWING.assert_mistakes(vec![
        (
            "function Mark work(Mark mark, Style style) { return «mark.with»(style: style) }",
            T014::NoSuchMember {
                ty: "Bar | Line",
                name: "with",
            }
            .into(),
            "function Mark work(Mark mark, Style style) {\n  mark.style = style\n  return mark\n}",
        ),
        // A record beside it has one.
        (
            "function Shape work(Shape shape, Style style) { return «shape.with»(style: style) }",
            not_in_every_case("Shape", "with", "Bar", ("shape", "Box")),
            "function Shape work(Shape shape, Style style) { return if (shape is Box) shape.with(style: style) else shape }",
        ),
    ]);
}

/// What each `.with` copies, for the code that's made from it.
fn copies(_: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let copies = types.members.iter().map(|(id, member)| {
        let says = if let MemberRef::WithOfEveryCase { union_def, stands } = member {
            format!("every {}, {}", union_def.name(), says_where(*stands))
        } else if let MemberRef::RecordWith { owner } = member {
            format!("the record {}", owner.name())
        } else {
            panic!("no copy: {member:?}")
        };
        (*id, says)
    });
    copies.collect()
}

#[test]
fn a_copy_is_kept_with_the_union_or_with_the_record_that_a_test_found() {
    UNIONS.assert_kept(
        BodyPart::Block,
        copies,
        &[
            (
                "function Account work(Account who) { return «who.with»(name: \"Asha\") }",
                &["every Account, in its value"],
            ),
            (
                "function Question work(Question q) { return «q.with»(text: \"Why?\") }",
                &["every Question, in the case"],
            ),
            (
                "function Entry work(Entry entry) { return «entry.with»(name: \"Asha\") }",
                &["every Entry, by the tag"],
            ),
            (
                "function Actor work(Actor actor) { return «actor.with»(id: \"a\") }",
                &["every Actor, by the tag"],
            ),
            // Behind a test.
            (
                "function Account work(Account who) { return if (who is Admin) «who.with»(name: \"Asha\") else who }",
                &["the record Admin"],
            ),
            (
                "function Order work(Order order) { return if (order is Paid) «order.with»(sum: 2) else order }",
                &["every Order, in the case"],
            ),
        ],
    );
}
