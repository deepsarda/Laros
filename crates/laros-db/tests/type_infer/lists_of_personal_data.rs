//! A list or a map that a lambda fills with personal data, where a labeled one is asked for:
//! `Pii<List<string>> all = users.map((User u) => u.email)` (Language specification → Types → Labels, rules 1, 3 and 5).
//! The label stands on the items then, and a list with labeled items is one that's labeled as a whole.

use laros_diagnostics::messages::T010;

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; Pii<string> email }
record Mail { Pii<List<string>> to; string subject }
record Names { List<string> all }
function void send(Pii<List<string>> to) {}
function void print(List<string> all) {}
function void show(List<User> users, Map<string, User> byName, List<string> names) {
  ",
    after: "\n}\n",
};

/// A function that gives a list back, with a lambda in its `return`.
const RETURNS_LABELED: Around = Around {
    path: "lib/a.lr",
    item: "emailsOf",
    before: "\
record User { string name; Pii<string> email }
function Pii<List<string>> emailsOf(List<User> users) {
  ",
    after: "\n}\n",
};

const RETURNS_PLAIN: Around = Around {
    before: "\
record User { string name; Pii<string> email }
function List<string> emailsOf(List<User> users) {
  ",
    ..RETURNS_LABELED
};

/// A label comes off only with `reveal`.
fn labeled(inner: &str) -> Vec<Says> {
    vec![T010::LabelNeedsReveal { inner }.into()]
}

#[test]
fn a_labeled_list_is_declared_from_what_a_lambda_gives() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<List<string>> all = users.map((User u) => u.email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "users.map((User u) => u.email): List<Pii<string>>",
                ],
            ),
            // One of the two items has the label.
            (
                "Pii<List<string>> all = users.flatMap((User u) => [u.name, u.email])",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "u: User",
                    "u.email: Pii<string>",
                    "[u.name, u.email]: List<Pii<string>>",
                    "(User u) => [u.name, u.email]: (User) => List<Pii<string>>",
                    "users.flatMap((User u) => [u.name, u.email]): List<Pii<string>>",
                ],
            ),
            (
                "Pii<Map<string, string>> all = byName.mapValues((User u) => u.email)",
                &[
                    "byName: Map<string, User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "byName.mapValues((User u) => u.email): Map<string, Pii<string>>",
                ],
            ),
            (
                "Pii<Map<string, List<User>>> all = users.groupedBy((User u) => u.email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "users.groupedBy((User u) => u.email): Map<Pii<string>, List<User>>",
                ],
            ),
            // The items may have the label themselves, and a value that may be missing may be there.
            (
                "List<Pii<string>> all = users.map((User u) => u.email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "users.map((User u) => u.email): List<Pii<string>>",
                ],
            ),
            (
                "Pii<List<string>>? all = users.map((User u) => u.email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "users.map((User u) => u.email): List<Pii<string>>",
                ],
            ),
            // An argument and a field.
            (
                "send(users.map((User u) => u.email))",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "users.map((User u) => u.email): List<Pii<string>>",
                    "send(users.map((User u) => u.email)): void",
                ],
            ),
            (
                "Mail mail = Mail { to: users.map((User u) => u.email), subject: \"Hi\" }",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "users.map((User u) => u.email): List<Pii<string>>",
                    "\"Hi\": string",
                    "Mail { to: users.map((User u) => u.email), subject: \"Hi\" }: Mail",
                ],
            ),
            // A plain text takes the label (rule 3), and the place says that the items have it.
            (
                "Pii<List<string>> all = users.map((User u) => u.name)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "(User u) => u.name: (User) => string",
                    "users.map((User u) => u.name): List<Pii<string>>",
                ],
            ),
            (
                "List<string> all = users.map((User u) => u.name)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "(User u) => u.name: (User) => string",
                    "users.map((User u) => u.name): List<string>",
                ],
            ),
        ],
        vec![
            (
                "List<string> all = users.map((User u) => «u.email»)",
                labeled("string"),
            ),
            (
                "Map<string, string> all = byName.mapValues((User u) => «u.email»)",
                labeled("string"),
            ),
            (
                "Map<string, List<User>> all = users.groupedBy((User u) => «u.email»)",
                labeled("string"),
            ),
            ("print(users.map((User u) => «u.email»))", labeled("string")),
            (
                "Names one = Names { all: users.map((User u) => «u.email») }",
                labeled("string"),
            ),
            // The label is no reason to take another type.
            (
                "Pii<List<number>> all = users.map((User u) => «u.email»)",
                vec![
                    T010::Mismatch {
                        found: "Pii<string>",
                        expected: "Pii<number>",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

#[test]
fn a_function_gives_a_labeled_list_only_where_it_says_so() {
    assert_rows(
        RETURNS_LABELED,
        &[(
            "return users.map((User u) => u.email)",
            &[
                "users: List<User>",
                "u: User",
                "u.email: Pii<string>",
                "(User u) => u.email: (User) => Pii<string>",
                "users.map((User u) => u.email): List<Pii<string>>",
            ],
        )],
        vec![],
    );
    assert_rows(
        RETURNS_PLAIN,
        &[(
            "return users.map((User u) => u.name)",
            &[
                "users: List<User>",
                "u: User",
                "u.name: string",
                "(User u) => u.name: (User) => string",
                "users.map((User u) => u.name): List<string>",
            ],
        )],
        vec![("return users.map((User u) => «u.email»)", labeled("string"))],
    );
}

/// A person has one address or two, or none that may be shown: each branch of the lambda is a list of its own.
#[test]
fn a_lambda_that_chooses_between_lists_gives_labeled_items() {
    const WITH_PHONES: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
record User { string name; Pii<string> email; Pii<string>? phone; List<Pii<string>>? older }
function void show(List<User> users, Pii<List<string>> hidden, boolean all) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        WITH_PHONES,
        &[
            (
                "List<Pii<string>> reached = users.flatMap((User u) => if (u.phone == null) [u.email] else [u.email, u.phone])",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.phone: Pii<string>?",
                    "null: Pii<string>?",
                    "u.phone == null: boolean",
                    "u: User",
                    "u.email: Pii<string>",
                    "[u.email]: List<Pii<string>>",
                    "u: User",
                    "u.email: Pii<string>",
                    "u: User",
                    "u.phone: Pii<string>",
                    "[u.email, u.phone]: List<Pii<string>>",
                    "if (u.phone == null) [u.email] else [u.email, u.phone]: List<Pii<string>>",
                    "(User u) => if (u.phone == null) [u.email] else [u.email, u.phone]: (User) => List<Pii<string>>",
                    "users.flatMap((User u) => if (u.phone == null) [u.email] else [u.email, u.phone]): List<Pii<string>>",
                ],
            ),
            (
                "List<Pii<string>> reached = users.flatMap((User u) => if (all) [u.email] else [])",
                &[
                    "users: List<User>",
                    "all: boolean",
                    "u: User",
                    "u.email: Pii<string>",
                    "[u.email]: List<Pii<string>>",
                    "[]: List<string>",
                    "if (all) [u.email] else []: List<Pii<string>>",
                    "(User u) => if (all) [u.email] else []: (User) => List<Pii<string>>",
                    "users.flatMap((User u) => if (all) [u.email] else []): List<Pii<string>>",
                ],
            ),
            (
                "List<Pii<string>> reached = users.flatMap((User u) => { return if (all) [u.email] else [] })",
                &[
                    "users: List<User>",
                    "all: boolean",
                    "u: User",
                    "u.email: Pii<string>",
                    "[u.email]: List<Pii<string>>",
                    "[]: List<string>",
                    "if (all) [u.email] else []: List<Pii<string>>",
                    "(User u) => { return if (all) [u.email] else [] }: (User) => List<Pii<string>>",
                    "users.flatMap((User u) => { return if (all) [u.email] else [] }): List<Pii<string>>",
                ],
            ),
            (
                "List<Pii<string>> reached = users.flatMap((User u) => match (all) {\ntrue => [u.email]\nfalse => []\n})",
                &[
                    "users: List<User>",
                    "all: boolean",
                    "u: User",
                    "u.email: Pii<string>",
                    "[u.email]: List<Pii<string>>",
                    "[]: List<string>",
                    "match (all) { true => [u.email] false => [] }: List<Pii<string>>",
                    "(User u) => match (all) { true => [u.email] false => [] }: (User) => List<Pii<string>>",
                    "users.flatMap((User u) => match (all) { true => [u.email] false => [] }): List<Pii<string>>",
                ],
            ),
            (
                "List<Pii<string>> reached = users.flatMap((User u) => u.older ?? [])",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.older: List<Pii<string>>?",
                    "[]: List<string>",
                    "u.older ?? []: List<Pii<string>>",
                    "(User u) => u.older ?? []: (User) => List<Pii<string>>",
                    "users.flatMap((User u) => u.older ?? []): List<Pii<string>>",
                ],
            ),
            // The whole takes the label, whether its items have it or not.
            (
                "Pii<List<string>> reached = users.flatMap((User u) => if (all) hidden else [u.name])",
                &[
                    "users: List<User>",
                    "all: boolean",
                    "hidden: Pii<List<string>>",
                    "u: User",
                    "u.name: string",
                    "[u.name]: List<string>",
                    "if (all) hidden else [u.name]: Pii<List<string>>",
                    "(User u) => if (all) hidden else [u.name]: (User) => Pii<List<string>>",
                    "users.flatMap((User u) => if (all) hidden else [u.name]): Pii<List<string>>",
                ],
            ),
        ],
        vec![
            (
                "List<string> reached = users.flatMap((User u) => if (all) [«u.email»] else [])",
                labeled("string"),
            ),
            (
                "List<Pii<string>> reached = «users.flatMap((User u) => if (all) hidden else [])»",
                vec![
                    T010::Mismatch {
                        found: "Pii<List<string>>",
                        expected: "List<Pii<string>>",
                    }
                    .into(),
                ],
            ),
        ],
    );
}
