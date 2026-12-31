//! Where personal data would leave the program, or be kept in a place that others read: a reason, a metric, a cookie,
//! an address and a package. Each refuses it until `reveal` takes the label off (API reference → 4.1 `Pii<T>`, the
//! table "Where a `Pii` may go"). A log takes it, since it prints `[pii]`.

use laros_diagnostics::Code;
use laros_diagnostics::messages::{T010, T038, T039};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// The types of a package that takes anything: `all(...params: any[])`.
const TYPES_OF_THE_PACKAGE: (&str, &str) = (
    ".laros/npm/better-sqlite3.json",
    include_str!("../correct_programs/apps/clinic/.laros/npm/better-sqlite3.json"),
);

const SEND: InProject<'static> = InProject {
    path: "lib/send.server.lr",
    item: "send",
    before: "\
import Database from \"better-sqlite3\"
record User { string name; Pii<string> email }
record Group { string name; User head }
record Invoice { string name; string email }
record NoUser { string why }
record Message { Message? answer; Pii<string> text }
record Folder { string name; List<Folder> folders }
record Login { string name; Password password }
union Contact = Nobody | Known(Pii<string> email)
newtype CartId(string)
metric Counter<void> made
metric Gauge<void, number> depth
metric Histogram<void, number> took
@maxAge(30d)
cookie CartId cartId
function Result<User, NoUser> load(string name) { return Err(NoUser { why: name }) }
function void send(Database db, Invoice invoice, User user, User? maybe, Group group, Contact contact, Message message, Folder folder, Login login, List<User> users, List<string> names, Pii<string> email, Pii<string>? phone, Pii<number> age, Password password, Pii<Link> link) {",
    after: "}\n",
    beside: &[TYPES_OF_THE_PACKAGE],
    without_a_type: &["log", "http"],
};

const SAVE: InProject<'static> = InProject {
    path: "db/users.lr",
    item: "save",
    before: "\
import Database from \"better-sqlite3\"
record User { string name; Pii<string> email }
tag Users
@writes(Users)
function void save(Database db, User user, Pii<string> email) {",
    ..SEND
};

/// A label comes off only with `reveal`.
fn labeled(inner: &'static str) -> Says {
    T010::LabelNeedsReveal { inner }.into()
}

/// A label on a `string`, somewhere inside a value of the type `ty`.
fn inside(ty: &'static str, field: &'static str) -> Says {
    let label = "Pii<string>";
    T010::LabelInside { ty, label, field }.into()
}

/// A reason is written down: it's in a log, or `laros inspect` lists it.
#[test]
fn a_reason_holds_no_personal_data() {
    SEND.assert_mistakes(vec![
        (
            "User found = maybe.orBug(«email»)",
            labeled("string"),
            "User found = maybe.orBug(user.name)",
        ),
        (
            "User found = maybe.orBug(«\"No @{email}\"»)",
            labeled("string"),
            "User found = maybe.orBug(\"No @{user.name}\")",
        ),
        // The value has the label, and its reason has none.
        (
            "Pii<string> found = phone.orBug(«email»)",
            labeled("string"),
            "Pii<string> found = phone.orBug(\"They gave one\")",
        ),
        (
            "User found = load(\"a\").orBug(«email»)",
            labeled("string"),
            "User found = load(\"a\").orBug(\"They're a user\")",
        ),
        (
            "Result<User, never> found = load(\"a\").orUnavailable(«email»)",
            labeled("string"),
            "Result<User, never> found = load(\"a\").orUnavailable(\"The list is there\")",
        ),
        (
            "Owned<string> name = user.name.asOwner(«email»)",
            labeled("string"),
            "Owned<string> name = user.name.asOwner(\"They signed it\")",
        ),
        (
            "string plain = email.reveal(«user.email»)",
            labeled("string"),
            "string plain = email.reveal(\"It's their own page\")",
        ),
        (
            "string plain = email.reveal(«\"For @{user.email}\"»)",
            labeled("string"),
            "string? plain = phone?.reveal(\"It's their own page\")",
        ),
        (
            "db.prepare(\"q\").run(password.reveal(«email»)).orBug(\"It's saved\")",
            labeled("string"),
            "string plain = email.reveal(\"It's their own page\")",
        ),
        // The text of a panic goes to a log too.
        (
            "panic(«\"No @{email}\"»)",
            labeled("string"),
            "panic(\"No @{user.name}\")",
        ),
    ]);
}

#[test]
fn a_metric_and_a_cookie_hold_no_personal_data() {
    SEND.assert_mistakes(vec![
        (
            "made.add(by: «age»)",
            labeled("number"),
            "made.add(by: age.reveal(\"The sum of all ages\"))",
        ),
        (
            "depth.set(«age»)",
            labeled("number"),
            "depth.set(names.length)",
        ),
        (
            "took.record(«age»)",
            labeled("number"),
            "took.record(names.length)",
        ),
        // How often it's added says no more than a branch does (Labels, rule 6).
        (
            "made.add(by: «names.has(email)»)",
            T010::Mismatch {
                found: "boolean",
                expected: "number",
            }
            .into(),
            "if (names.has(email)) { made.add() }",
        ),
        (
            "cartId.set(CartId(«email»))",
            labeled("string"),
            "cartId.set(CartId(user.name))",
        ),
    ]);
}

/// "Addresses are logged and shared."
#[test]
fn an_address_holds_no_personal_data() {
    let profile = InProject {
        path: "ui/profile.component.lr",
        item: "Profile",
        before: "\
record User { string name; Pii<string> email }
component Profile(User user, Pii<string> email, Pii<Link> link) {",
        ..SEND
    };
    profile.assert_mistakes(vec![
        (
            "redirect(«link»)",
            labeled("Link"),
            "redirect(link.reveal(\"It's their own page\"))",
        ),
        (
            "redirect(\"/users/@{«email»}\")",
            T039::PersonalData {}.into(),
            "redirect(\"/users/@{user.name}\")",
        ),
    ]);
}

/// "Always masked, printed `[pii]`."
#[test]
fn a_log_takes_personal_data_beside_its_message() {
    SEND.assert_types(&[(
        "log.info(\"signed in\", email: email, user: user)",
        &[
            "\"signed in\": string",
            "email: Pii<string>",
            "user: User",
            "log.info(\"signed in\", email: email, user: user): void",
        ],
    )]);
}

/// "A record or a list isn't revealed as a whole. Pass a record's values one by one, and reveal the labeled ones"
/// (The graph → Labels). A record goes into a package in its JSON form, with all that it holds.
#[test]
fn a_package_gets_no_personal_data_inside_a_record_or_a_list() {
    SEND.assert_mistakes(vec![
        (
            "db.prepare(\"q\").run(«email»).orBug(\"It's saved\")",
            labeled("string"),
            "db.prepare(\"q\").run(email.reveal(\"The bill goes there\")).orBug(\"It's saved\")",
        ),
        (
            "db.prepare(\"q\").run(«user»).orBug(\"It's saved\")",
            inside("User", "email"),
            "db.prepare(\"q\").run(user.name, user.email.reveal(\"The bill goes there\")).orBug(\"It's saved\")",
        ),
        // The label is one record further in, and in a case of a union.
        (
            "db.prepare(\"q\").run(«group»).orBug(\"It's saved\")",
            inside("Group", "head.email"),
            "db.prepare(\"q\").run(invoice).orBug(\"It's saved\")",
        ),
        (
            "db.prepare(\"q\").run(«contact»).orBug(\"It's saved\")",
            inside("Contact", "email"),
            "db.prepare(\"q\").run(group.name).orBug(\"It's saved\")",
        ),
        (
            "db.prepare(\"q\").run(«users»).orBug(\"It's saved\")",
            inside("List<User>", "email"),
            "db.prepare(\"q\").run(names).orBug(\"It's saved\")",
        ),
        // A `JsValue` has no label, so a record isn't made into one either.
        (
            "JsValue value = «user»",
            inside("User", "email"),
            "JsValue value = invoice",
        ),
        (
            "List<JsValue> values = «users»",
            inside("List<User>", "email"),
            "List<JsValue> values = names",
        ),
        (
            "for (JsValue value of «users») { }",
            Says::Something(Code::T020),
            "for (JsValue value of names) { }",
        ),
        // A record that holds others of its own type, with a label and without one.
        (
            "db.prepare(\"q\").run(«message»).orBug(\"It's saved\")",
            inside("Message", "text"),
            "db.prepare(\"q\").run(folder).orBug(\"It's saved\")",
        ),
        (
            "db.prepare(\"q\").run([«email»]).orBug(\"It's saved\")",
            Says::Something(Code::T010),
            "db.prepare(\"q\").run([user.name]).orBug(\"It's saved\")",
        ),
        // A `Password` needs a reason in a field as well.
        (
            "db.prepare(\"q\").run(«login»).orBug(\"It's saved\")",
            T010::PasswordInside {
                ty: "Login",
                field: "password",
                password: "login.password",
            }
            .into(),
            "db.prepare(\"q\").run(login.name).orBug(\"It's saved\")",
        ),
    ]);
}

/// "Storing it is the point."
#[test]
fn a_database_package_takes_personal_data_in_a_db_file() {
    SAVE.assert_types(&[
        (
            "db.prepare(\"q\").run(email)?",
            &[
                "db: Database",
                "\"q\": string",
                "db.prepare(\"q\"): Database.Statement<List<JsValue>, JsValue>",
                "email: Pii<string>",
                "db.prepare(\"q\").run(email): Result<Database.RunResult, JsError>",
                "db.prepare(\"q\").run(email)?: Database.RunResult",
            ],
        ),
        (
            "db.prepare(\"q\").run(user)?",
            &[
                "db: Database",
                "\"q\": string",
                "db.prepare(\"q\"): Database.Statement<List<JsValue>, JsValue>",
                "user: User",
                "db.prepare(\"q\").run(user): Result<Database.RunResult, JsError>",
                "db.prepare(\"q\").run(user)?: Database.RunResult",
            ],
        ),
    ]);
}

/// Checks rows that call another service, so the function around them says that it writes.
#[track_caller]
fn assert_mistakes_in_requests(rows: Vec<(&str, Says, &str)>) {
    let writes = "@writes()\nfunction void send(";
    let before = SEND.before.replace("function void send(", writes);
    let around = InProject {
        before: &before,
        ..SEND
    };
    around.assert_mistakes(rows);
}

/// A call of `http`, whose answer is a text.
fn http(call: &str) -> String {
    format!("string got = http.{call}.orBug(\"It's up\")?")
}

/// "A `Pii` in its URL, a header or the body is a compile error until revealed" (7.1 `http`).
#[test]
fn a_request_to_another_service_holds_no_personal_data_in_its_address_and_its_options() {
    let get = |options: &str| http(&format!("get<string>(\"https://a.example\", {options})"));
    let form = |to: &str| {
        http(&format!(
            "post<string>(\"https://a.example\", form: {{ \"to\": {to} }})"
        ))
    };
    let at = |path: &str| {
        http(&format!(
            "get<string>(\"https://a.example/bills/@{{{path}}}\")"
        ))
    };
    assert_mistakes_in_requests(vec![
        (
            &get("query: { \"for\": «email» }"),
            labeled("string"),
            &get("query: { \"for\": user.name }"),
        ),
        (
            &get("headers: { \"x-user\": «email» }"),
            labeled("string"),
            &get("headers: { \"x-user\": email.reveal(\"the mail service\") }"),
        ),
        (&form("«email»"), labeled("string"), &form("user.name")),
        (
            &at("«email»"),
            T039::PersonalData {}.into(),
            &at("user.name"),
        ),
    ]);
}

/// The same for a body, where it may be a part of the value.
#[test]
fn a_request_to_another_service_holds_no_personal_data_in_its_body() {
    let post = |body: &str| {
        http(&format!(
            "post<string>(\"https://a.example\", body: {body})"
        ))
    };
    let rows = [
        (
            "«email»",
            labeled("string"),
            "email.reveal(\"their receipt\")",
        ),
        ("«user»", inside("User", "email"), "invoice"),
        ("«group»", inside("Group", "head.email"), "group.name"),
        ("«contact»", inside("Contact", "email"), "folder"),
        ("«users»", inside("List<User>", "email"), "names"),
        // The label is on what's in the braces, as in `query:` and `headers:`.
        (
            "{ \"to\": «email» }",
            labeled("string"),
            "{ \"to\": user.name }",
        ),
        (
            "«password»",
            T010::PasswordLeaves {}.into(),
            "password.reveal(\"their old system\")",
        ),
    ];
    let (texts, says): (Vec<_>, Vec<Says>) = rows
        .into_iter()
        .map(|(mistake, says, right)| ((post(mistake), post(right)), says))
        .unzip();
    let rows = texts.iter().zip(says);
    let rows = rows.map(|((mistake, right), says)| (mistake.as_str(), says, right.as_str()));
    assert_mistakes_in_requests(rows.collect());
}

/// The caller knows whether a `T` has a label.
#[test]
fn a_request_to_another_service_takes_no_value_of_an_open_type() {
    let anywhere = InProject {
        before: "record Box<T> { string name; T value }\n@writes()\n",
        after: "\n",
        beside: &[],
        ..SEND
    };
    anywhere.assert_mistakes(vec![(
        "function Result<void, HttpError> send<T>(Box<T> box) {
  http.post<void>(\"https://a.example\", body: «box»)?
  return Ok()
}",
        T038::Leaves {
            ty: "Box<T>",
            function: "send",
            param: "T",
        }
        .into(),
        "function Result<void, HttpError> send<T>(Box<T> box) {
  http.post<void>(\"https://a.example\", body: box.name)?
  return Ok()
}",
    )]);
}
