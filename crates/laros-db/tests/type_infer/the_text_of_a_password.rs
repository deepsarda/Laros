//! Where the text of a `Password` may go (API reference → 4.2 `Password`): `reveal` gives it "only as an argument of a
//! package call or of `http`, or a field of the object built for one". A record with a `Password` in it goes to neither,
//! and to no database either: what gets stored is the hash.

use laros_diagnostics::Code;
use laros_diagnostics::messages::T010;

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
record SignIn { string name; string password }
record Login { string name; Password password }
record Account { string name; Login login }
record Member { string name; string hash }
record Reset { string name; Password? code }
function void keep(Password password) { log.info(\"kept\", password: password) }
function string trimmed(string text) { return text.trim() }
@writes()
function void send(Database db, Login login, Account account, Reset reset, List<Login> logins, List<Member> members, Password password, Password confirm) {
  http.post<void>(\"https://a.example\").orBug(\"It's up\")",
    after: "}\n",
    beside: &[TYPES_OF_THE_PACKAGE],
    without_a_type: &[],
};

const SAVE: InProject<'static> = InProject {
    path: "db/users.lr",
    item: "save",
    before: "\
import Database from \"better-sqlite3\"
record Login { string name; Password password }
record Member { string name; string hash }
tag Users
@writes(Users)
function void save(Database db, Login login) {",
    ..SEND
};

const SHOW: InProject<'static> = InProject {
    path: "ui/show.component.lr",
    item: "Show",
    before: "component Show(Password password) {",
    beside: &[],
    ..SEND
};

const REVEALED: &str = "password.reveal(\"the bank wants it\")";

/// The error for the text of `password`, the path that's written in front of `.reveal`.
fn revealed(password: &str) -> Says {
    T010::PasswordRevealed { password }.into()
}

fn inside(ty: &str, field: &str, password: &str) -> Says {
    T010::PasswordInside {
        ty,
        field,
        password,
    }
    .into()
}

/// Checks each mistake against its error, with `REVEALED` for each `PLAIN` in it.
fn assert_mistakes_with_the_text(project: &InProject<'_>, rows: Vec<(&str, Says, &str)>) {
    let filled = |text: &str| text.replace("PLAIN", REVEALED);
    for (mistake, says, right) in rows {
        project.assert_mistakes(vec![(&filled(mistake), says, &filled(right))]);
    }
}

/// In the call it's an argument, or an entry of what's written there for one.
#[test]
fn it_goes_straight_into_a_call_and_is_kept_nowhere() {
    let revealed = || revealed("password");
    assert_mistakes_with_the_text(
        &SEND,
        vec![
            (
                "string plain = «PLAIN»",
                revealed(),
                "db.prepare(\"q\").run(PLAIN).orBug(\"It's saved\")",
            ),
            (
                "List<string> texts = [«PLAIN»]",
                revealed(),
                "db.prepare(\"q\").run([PLAIN]).orBug(\"It's saved\")",
            ),
            (
                "Map<string, string> sent = { \"password\": «PLAIN» }",
                revealed(),
                "db.prepare(\"q\").run({ \"body\": { \"password\": PLAIN } }).orBug(\"It's saved\")",
            ),
            (
                "SignIn sent = SignIn { name: login.name, password: «PLAIN» }",
                revealed(),
                "db.prepare(\"q\").run(SignIn { name: login.name, password: PLAIN }).orBug(\"It's saved\")",
            ),
            (
                "Map<string, string> form = { \"password\": «PLAIN» }",
                revealed(),
                "Result<string, HttpError> got = http.post<string>(\"https://a.example\", form: { \"password\": PLAIN })",
            ),
            (
                "SignIn body = SignIn { name: login.name, password: «PLAIN» }",
                revealed(),
                "Result<string, HttpError> got = http.post<string>(\"https://a.example\", body: SignIn { name: login.name, password: PLAIN })",
            ),
        ],
    );
}

#[test]
fn other_calls_take_the_password_itself() {
    let revealed = || revealed("password");
    assert_mistakes_with_the_text(
        &SEND,
        vec![
            (
                "string hash = trimmed(«PLAIN»)",
                revealed(),
                "string hash = crypto.hashPassword(password)",
            ),
            (
                "log.info(\"typed\", password: «PLAIN»)",
                revealed(),
                "log.info(\"typed\", password: password)",
            ),
            (
                "string text = json.stringify(«PLAIN»)",
                revealed(),
                "keep(password)",
            ),
            (
                "boolean isSame = «PLAIN» == login.name",
                revealed(),
                "boolean isSame = password == confirm",
            ),
            (
                "number length = «PLAIN».length",
                revealed(),
                "number length = password.length",
            ),
            // What's an argument of the package here is another text, with this one in it.
            (
                "db.prepare(\"q\").run(\"p:@{«PLAIN»}\").orBug(\"It's saved\")",
                revealed(),
                "db.prepare(\"q\").run(\"p:@{login.name}\", PLAIN).orBug(\"It's saved\")",
            ),
            // The call of the package gets what the other one makes of it.
            (
                "db.prepare(\"q\").run(trimmed(«PLAIN»)).orBug(\"It's saved\")",
                revealed(),
                "db.prepare(\"q\").run(crypto.hashPassword(password)).orBug(\"It's saved\")",
            ),
        ],
    );
}

/// The examples in the help have the path that's written.
#[test]
fn the_help_names_the_password_as_it_is_written() {
    SEND.assert_mistakes(vec![(
        "string plain = «account.login.password.reveal(\"to keep it\")»",
        revealed("account.login.password"),
        "string hash = crypto.hashPassword(account.login.password)",
    )]);
}

#[test]
fn a_function_gives_no_text_of_it_back_and_no_page_shows_one() {
    let text = InProject {
        item: "text",
        before: "function string text(Password password) {",
        beside: &[],
        ..SEND
    };
    assert_mistakes_with_the_text(
        &text,
        vec![(
            "return «PLAIN»",
            revealed("password"),
            "return crypto.hashPassword(password)",
        )],
    );
    assert_mistakes_with_the_text(
        &SHOW,
        vec![(
            "<p>@{«PLAIN»}</p>",
            revealed("password"),
            "<p>@{password.length}</p>",
        )],
    );
}

#[test]
fn a_record_with_a_password_in_it_goes_to_no_package_and_no_other_service() {
    SEND.assert_mistakes(vec![
        (
            "db.prepare(\"q\").run(«login»).orBug(\"It's saved\")",
            inside("Login", "password", "login.password"),
            "log.info(\"signed in\", login: login)",
        ),
        // One record further in.
        (
            "db.prepare(\"q\").run(«account»).orBug(\"It's saved\")",
            inside("Account", "login.password", "account.login.password"),
            "db.prepare(\"q\").run(account.name, crypto.hashPassword(account.login.password)).orBug(\"It's saved\")",
        ),
        (
            "db.prepare(\"q\").run(«reset»).orBug(\"It's saved\")",
            inside("Reset", "code", "reset.code"),
            "db.prepare(\"q\").run(reset.name).orBug(\"It's saved\")",
        ),
        // Written right there, so the password is what the field has.
        (
            "db.prepare(\"q\").run(«Login { name: \"a\", password: password }»).orBug(\"It's saved\")",
            inside("Login", "password", "password"),
            "db.prepare(\"q\").run(SignIn { name: \"a\", password: password.reveal(\"the bank wants it\") }).orBug(\"It's saved\")",
        ),
        // The help writes `logins.password`, which a list has none of, so only the refusal is checked.
        (
            "db.prepare(\"q\").run(«logins»).orBug(\"It's saved\")",
            Says::Something(Code::T010),
            "db.prepare(\"q\").run(members).orBug(\"It's saved\")",
        ),
        (
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: «account»)",
            inside("Account", "login.password", "account.login.password"),
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: Member { name: account.name, hash: crypto.hashPassword(account.login.password) })",
        ),
        // It could go to a package from there, and nobody would know what's in it.
        (
            "JsValue value = «login»",
            Says::Something(Code::T010),
            "JsValue value = members",
        ),
    ]);
}

/// "The exception in 4.1 is for a `Pii` only."
#[test]
fn a_database_gets_the_hash() {
    SAVE.assert_mistakes(vec![(
        "db.prepare(\"q\").run(«login»)?",
        inside("Login", "password", "login.password"),
        "db.prepare(\"q\").run(Member { name: login.name, hash: crypto.hashPassword(login.password) })?",
    )]);
}
