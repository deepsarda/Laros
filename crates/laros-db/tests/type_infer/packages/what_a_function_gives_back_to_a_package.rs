//! `wrap("user", () => user)`, where the package calls the function and gets the `User`. What a function gives back
//! leaves the app as an argument does, by the "one rule for every way out of your app: a `Pii` or a `Password` given to a
//! package or another service needs `reveal` with a reason, written at that call" (API reference → 4. Sensitive data).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T010;

use crate::programs::{Program, Says, does_not_fit, wrong_errors};
use crate::rows_in_a_project::InProject;

use super::calls_in_a_database_file::DB;

const JOBS: &str = r#"
export interface Options { key: string; load: () => unknown }
export interface Loader { load(): unknown }
export interface Done { (value: string): unknown }
export interface Saver { save(): void | Promise<void> }
export type Make = () => unknown;
export function run(make: () => unknown): Promise<void> { return Promise.resolve(); }
export function runAny(make: () => any): Promise<void> { return Promise.resolve(); }
export function runLater(make: () => Promise<unknown>): Promise<void> { return Promise.resolve(); }
export function runEither(make: () => unknown | Promise<unknown>): Promise<void> { return Promise.resolve(); }
export function runText(make: () => string): Promise<void> { return Promise.resolve(); }
export function runVoid(make: () => void): Promise<void> { return Promise.resolve(); }
export function closes(make: () => void | Promise<void>): Promise<void> { return Promise.resolve(); }
export function maybe(make?: () => unknown): Promise<void> { return Promise.resolve(); }
export function each(items: string[], by: (item: string) => unknown): Promise<void> { return Promise.resolve(); }
export function wrap<T>(key: string, make: () => T): Promise<T> { return Promise.resolve(make()); }
export function wrapLater<T>(key: string, make: () => Promise<T>): Promise<T> { return make(); }
export function wrapEither<T>(key: string, make: () => T | Promise<T>): Promise<T> { return Promise.resolve(make()); }
export function mapped<T, R>(items: T[], by: (item: T) => R): Promise<R[]> { return Promise.resolve([]); }
export function start(options: Options): Promise<void> { return Promise.resolve(); }
export function handlers(all: { [name: string]: () => unknown }): Promise<void> { return Promise.resolve(); }
export function loader(it: Loader): Promise<void> { return Promise.resolve(); }
export function saver(it: Saver): Promise<void> { return Promise.resolve(); }
export function many(makes: (() => unknown)[]): Promise<void> { return Promise.resolve(); }
export function maker(make: () => () => unknown): Promise<void> { return Promise.resolve(); }
export function named(make: Make): Promise<void> { return Promise.resolve(); }
export function done(on: Done): Promise<void> { return Promise.resolve(); }
export class Job {
  constructor(run: () => unknown) {}
  on(name: string, run: () => unknown): Promise<void> { return Promise.resolve(); }
}
"#;

/// A row is a whole function `work`.
const WORK: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { Options, run, runAny, runLater, runEither, runText, runVoid, closes, maybe, each, wrap, wrapLater } from \"~/bindings/jobs.ts\"
import { wrapEither, mapped, start, handlers, loader, saver, many, maker, named, done, Job } from \"~/bindings/jobs.ts\"
record Row { string id; number age }
record User { string id; Pii<string> email }
record Login { string name; Password password }
function Pii<string> emailOf() { return \"asha@b.c\" }
function string nameOf() { return \"Asha\" }
function void clear() { }",
    after: "",
    beside: &[("bindings/jobs.ts", JOBS)],
    without_a_type: &[],
};

/// `work` with a call of the package that gives nothing.
macro_rules! runs {
    ($call:literal) => {
        concat!(
            "function Result<void, JsError> work(Row row, User user, Login login, Job job, List<string> names, List<User> users, List<Login> logins) { return ",
            $call,
            " }"
        )
    };
}

/// The same with one that gives something.
macro_rules! gives {
    ($call:literal) => {
        concat!(
            "function void work(Row row, User user, Login login, Job job, List<string> names, List<User> users, List<Login> logins) { log.info(\"done\", ok: ",
            $call,
            " is Ok) }"
        )
    };
}

/// What may not leave the app: a `Pii`, a `Password`, and a record that holds one. Beside each is what may.
fn mistakes() -> [(&'static str, Message, &'static str); 4] {
    let label = T010::LabelNeedsReveal { inner: "string" };
    let inside = T010::LabelInside {
        ty: "User",
        label: "Pii<string>",
        field: "email",
    };
    let password_inside = T010::PasswordInside {
        ty: "Login",
        field: "password",
        password: "login.password",
    };
    [
        ("«user.email»", label.into(), "user.id"),
        (
            "«login.password»",
            T010::PasswordLeaves {}.into(),
            "login.name",
        ),
        ("«user»", inside.into(), "row"),
        ("«login»", password_inside.into(), "login.name"),
    ]
}

/// Checks each of the `mistakes` at the `§` of each of the `ways`.
#[track_caller]
fn assert_rows(project: &InProject<'_>, ways: &[&str], mistakes: &[(&str, Message, &str)]) {
    let mut rows = Vec::new();
    for way in ways {
        for (wrong, says, right) in mistakes {
            rows.push((way.replace('§', wrong), says, way.replace('§', right)));
        }
    }
    let rows = rows
        .iter()
        .map(|(wrong, says, right)| (wrong.as_str(), Says::from((*says).clone()), right.as_str()));
    project.assert_mistakes(rows.collect());
}

#[track_caller]
fn assert_checked_in(ways: &[&str]) {
    assert_rows(&WORK, ways, &mistakes());
}

#[test]
fn a_package_that_takes_anything_back_gets_no_personal_data_and_no_password() {
    assert_checked_in(&[
        runs!("run(() => §)"),
        runs!("runAny(() => §)"),
        runs!("runLater(() => §)"),
        runs!("runEither(() => §)"),
        runs!("maybe(() => §)"),
        runs!("each(names, (string one) => §)"),
        runs!("run(make: () => §)"),
    ]);
}

/// The type parameter would be a `Pii<string>`, a `User` and so on, and the package holds it all the same.
#[test]
fn a_type_parameter_takes_none_either() {
    assert_checked_in(&[
        gives!("wrap(\"k\", () => §)"),
        gives!("wrapLater(\"k\", () => §)"),
        gives!("wrapEither(\"k\", () => §)"),
        gives!("mapped(names, (string one) => §)"),
    ]);
    // Where what comes back has the label too.
    WORK.assert_mistakes(vec![
        (
            "function Result<Pii<string>, JsError> work(User user) { return wrap(\"k\", () => «user.email») }",
            T010::LabelNeedsReveal { inner: "string" }.into(),
            "function Result<Pii<string>, JsError> work(User user) { return wrap(\"k\", () => user.id) }",
        ),
        (
            "function Result<Pii<string>, JsError> work(User user) { Pii<string> email = wrapLater(\"k\", () => «user.email»)?\n  return Ok(email) }",
            T010::LabelNeedsReveal { inner: "string" }.into(),
            "function Result<Pii<string>, JsError> work(User user) { Pii<string> email = wrapLater(\"k\", () => user.id)?\n  return Ok(email) }",
        ),
    ]);
}

#[test]
fn it_is_checked_wherever_the_package_takes_the_function() {
    assert_checked_in(&[
        // In a field, with the name of the type and without it.
        runs!("start({ key: \"a\", load: () => § })"),
        runs!("start(Options { key: \"a\", load: () => § })"),
        runs!("handlers({ a: () => 1, b: () => § })"),
        runs!("loader({ load: () => § })"),
        runs!("many([() => 1, () => §])"),
        // A function that gives a function.
        runs!("maker(() => () => §)"),
        // The type of the function has a name.
        runs!("named(() => §)"),
        runs!("done((string at) => §)"),
        gives!("Job(() => §)"),
        runs!("job.on(\"a\", () => §)"),
    ]);
}

#[test]
fn it_is_checked_wherever_the_function_gives_it() {
    assert_checked_in(&[
        runs!("run(() => {\n  return §\n})"),
        runs!("run(() => {\n  if (user.id == \"\") { return § }\n  return 1\n})"),
        runs!("run(() => {\n  if (user.id == \"\") { return 1 }\n  return §\n})"),
        runs!("run(() => if (user.id == \"\") 1 else §)"),
        runs!("run(() => match (user.id) { \"\" => 1; _ => § })"),
        // One of them, or nothing: a `null` holds nothing personal.
        runs!("run(() => if (user.id == \"\") § else null)"),
        runs!("run(() => match (user.id) { \"\" => null; _ => § })"),
        runs!("run(() => {\n  if (user.id == \"\") { return null }\n  return §\n})"),
        gives!("wrap(\"k\", () => if (user.id == \"\") § else null)"),
        gives!("wrap(\"k\", () => {\n  if (user.id == \"\") { return null }\n  return §\n})"),
        runs!("run(() => [1, §])"),
        runs!("run(() => { \"a\": 1, \"b\": § })"),
        gives!("wrap(\"k\", () => {\n  clear()\n  return §\n})"),
    ]);
    WORK.assert_mistakes(vec![(
        runs!("run(() => «\"Hi @{user.email}\"»)"),
        T010::LabelNeedsReveal { inner: "string" }.into(),
        runs!("run(() => \"Hi @{user.id}\")"),
    )]);
    // One error hides none behind it.
    let row = runs!(
        "run(() => {\n  if (user.id == \"\") { return «user.email» }\n  return «login.password»\n})"
    );
    let source = format!("{}\n{row}\n", WORK.before);
    let program = Program {
        path: WORK.path,
        item: WORK.item,
        source: &source,
        beside: WORK.beside,
    };
    let says = [
        T010::LabelNeedsReveal { inner: "string" }.into(),
        T010::PasswordLeaves {}.into(),
    ];
    assert_eq!(wrong_errors(program, &says), None, "{row}");
}

/// A cache of what the `users` have: the error is at the whole value, as it is for an argument.
#[test]
fn what_a_lambda_works_out_is_checked_too() {
    let label = |ty| T010::LabelInside {
        ty,
        label: "Pii<string>",
        field: "email",
    };
    let worked_out = [
        (
            "«users.map((User one) => one.email)»",
            does_not_fit("List<Pii<string>>", "List<string>"),
            "users.map((User one) => one.id)",
        ),
        (
            "«users.map((User one) => one)»",
            label("List<User>").into(),
            "users.map((User one) => Row { id: one.id, age: 1 })",
        ),
        (
            "«logins.map((Login one) => one.password)»",
            T010::PasswordLeaves {}.into(),
            "logins.map((Login one) => one.name)",
        ),
        (
            "«users.filter((User one) => one.id != \"\")»",
            label("List<User>").into(),
            "names.filter((string one) => one != \"\")",
        ),
        ("«users.first»", label("User?").into(), "names.first"),
        (
            "«user.email.toLowerCase()»",
            T010::LabelNeedsReveal { inner: "string" }.into(),
            "user.id.toLowerCase()",
        ),
    ];
    assert_rows(
        &WORK,
        &[
            runs!("run(() => §)"),
            runs!("runLater(() => {\n  clear()\n  return §\n})"),
            runs!("start({ key: \"a\", load: () => § })"),
            gives!("wrap(\"k\", () => §)"),
        ],
        &worked_out,
    );
}

/// Nothing says what it gives but its type, so the error is at the name.
#[test]
fn a_function_handed_on_by_its_name_is_checked_too() {
    let handed = InProject {
        before: "\
import { run, runLater, wrap, start, many, each, Job } from \"~/bindings/jobs.ts\"
record User { string id; Pii<string> email }
record Login { string name; Password password }
function Pii<string> emailOf() { return \"asha@b.c\" }
function User userOf() { return User { id: \"a\", email: \"asha@b.c\" } }
function string nameOf() { return \"Asha\" }
function Pii<string> mailOf(string name) { return \"asha@b.c\" }
function string greeting(string name) { return \"Hi @{name}\" }",
        ..WORK
    };
    let label = || does_not_fit("() => Pii<string>", "() => string");
    let of_a_user = T010::LabelInside {
        ty: "() => User",
        label: "Pii<string>",
        field: "email",
    };
    let of_a_login = T010::PasswordInside {
        ty: "Login",
        field: "password",
        password: "login.password",
    };
    let functions = [
        ("«emailOf»", label(), "nameOf"),
        ("«userOf»", of_a_user.into(), "nameOf"),
        // One that's in a variable.
        ("«email»", label(), "name"),
        ("«password»", T010::PasswordLeaves {}.into(), "name"),
        ("«login»", of_a_login.into(), "name"),
    ];
    let ways = [
        "run(§)",
        "runLater(§)",
        "wrap(\"k\", §)",
        "start({ key: \"a\", load: § })",
        "many([nameOf, §])",
        "Job(§)",
    ];
    let ways = ways.map(|call| {
        format!(
            "function void work(() => Pii<string> email, () => Password password, () => Login login, () => string name) {{ log.info(\"done\", ok: {call} is Ok) }}"
        )
    });
    assert_rows(&handed, &ways.each_ref().map(String::as_str), &functions);
    handed.assert_mistakes(vec![(
        "function Result<void, JsError> work(List<string> names) { return each(names, «mailOf») }",
        does_not_fit("(string) => Pii<string>", "(string) => string").into(),
        "function Result<void, JsError> work(List<string> names) { return each(names, greeting) }",
    )]);
}

/// The advice of both errors, followed.
#[test]
fn a_reason_lets_it_out() {
    WORK.assert_right(&[
        runs!("run(() => user.email.reveal(\"The bill goes there\"))"),
        runs!("run(() => login.password.reveal(\"It signs in there\"))"),
        runs!("runText(() => login.password.reveal(\"It signs in there\"))"),
        runs!("start({ key: \"a\", load: () => login.password.reveal(\"It signs in there\") })"),
        gives!("wrap(\"k\", () => user.email.reveal(\"The bill goes there\"))"),
        gives!("wrap(\"k\", () => login.password.reveal(\"It signs in there\"))"),
    ]);
}

/// The everyday callbacks: a handler, a cache and what a package runs later.
#[test]
fn a_function_that_gives_nothing_personal_is_right() {
    WORK.assert_right(&[
        // It gives nothing.
        runs!("run(() => {})"),
        runs!("run(() => clear())"),
        runs!("run(() => log.info(\"done\"))"),
        runs!("run(() => {\n  if (user.id == \"\") { return }\n  clear()\n})"),
        runs!("run(() => match (user.id) { \"\" => clear(); _ => clear() })"),
        runs!("run(clear)"),
        runs!("runLater(() => clear())"),
        runs!("each(names, (string one) => log.info(\"seen\", name: one))"),
        runs!("handlers({ a: () => clear(), b: () => 1 })"),
        runs!("many([() => 1, () => \"a\", () => clear()])"),
        runs!("loader({ load: () => clear() })"),
        runs!("job.on(\"a\", () => clear())"),
        gives!("Job(() => clear())"),
        gives!("wrap(\"k\", () => clear())"),
        gives!("wrap(\"k\", () => {})"),
        // `() => void | Promise<void>`, the usual type of an `onClose`.
        runs!("closes(() => clear())"),
        runs!("closes(() => {})"),
        runs!("closes(() => log.info(\"closed\"))"),
        runs!("closes(clear)"),
        runs!("saver({ save: () => clear() })"),
        // The package throws away what it gives.
        runs!("runVoid(clear)"),
        runs!("runVoid(nameOf)"),
        runs!("runVoid(emailOf)"),
        // One that uses personal data, and keeps it.
        runs!("runVoid(() => log.info(\"seen\", email: user.email))"),
        runs!("run(() => user.email == \"\")"),
        // What it gives needs no one type.
        runs!("run(() => null)"),
        runs!("run(() => [])"),
        runs!("run(() => if (user.id == \"\") 1 else \"b\")"),
        runs!("run(() => {\n  if (user.id == \"\") { return \"a\" }\n  return 2\n})"),
        runs!("run(() => {\n  if (user.id == \"\") { return null }\n  return row\n})"),
        runs!("run(() => { \"a\": 1, \"b\": [\"c\", null] })"),
        // The package's own value, and a function handed on by its name.
        runs!("run(() => job)"),
        runs!("run(nameOf)"),
        // Another call of a package, which may fail.
        runs!("runLater(() => runText(() => \"a\"))"),
        gives!("wrapLater(\"k\", () => wrap(\"j\", () => user.id))"),
    ]);
}

/// "A `Pii` … except … given to a database package or its binding file" (API reference → 7.3 → Building a package's
/// object). A `Password` needs its reason there too.
#[test]
fn a_database_gets_personal_data_back_and_no_password() {
    let saves = "\
import Store from \"row-store\";
export function saveAll(store: Store, make: () => unknown): void { store.run(\"insert\", make()); }
export function saveText(store: Store, make: () => string): void { store.run(\"insert\", make()); }
export function saved<T>(store: Store, make: () => T): T { store.run(\"insert\", make()); return make(); }
";
    let mut beside = DB.beside.to_vec();
    beside.push(("bindings/saves.ts", saves));
    let stored = InProject {
        before: "\
import Store from \"row-store\"
import { saveAll, saveText, saved } from \"~/bindings/saves.ts\"
tag People
record Person { string name; Pii<string> email; Password password }
record Contact { string name; Pii<string> email }
Store store = Store(\"people.db\")
@writes(People)",
        beside: &beside,
        ..DB
    };
    stored.assert_mistakes(vec![
        (
            "function void load(Person who) { saveAll(store, () => «who.password»)? }",
            T010::PasswordLeaves {}.into(),
            "function void load(Person who) { saveAll(store, () => who.email)? }",
        ),
        (
            "function void load(Person who) { Password kept = saved(store, () => «who.password»)? }",
            T010::PasswordLeaves {}.into(),
            "function void load(Person who) { Pii<string> kept = saved(store, () => who.email)? }",
        ),
    ]);
    stored.assert_right(&[
        "function void load(Contact who) { saveAll(store, () => who)? }",
        "function void load(Contact who) { saveAll(store, () => [who.email])? }",
        "function void load(Contact who) { saveText(store, () => who.email)? }",
        "function void load(Person who) { saveAll(store, () => crypto.hashPassword(who.password))? }",
    ]);
}

/// A handler of a component's map or chart.
#[test]
fn a_handler_in_a_component_gives_none_either() {
    let page = InProject {
        path: "ui/page.component.lr",
        item: "Page",
        before: "\
import { run, wrap, Job } from \"~/bindings/jobs.ts\"
record User { string id; Pii<string> email }
component Page(User user) {
  mut number count = 0",
        after: "  <p>@{count}</p>\n}\n",
        ..WORK
    };
    let label = || Says::from(T010::LabelNeedsReveal { inner: "string" });
    page.assert_mistakes(vec![
        (
            "mount Job job = Job(() => «user.email»)",
            label(),
            "mount Job job = Job(() => count += 1)",
        ),
        (
            "mount Async<string, JsError> email = wrap(\"k\", () => «user.email»)",
            label(),
            "mount Async<string, JsError> email = wrap(\"k\", () => user.id)",
        ),
    ]);
}
