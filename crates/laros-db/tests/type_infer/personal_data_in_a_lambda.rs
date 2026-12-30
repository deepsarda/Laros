//! Lambdas and functions that read personal data, as arguments, and the items of a labeled list (Language
//! specification → Types → Labels).

use laros_diagnostics::Code;
use laros_diagnostics::messages::{T010, T020};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; Pii<string> email; Pii<boolean> smokes }
function boolean isAsha(User u) { return u.name == \"Asha\" }
function Pii<boolean> smokes(User u) { return u.smokes }
function string nameOf(User u) { return u.name }
function List<User> pick(List<User> users, boolean test(User u)) { return users }
function List<User> pickLabeled(List<User> users, Pii<boolean> test(User u)) { return users }
function Pii<number> byEmail(User a, User b) { return a.email.compare(b.email) }
function List<User> order(List<User> users, number by(User a, User b)) { return users }
function void show(List<User> users, Map<string, User> byName, Pii<string> email, string name, Pii<List<string>> emails, List<string> names) {
  ",
    after: "\n}\n",
};

/// A label comes off only with `reveal`.
fn labeled(inner: &str) -> Vec<Says> {
    vec![T010::LabelNeedsReveal { inner }.into()]
}

fn mismatch(expected: &str, found: &str) -> Vec<Says> {
    vec![T010::Mismatch { found, expected }.into()]
}

/// "No label follows a branch. So `users.find((User u) => u.email == email)` is a plain `User?`" (rule 6). A test that
/// asks for a stored `Pii<boolean>` is a branch too.
#[test]
fn a_test_of_the_library_may_compare_personal_data_and_its_result_is_plain() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "User? one = users.find((User u) => u.email == email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "email: Pii<string>",
                    "u.email == email: boolean",
                    "(User u) => u.email == email: (User) => boolean",
                    "users.find((User u) => u.email == email): User?",
                ],
            ),
            (
                "boolean all = users.all((User u) => u.email.endsWith(\"@example.com\"))",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "\"@example.com\": string",
                    "u.email.endsWith(\"@example.com\"): boolean",
                    "(User u) => u.email.endsWith(\"@example.com\"): (User) => boolean",
                    "users.all((User u) => u.email.endsWith(\"@example.com\")): boolean",
                ],
            ),
            (
                "number n = users.count((User u, number at) => at > 1 && !u.email.isEmpty)",
                &[
                    "users: List<User>",
                    "at: number",
                    "1: number",
                    "at > 1: boolean",
                    "u: User",
                    "u.email: Pii<string>",
                    "u.email.isEmpty: boolean",
                    "!u.email.isEmpty: boolean",
                    "at > 1 && !u.email.isEmpty: boolean",
                    "(User u, number at) => at > 1 && !u.email.isEmpty: (User, number) => boolean",
                    "users.count((User u, number at) => at > 1 && !u.email.isEmpty): number",
                ],
            ),
            // One `return` is plain, and the other isn't.
            (
                "\
List<User> some = users.filter((User u) => {
    if (u.name == name) { return false }
    return u.smokes
  })",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "name: string",
                    "u.name == name: boolean",
                    "false: boolean",
                    "u: User",
                    "u.smokes: Pii<boolean>",
                    "(User u) => { if (u.name == name) { return false } return u.smokes }: (User) => Pii<boolean>",
                    "users.filter((User u) => { if (u.name == name) { return false } return u.smokes }): List<User>",
                ],
            ),
            (
                "List<User> some = users.filter((User u) => u.smokes)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.smokes: Pii<boolean>",
                    "(User u) => u.smokes: (User) => Pii<boolean>",
                    "users.filter((User u) => u.smokes): List<User>",
                ],
            ),
            (
                "List<User> some = users.filter(smokes)",
                &[
                    "users: List<User>",
                    "smokes: (User) => Pii<boolean>",
                    "users.filter(smokes): List<User>",
                ],
            ),
            (
                "mut List<User> left = users\n  left.removeWhere((User u) => u.email == email)",
                &[
                    "users: List<User>",
                    "left: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "email: Pii<string>",
                    "u.email == email: boolean",
                    "(User u) => u.email == email: (User) => boolean",
                    "left.removeWhere((User u) => u.email == email): void",
                ],
            ),
            (
                "Map<string, User> some = byName.filter((MapEntry<string, User> e) => e.value.email == email)",
                &[
                    "byName: Map<string, User>",
                    "e: MapEntry<string, User>",
                    "e.value: User",
                    "e.value.email: Pii<string>",
                    "email: Pii<string>",
                    "e.value.email == email: boolean",
                    "(MapEntry<string, User> e) => e.value.email == email: (MapEntry<string, User>) => boolean",
                    "byName.filter((MapEntry<string, User> e) => e.value.email == email): Map<string, User>",
                ],
            ),
            // One that reads nothing personal.
            (
                "User? one = users.find((User u) => u.name == name)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "name: string",
                    "u.name == name: boolean",
                    "(User u) => u.name == name: (User) => boolean",
                    "users.find((User u) => u.name == name): User?",
                ],
            ),
        ],
        // It still has to be a test, and a plain `boolean` is enough.
        vec![
            (
                "List<User> some = users.filter((User u) => «u.name»)",
                mismatch("boolean", "string"),
            ),
            (
                "List<User> some = users.filter((User u) => «u.email»)",
                vec![Says::Something(Code::T010)],
            ),
            (
                "List<User> some = users.filter(«nameOf»)",
                mismatch("(User) => boolean", "(User) => string"),
            ),
        ],
    );
}

/// "The same goes for an order, like that of `sortedWith`, which may give a `Pii<number>`" (rule 6).
#[test]
fn an_order_of_the_library_may_compare_personal_data() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<User> sorted = users.sortedWith((User a, User b) => a.email.compare(b.email))",
                &[
                    "users: List<User>",
                    "a: User",
                    "a.email: Pii<string>",
                    "b: User",
                    "b.email: Pii<string>",
                    "a.email.compare(b.email): Pii<number>",
                    "(User a, User b) => a.email.compare(b.email): (User, User) => Pii<number>",
                    "users.sortedWith((User a, User b) => a.email.compare(b.email)): List<User>",
                ],
            ),
            (
                "mut List<User> left = users\n  left.sortWith((User a, User b) => a.email.length - b.email.length)",
                &[
                    "users: List<User>",
                    "left: List<User>",
                    "a: User",
                    "a.email: Pii<string>",
                    "a.email.length: Pii<number>",
                    "b: User",
                    "b.email: Pii<string>",
                    "b.email.length: Pii<number>",
                    "a.email.length - b.email.length: Pii<number>",
                    "(User a, User b) => a.email.length - b.email.length: (User, User) => Pii<number>",
                    "left.sortWith((User a, User b) => a.email.length - b.email.length): void",
                ],
            ),
            (
                "List<User> sorted = users.sortedWith(byEmail)",
                &[
                    "users: List<User>",
                    "byEmail: (User, User) => Pii<number>",
                    "users.sortedWith(byEmail): List<User>",
                ],
            ),
            (
                "Pii<List<string>> sorted = emails.sortedWith((Pii<string> a, Pii<string> b) => a.compare(b))",
                &[
                    "emails: Pii<List<string>>",
                    "a: Pii<string>",
                    "b: Pii<string>",
                    "a.compare(b): Pii<number>",
                    "(Pii<string> a, Pii<string> b) => a.compare(b): (Pii<string>, Pii<string>) => Pii<number>",
                    "emails.sortedWith((Pii<string> a, Pii<string> b) => a.compare(b)): Pii<List<string>>",
                ],
            ),
            (
                "List<User> sorted = users.sortedWith((User a, User b) => a.name.compare(b.name))",
                &[
                    "users: List<User>",
                    "a: User",
                    "a.name: string",
                    "b: User",
                    "b.name: string",
                    "a.name.compare(b.name): number",
                    "(User a, User b) => a.name.compare(b.name): (User, User) => number",
                    "users.sortedWith((User a, User b) => a.name.compare(b.name)): List<User>",
                ],
            ),
        ],
        vec![
            // It still has to be an order.
            (
                "List<User> sorted = users.sortedWith((User a, User b) => «a.name == b.name»)",
                mismatch("number", "boolean"),
            ),
            // A function of the project holds the number as a value.
            (
                "List<User> sorted = order(users, (User a, User b) => «a.email.compare(b.email)»)",
                labeled("number"),
            ),
        ],
    );
}

/// What's added up is a value, and no test or order, so it keeps the label (rule 1). The lambda says so at its
/// parameter, and the `0` it starts with fits.
#[test]
fn a_total_of_personal_data_is_labeled() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<number> total = users.reduce(0, (Pii<number> soFar, User u) => soFar + u.email.length)",
                &[
                    "users: List<User>",
                    "0: number",
                    "soFar: Pii<number>",
                    "u: User",
                    "u.email: Pii<string>",
                    "u.email.length: Pii<number>",
                    "soFar + u.email.length: Pii<number>",
                    "(Pii<number> soFar, User u) => soFar + u.email.length: (Pii<number>, User) => Pii<number>",
                    "users.reduce(0, (Pii<number> soFar, User u) => soFar + u.email.length): Pii<number>",
                ],
            ),
            (
                "number total = users.reduce(0, (number soFar, User u) => soFar + u.name.length)",
                &[
                    "users: List<User>",
                    "0: number",
                    "soFar: number",
                    "u: User",
                    "u.name: string",
                    "u.name.length: number",
                    "soFar + u.name.length: number",
                    "(number soFar, User u) => soFar + u.name.length: (number, User) => number",
                    "users.reduce(0, (number soFar, User u) => soFar + u.name.length): number",
                ],
            ),
        ],
        vec![(
            "number total = users.reduce(0, (number soFar, User u) => «soFar + u.email.length»)",
            labeled("number"),
        )],
    );
}

/// "A labeled value is never used where its base type is expected" (rule 5). A function of the project holds the answer
/// of its test as a value, so nothing says that it only branches by it.
#[test]
fn a_function_of_the_project_that_asks_for_a_boolean_takes_no_labeled_one() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<User> some = pickLabeled(users, (User u) => u.smokes)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.smokes: Pii<boolean>",
                    "(User u) => u.smokes: (User) => Pii<boolean>",
                    "pickLabeled(users, (User u) => u.smokes): List<User>",
                ],
            ),
            (
                "(User) => Pii<boolean> test = (User u) => u.smokes",
                &[
                    "u: User",
                    "u.smokes: Pii<boolean>",
                    "(User u) => u.smokes: (User) => Pii<boolean>",
                ],
            ),
            // A yes or no that's worked out is a plain one.
            (
                "List<User> some = pick(users, (User u) => u.email == email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "email: Pii<string>",
                    "u.email == email: boolean",
                    "(User u) => u.email == email: (User) => boolean",
                    "pick(users, (User u) => u.email == email): List<User>",
                ],
            ),
            (
                "List<User> some = pick(users, isAsha)",
                &[
                    "users: List<User>",
                    "isAsha: (User) => boolean",
                    "pick(users, isAsha): List<User>",
                ],
            ),
        ],
        vec![
            (
                "List<User> some = pick(users, (User u) => «u.smokes»)",
                labeled("boolean"),
            ),
            (
                "(User) => boolean test = (User u) => «u.smokes»",
                labeled("boolean"),
            ),
            (
                "List<User> some = pick(users, «smokes»)",
                mismatch("(User) => boolean", "(User) => Pii<boolean>"),
            ),
        ],
    );
}

/// `map` keeps what its lambda gives, and `sortedBy` only compares it.
#[test]
fn a_list_of_what_a_lambda_gives_keeps_the_label() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<Pii<boolean>> all = users.map((User u) => u.smokes)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.smokes: Pii<boolean>",
                    "(User u) => u.smokes: (User) => Pii<boolean>",
                    "users.map((User u) => u.smokes): List<Pii<boolean>>",
                ],
            ),
            // A yes or no that's worked out has none to keep.
            (
                "List<boolean> same = users.map((User u) => u.email == email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "email: Pii<string>",
                    "u.email == email: boolean",
                    "(User u) => u.email == email: (User) => boolean",
                    "users.map((User u) => u.email == email): List<boolean>",
                ],
            ),
            (
                "List<User> sorted = users.sortedBy((User u) => u.email)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>",
                    "(User u) => u.email: (User) => Pii<string>",
                    "users.sortedBy((User u) => u.email): List<User>",
                ],
            ),
        ],
        vec![
            (
                "List<boolean> all = users.map((User u) => «u.smokes»)",
                labeled("boolean"),
            ),
            (
                "List<string> found = users.map((User u) => «u.email»)",
                labeled("string"),
            ),
        ],
    );
}

/// "A lambda passed to such a method takes the label on its parameters", and what the method gives has it too
/// (rule 1), unless it answers with yes or no (rule 6).
#[test]
fn a_lambda_on_a_labeled_list_has_labeled_parameters() {
    let written_plain = || -> Vec<Says> {
        vec![
            T010::LambdaParam {
                name: "e",
                written: "string",
                given: "Pii<string>",
            }
            .into(),
        ]
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<List<string>> some = emails.filter((Pii<string> e) => e.endsWith(\"@example.com\"))",
                &[
                    "emails: Pii<List<string>>",
                    "e: Pii<string>",
                    "\"@example.com\": string",
                    "e.endsWith(\"@example.com\"): boolean",
                    "(Pii<string> e) => e.endsWith(\"@example.com\"): (Pii<string>) => boolean",
                    "emails.filter((Pii<string> e) => e.endsWith(\"@example.com\")): Pii<List<string>>",
                ],
            ),
            // The `?` goes outside the label (rule 8).
            (
                "Pii<string>? one = emails.find((Pii<string> e) => e == email)",
                &[
                    "emails: Pii<List<string>>",
                    "e: Pii<string>",
                    "email: Pii<string>",
                    "e == email: boolean",
                    "(Pii<string> e) => e == email: (Pii<string>) => boolean",
                    "emails.find((Pii<string> e) => e == email): Pii<string>?",
                ],
            ),
            (
                "boolean all = emails.all((Pii<string> e) => e != name)",
                &[
                    "emails: Pii<List<string>>",
                    "e: Pii<string>",
                    "name: string",
                    "e != name: boolean",
                    "(Pii<string> e) => e != name: (Pii<string>) => boolean",
                    "emails.all((Pii<string> e) => e != name): boolean",
                ],
            ),
            (
                "Pii<number> some = emails.count((Pii<string> e) => e != name)",
                &[
                    "emails: Pii<List<string>>",
                    "e: Pii<string>",
                    "name: string",
                    "e != name: boolean",
                    "(Pii<string> e) => e != name: (Pii<string>) => boolean",
                    "emails.count((Pii<string> e) => e != name): Pii<number>",
                ],
            ),
            // No label on the list, and none on the parameter.
            (
                "List<string> some = names.filter((string e) => e.endsWith(\"a\"))",
                &[
                    "names: List<string>",
                    "e: string",
                    "\"a\": string",
                    "e.endsWith(\"a\"): boolean",
                    "(string e) => e.endsWith(\"a\"): (string) => boolean",
                    "names.filter((string e) => e.endsWith(\"a\")): List<string>",
                ],
            ),
        ],
        vec![
            (
                "Pii<List<string>> some = emails.filter((string «e») => e.endsWith(\"a\"))",
                written_plain(),
            ),
            (
                "Pii<string>? one = emails.find((string «e») => e == name)",
                written_plain(),
            ),
            (
                "List<string> some = «emails.filter((Pii<string> e) => e.endsWith(\"a\"))»",
                labeled("List<string>"),
            ),
            (
                "number some = «emails.count((Pii<string> e) => e != name)»",
                labeled("number"),
            ),
        ],
    );
}

/// "A label sticks through everything the base type can do" (rule 1), and a list can be looped over and read at an
/// index.
#[test]
fn an_item_of_a_labeled_list_has_its_label() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "for (Pii<string> e of emails) { Pii<number> n = e.length }",
                &[
                    "emails: Pii<List<string>>",
                    "e: Pii<string>",
                    "e.length: Pii<number>",
                ],
            ),
            (
                "Pii<string> first = emails[0] ?? \"\"",
                &[
                    "emails: Pii<List<string>>",
                    "0: number",
                    "emails[0]: Pii<string>?",
                    "\"\": string",
                    "emails[0] ?? \"\": Pii<string>",
                ],
            ),
            // A plain item takes the label (rule 3).
            (
                "for (Pii<string> each of names) { Pii<number> n = each.length }",
                &[
                    "names: List<string>",
                    "each: Pii<string>",
                    "each.length: Pii<number>",
                ],
            ),
        ],
        vec![
            (
                "for (string e of «emails») {}",
                vec![
                    T020::ElementMismatch {
                        declared: "string",
                        actual: "Pii<string>",
                    }
                    .into(),
                ],
            ),
            (
                "for (Pii<string> e of emails) { string plain = «e» }",
                labeled("string"),
            ),
        ],
    );
}
