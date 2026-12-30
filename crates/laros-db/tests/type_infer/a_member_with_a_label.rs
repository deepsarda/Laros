//! A union with a `type Pii<User>` in it. "A name that a pattern binds, or that a test narrows, keeps the label"
//! (Language specification → Types → Labels, rule 6), and `is User` is as right as `is Pii<User>`. So whichever way finds
//! the user, what's read of it is personal data, and it goes nowhere as a plain value.

use laros_diagnostics::messages::{T010, T012};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const CONTACTS: InProject<'static> = InProject {
    path: "lib/contacts.lr",
    item: "work",
    before: "\
record User { string id; string name }
record Admin { string id; string name }
record Team { string id; string name }
record Guest { string host }
union Contact = type Pii<User> | type Team
union Person = type Pii<User> | type Pii<Admin> | type Team
union Anyone = type Contact | type Guest
function void greet(string name) { log.info(\"hello\", name: name) }",
    after: "",
    beside: &[],
    without_a_type: &["log"],
};

/// Each is a way to the `§`, where `c` is a user.
const WAYS_TO_THE_USER: &[&str] = &[
    "function void work(Contact c) { if (c is User) { § } }",
    "function void work(Contact c) { if (c is Pii<User>) { § } }",
    "function void work(Contact? c) { if (c is User) { § } }",
    "function void work(Anyone c) { if (c is User) { § } }",
    // The other cases are gone.
    "function void work(Contact c) {\n  if (c is Team) { return }\n  §\n}",
    "function void work(Contact c) {\n  if (!(c is User)) { return }\n  §\n}",
    "function void work(Anyone c) {\n  if (c is Team || c is Guest) { return }\n  §\n}",
    "function void work(Contact c) { match (c) { User => { § }; Team => {} } }",
    "function void work(Anyone c) { match (c) { User => { § }; Team | Guest => {} } }",
    // A name of its own.
    "function void work(Contact who) { match (who) { User c => { § }; Team => {} } }",
    "function void work(Contact who) { match (who) { User(c) => { § }; Team => {} } }",
    "function void work(Contact who) { match (who) { Pii<User> c => { § }; Team => {} } }",
    "function void work(Contact? who) { match (who) { User c => { § }; Team => {}; null => {} } }",
    "function void work(Anyone who) { match (who) { User c => { § }; Team => {}; Guest => {} } }",
];

/// A label comes off only with `reveal`.
fn labeled(inner: &str) -> Says {
    T010::LabelNeedsReveal { inner }.into()
}

#[test]
fn a_user_found_in_the_union_is_personal_data_on_each_way_to_it() {
    let rows: Vec<String> = WAYS_TO_THE_USER
        .iter()
        .flat_map(|way| {
            [
                "Pii<User> user = c",
                "Pii<string> id = c.id",
                "log.info(\"found\", id: c.id)",
                "greet(c.name.reveal(\"greeted by name\"))",
            ]
            .map(|code| way.replace('§', code))
        })
        .collect();
    CONTACTS.assert_right(&rows.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn a_user_found_in_the_union_goes_nowhere_as_a_plain_value() {
    let uses = [
        ("User user = «c»", "User", "Pii<User> user = c"),
        ("string id = «c.id»", "string", "Pii<string> id = c.id"),
        (
            "greet(«c.name»)",
            "string",
            "greet(c.name.reveal(\"greeted by name\"))",
        ),
        (
            "string line = «\"Hi @{c.name}\"»",
            "string",
            "Pii<string> line = \"Hi @{c.name}\"",
        ),
    ];
    let rows: Vec<(String, &str, String)> = WAYS_TO_THE_USER
        .iter()
        .flat_map(|way| {
            uses.map(|(wrong, inner, right)| {
                (way.replace('§', wrong), inner, way.replace('§', right))
            })
        })
        .collect();
    let rows = rows
        .iter()
        .map(|(wrong, inner, right)| (wrong.as_str(), labeled(inner), right.as_str()));
    CONTACTS.assert_mistakes(rows.collect());
}

/// A log prints `[pii]` for what has the label in its type, so the type of each argument decides what it shows.
#[test]
fn a_log_line_gets_the_label_with_the_value() {
    CONTACTS.assert_types(&[
        (
            "function void work(Contact c) { if (c is User) { log.info(\"found\", id: c.id, user: c) } }",
            &[
                "c: Contact",
                "c is User: boolean",
                "\"found\": string",
                "c: Pii<User>",
                "c.id: Pii<string>",
                "c: Pii<User>",
                "log.info(\"found\", id: c.id, user: c): void",
            ],
        ),
        (
            "function void work(Contact c) { match (c) { User u => { log.info(\"found\", id: u.id, user: u) }; Team => {} } }",
            &[
                "c: Contact",
                "\"found\": string",
                "u: Pii<User>",
                "u.id: Pii<string>",
                "u: Pii<User>",
                "log.info(\"found\", id: u.id, user: u): void",
                "{}: void",
                "match (c) { User u => { log.info(\"found\", id: u.id, user: u) }; Team => {} }: void",
            ],
        ),
    ]);
}

/// Behind the `||`, `c` is still one of two, and both have an `id` that's personal.
#[test]
fn a_field_of_every_labeled_case_that_is_left_has_the_label() {
    CONTACTS.assert_mistakes(vec![
        (
            "function void work(Person c) { if (c is User || c is Admin) { string id = «c.id» } }",
            labeled("string"),
            "function void work(Person c) { if (c is User || c is Admin) { Pii<string> id = c.id } }",
        ),
        (
            "function void work(Person c) {\n  if (c is Team) { return }\n  string id = «c.id»\n}",
            labeled("string"),
            "function void work(Person c) {\n  if (c is Team) { return }\n  Pii<string> id = c.id\n}",
        ),
        (
            "function void work(Person c) { match (c) { User | Admin => { string id = «c.id» }; Team => {} } }",
            labeled("string"),
            "function void work(Person c) { match (c) { User | Admin => { Pii<string> id = c.id }; Team => {} } }",
        ),
    ]);
}

/// The label may stand further out than the type that's asked for, or at a type that's no record.
#[test]
fn the_label_stays_whatever_the_labeled_member_is() {
    const OTHERS: InProject<'static> = InProject {
        before: "\
record User { string id; number level }
record Admin { string id; number level }
record Guest { string id; number level }
record Team { string name }
union Account = type User | type Admin
union Hidden = type Pii<Account> | type Guest
union Mail = type Pii<string> | type Team
union Pay = type Pii<Money<Currency>> | type Team
union Held<T> = type Pii<T> | type Team",
        ..CONTACTS
    };
    let rows = [
        (
            "function void work(Hidden c) { if (c is User) { § } }",
            ("string id = «c.id»", "string", "Pii<string> id = c.id"),
        ),
        (
            "function void work(Hidden c) {\n  if (c is Guest) { return }\n  §\n}",
            ("string id = «c.id»", "string", "Pii<string> id = c.id"),
        ),
        (
            "function void work(Hidden who) { match (who) { User c => { § }; Admin => {}; Guest => {} } }",
            ("string id = «c.id»", "string", "Pii<string> id = c.id"),
        ),
        (
            "function void work(Mail m) { if (m is string) { § } }",
            ("string to = «m»", "string", "Pii<string> to = m"),
        ),
        (
            "function void work(Mail mail) { match (mail) { string m => { § }; Team => {} } }",
            ("string to = «m»", "string", "Pii<string> to = m"),
        ),
        (
            "function void work(Pay p) { if (p is Money<Usd>) { § } }",
            (
                "Money<Usd> paid = «p»",
                "Money<Usd>",
                "Pii<Money<Usd>> paid = p",
            ),
        ),
        (
            "function void work(Held<User> c) { if (c is User) { § } }",
            ("string id = «c.id»", "string", "Pii<string> id = c.id"),
        ),
    ];
    let rows = rows.map(|(way, (wrong, inner, right))| {
        (way.replace('§', wrong), inner, way.replace('§', right))
    });
    let rows = rows
        .iter()
        .map(|(wrong, inner, right)| (wrong.as_str(), labeled(inner), right.as_str()));
    OTHERS.assert_mistakes(rows.collect());
}

/// The label belongs to the user alone.
#[test]
fn the_other_case_stays_plain_beside_a_labeled_one() {
    CONTACTS.assert_right(&[
        "function void work(Contact c) { if (c is Team) { string id = c.id } }",
        "function void work(Contact c) { if (c is User) { return } else { string id = c.id } }",
        "function void work(Contact c) {\n  if (c is User) { return }\n  greet(c.name)\n}",
        "function void work(Contact c) { match (c) { User => {}; Team => { greet(c.name) } } }",
        "function void work(Contact c) { match (c) { User => {}; Team team => { Team same = team } } }",
        "function void work(Anyone c) { if (c is Guest) { string host = c.host } }",
    ]);
}

#[test]
fn a_type_that_no_case_has_with_or_without_a_label_is_no_member() {
    let admin = || -> Says {
        T012::NotMember {
            target: "Admin",
            found: "Contact",
        }
        .into()
    };
    CONTACTS.assert_mistakes(vec![
        (
            "function void work(Contact c) { if («c is Admin») { return } }",
            admin(),
            "function void work(Person c) { if (c is Admin) { return } }",
        ),
        (
            "function void work(Contact c) { match (c) { User | Team => {}; «Admin(a)» => {} } }",
            admin(),
            "function void work(Person c) { match (c) { User | Team => {}; Admin(a) => {} } }",
        ),
    ]);
}
