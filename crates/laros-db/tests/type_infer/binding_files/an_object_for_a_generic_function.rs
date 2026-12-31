//! `enqueue({ name: "welcome", data: user.email })`, where the function has a type parameter that the object says: the
//! object is checked wherever the call's `Result` goes. A mistake without an error there would let personal data and
//! passwords out.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T015};

use crate::programs::{Program, does_not_fit, wrong_errors};
use crate::rows_in_a_project::InProject;

const QUEUE: &str = r#"
export interface Job<T> { name: string; data: T; attempts?: number }
export function enqueue<T>(job: Job<T>): Promise<void> { return Promise.resolve(); }
export function insert<T>(job: Job<T>): Promise<number> { return Promise.resolve(1); }
export function kept<T>(job: Job<T>): T { return job.data; }
export function copied<T>(job: Job<T>): Job<T> { return job; }
export function note<T>(job: Job<T>): void {}
export function made<T>(job: Job<T>): Promise<{ id: number }> { return Promise.resolve({ id: 1 }); }
export function several<T>(job: Job<T>): { id: number }[] { return []; }
export function found<T>(job: Job<T>): { id: number } | undefined { return undefined; }
export function anything<T>(job: Job<T>): unknown { return 1; }
export function when<T>(job: Job<T>): Date { return new Date(); }
export function addAll<T>(jobs: Job<T>[]): Promise<void> { return Promise.resolve(); }
export function both<T>(first: Job<T>, then: Job<T>): Promise<void> { return Promise.resolve(); }
export function later<T>(plan: { job: Job<T>; at: number }): Promise<void> { return Promise.resolve(); }
export function state<T>(job: Job<T>): "waiting" | "done" { return "done"; }
export function count<T>(job: Job<T>): number { return 1; }
/** @nothrow */
export function quiet<T>(job: Job<T>): void {}
export class Queue {
  add<T>(job: Job<T>): Promise<void> { return Promise.resolve(); }
  static start<T>(job: Job<T>): Queue { return new Queue(); }
}
export class Batch<T> {
  constructor(job: Job<T>) {}
  then(job: Job<T>): Batch<T> { return this; }
}
"#;

const DECLARATIONS: &str = "\
import { Job, Queue, Batch, enqueue, insert, kept, copied, note, count, quiet } from \"~/bindings/queue.ts\"
import { made, several, found, anything, when, state, addAll, both, later } from \"~/bindings/queue.ts\"
import * as queues from \"~/bindings/queue.ts\"
record User { string id; string name; Pii<string> email }
record Login { string name; Password password }
union Broken = Lost
record Made { number id }
record Sender { string name }
union State = Waiting | Done
function void show(Result<number, JsError> it) { log.info(\"shown\", ok: it is Ok) }
function void showNumber(number it) { log.info(\"shown\", id: it) }";

/// A row is a whole function `work`.
const WORK: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: DECLARATIONS,
    after: "",
    beside: &[("bindings/queue.ts", QUEUE)],
    without_a_type: &[],
};

/// A row is a part of a component.
const SEND: InProject<'static> = InProject {
    path: "ui/send.component.lr",
    item: "Send",
    before: "\
import { Job, Queue, enqueue, insert, count, note } from \"~/bindings/queue.ts\"
import { placeOf } from \"~/lib/places.server\"
import { User, Login, Sender } from \"~/lib/people\"
component Send(User user, Login login) {",
    after: "  <p>Sent</p>\n}\n",
    beside: &[
        ("bindings/queue.ts", QUEUE),
        (
            "lib/people.lr",
            "\
record User { string id; string name; Pii<string> email }
record Login { string name; Password password }
record Sender { string name }
",
        ),
        (
            "lib/places.server.lr",
            "@public\n@reads()\nexpose function number placeOf(number at) { return at }\n",
        ),
    ],
    without_a_type: &[],
};

/// The mistakes that an object can have, each with its error, and the right object that looks most like it. The `job` is
/// its type, as far as it's known at a field.
fn mistakes(job: &'static str) -> Vec<(&'static str, Message, &'static str)> {
    let right = "{ name: \"welcome\", data: user.id }";
    vec![
        (
            "{ name: \"welcome\", data: «user.email» }",
            T010::LabelNeedsReveal { inner: "string" }.into(),
            right,
        ),
        (
            "{ name: \"welcome\", data: «login.password» }",
            T010::PasswordLeaves {}.into(),
            "{ name: \"welcome\", data: login.name }",
        ),
        // In a field without a type parameter.
        (
            "{ name: «user.email», data: user.id }",
            T010::LabelNeedsReveal { inner: "string" }.into(),
            "{ name: user.name, data: user.id }",
        ),
        (
            "{ «nam»: \"welcome\", data: user.id }",
            T015::NearField {
                record: job,
                field: "nam",
                near: "name",
            }
            .into(),
            right,
        ),
        (
            "{ name: \"welcome\", data: user.id, attempts: «\"three\"» }",
            does_not_fit("string", "number"),
            "{ name: \"welcome\", data: user.id, attempts: 3 }",
        ),
        (
            "«{ data: user.id }»",
            T015::MissingField {
                record: "Job<string>",
                field: "name",
            }
            .into(),
            right,
        ),
    ]
}

/// Those of a record and a list that hold personal data. They fit where nothing but the object says the type parameter.
fn mistakes_inside_a_value() -> Vec<(&'static str, Message, &'static str)> {
    vec![
        (
            "{ name: \"welcome\", data: «user» }",
            T010::LabelInside {
                ty: "User",
                label: "Pii<string>",
                field: "email",
            }
            .into(),
            "{ name: \"welcome\", data: Sender { name: user.name } }",
        ),
        (
            "{ name: \"welcome\", data: [«user.email»] }",
            T010::LabelNeedsReveal { inner: "string" }.into(),
            "{ name: \"welcome\", data: [user.id] }",
        ),
    ]
}

/// Checks the `mistakes` on each of the `ways`, with the object at the `§`.
#[track_caller]
fn assert_on_each_way(project: &InProject<'_>, ways: &[&str], mistakes: &[(&str, Message, &str)]) {
    let rows: Vec<_> = ways
        .iter()
        .flat_map(|way| {
            mistakes.iter().map(|(wrong, says, right)| {
                (
                    way.replace('§', wrong),
                    says.clone(),
                    way.replace('§', right),
                )
            })
        })
        .collect();
    let rows = rows
        .iter()
        .map(|(wrong, says, right)| (wrong.as_str(), says.clone().into(), right.as_str()));
    project.assert_mistakes(rows.collect());
}

/// Checks every mistake on each of the `ways`, where only the object says what the type parameter is.
#[track_caller]
fn assert_checked_on_each_way(project: &InProject<'_>, ways: &[&str]) {
    let mut mistakes = mistakes("Job");
    mistakes.extend(mistakes_inside_a_value());
    assert_on_each_way(project, ways, &mistakes);
}

/// `work` with a body in which something fails.
macro_rules! fails {
    ($body:literal) => {
        concat!(
            "function Result<void, JsError> work(User user, Login login, Queue queue) {\n  ",
            $body,
            "\n}"
        )
    };
}

/// `work` with a body that decides about each failure itself.
macro_rules! never_fails {
    ($body:literal) => {
        concat!(
            "function void work(User user, Login login, List<User> users) {\n  ",
            $body,
            "\n}"
        )
    };
}

#[test]
fn it_is_checked_wherever_the_result_of_the_call_goes() {
    assert_checked_on_each_way(
        &WORK,
        &[
            fails!("return enqueue(§)"),
            fails!("enqueue(§)?\n  return Ok()"),
            fails!("Result<void, JsError> sent = enqueue(§)\n  return sent"),
            fails!("mut Result<void, JsError> sent = Ok()\n  sent = enqueue(§)\n  return sent"),
            fails!("number id = insert(§)?\n  showNumber(id)\n  return Ok()"),
            fails!("Result<number, JsError> id = insert(§)\n  show(id)\n  return Ok()"),
            fails!("return if (user.id == \"\") Ok() else enqueue(§)"),
            fails!("return match (user.id) { \"\" => Ok(); _ => enqueue(§) }"),
            fails!("showNumber(insert(§)?)\n  return Ok()"),
            "function Result<number, JsError> work(User user, Login login) { return Ok(insert(§)?) }",
            "function Result<number, JsError> work(User user, Login login) { return insert(§).map((number id) => id + 1) }",
            "function Result<string, JsError> work(User user, Login login) { return copied(§).name }",
            never_fails!("enqueue(§).orBug(\"it's small\")"),
            never_fails!(
                "List<Result<number, JsError>> all = [insert(§)]\n  showNumber(all.length)"
            ),
            never_fails!("number id = insert(§).orBug(\"it's small\")\n  showNumber(id)"),
            never_fails!("showNumber(insert(§).orBug(\"it's small\"))"),
            never_fails!("show(insert(§))"),
            never_fails!(
                "match (insert(§)) { Ok(id) => showNumber(id); Err(e) => log.info(\"failed\", why: e.message) }"
            ),
            never_fails!("if (insert(§) is Ok) { log.info(\"done\") }"),
            never_fails!(
                "List<Result<number, JsError>> all = users.map((User one) => insert(§))\n  showNumber(all.length)"
            ),
            // It can't throw, so it gives no `Result`.
            never_fails!("quiet(§)"),
            "function Result<void, Broken> work(User user, Login login) {\n  return enqueue(§).mapError((JsError e) => Lost)\n}",
            "function Result<void, Broken> work(User user, Login login) {\n  enqueue(§).mapError((JsError e) => Lost)?\n  return Ok()\n}",
        ],
    );
}

/// What the call gives is worked out from the object too, and the other way round.
#[test]
fn it_is_checked_where_the_result_has_its_type_parameter() {
    assert_on_each_way(
        &WORK,
        &[
            "function Result<string, JsError> work(User user, Login login) { return kept(§) }",
            "function Result<Job<string>, JsError> work(User user, Login login) { return copied(§) }",
            "function Result<Batch<string>, JsError> work(User user, Login login) { return Batch(§) }",
            "function Result<Batch<string>, JsError> work(User user, Login login, Batch<string> batch) { return batch.then(§) }",
            fails!("string id = kept(§)?\n  log.info(\"kept\", id: id)\n  return Ok()"),
            fails!(
                "Job<string> job = copied(§)?\n  log.info(\"copied\", data: job.data)\n  return Ok()"
            ),
            fails!("Batch<string> batch = Batch(§)?\n  return Ok()"),
        ],
        &mistakes("Job<string>"),
    );
}

/// What the package gives is another type than the expected one, and is read as that.
#[test]
fn it_is_checked_where_the_result_is_read_as_a_type_of_yours() {
    assert_checked_on_each_way(
        &WORK,
        &[
            "function Result<Made, JsError> work(User user, Login login) { return made(§) }",
            fails!("Made it = made(§)?\n  showNumber(it.id)\n  return Ok()"),
            fails!(
                "Result<Made, JsError> it = made(§)\n  log.info(\"made\", ok: it is Ok)\n  return Ok()"
            ),
            never_fails!("Made it = made(§).orBug(\"it's small\")\n  showNumber(it.id)"),
            "function Result<List<Made>, JsError> work(User user, Login login) { return several(§) }",
            "function Result<Made?, JsError> work(User user, Login login) { return found(§) }",
            fails!("Made? it = found(§)?\n  showNumber(it?.id ?? 0)\n  return Ok()"),
            "function Result<Made, JsError> work(User user, Login login) { return anything(§) }",
            fails!("Made it = anything(§)?\n  showNumber(it.id)\n  return Ok()"),
            "function Result<Instant, JsError> work(User user, Login login) { return when(§) }",
            "function Result<State, JsError> work(User user, Login login) { return state(§) }",
        ],
    );
}

#[test]
fn it_is_checked_whatever_is_called() {
    assert_checked_on_each_way(
        &WORK,
        &[
            fails!("return queue.add(§)"),
            fails!("queue.add(§)?\n  return Ok()"),
            fails!("return queues.enqueue(§)"),
            fails!("queues.enqueue(§)?\n  return Ok()"),
            fails!("Queue other = Queue.start(§)?\n  return other.add({ name: \"\", data: 1 })"),
            // One decision for the whole chain.
            fails!("return Queue.start(§).add({ name: \"\", data: 1 })"),
            fails!("return Queue.start({ name: \"\", data: 1 }).add(§)"),
        ],
    );
}

#[test]
fn it_is_checked_wherever_it_stands_in_the_argument() {
    assert_checked_on_each_way(
        &WORK,
        &[
            fails!("return addAll([§])"),
            fails!("return later({ at: 1, job: § })"),
            fails!("return enqueue(job: §)"),
        ],
    );
    // Behind another object that says the type parameter.
    let mut mistakes = mistakes("Job<string>");
    assert_on_each_way(
        &WORK,
        &[
            fails!("return addAll([{ name: \"a\", data: \"b\" }, §])"),
            fails!("return both({ name: \"a\", data: \"b\" }, §)"),
        ],
        &mistakes,
    );
    // In a branch, a `Password` is another type than the text of the first one.
    mistakes[1].1 = does_not_fit("Password", "string");
    assert_on_each_way(
        &WORK,
        &[
            fails!("return enqueue(if (user.id == \"\") { name: \"a\", data: \"b\" } else §)"),
            fails!(
                "return enqueue(match (user.id) { \"\" => { name: \"a\", data: \"b\" }; _ => § })"
            ),
        ],
        &mistakes,
    );
}

/// An error about the call hides none about what goes into it. The other way round, a `Pii` that the call gives says
/// nothing about what may go in.
#[test]
fn it_is_checked_where_the_call_does_not_fit_its_place_or_gives_a_label() {
    let row = "function string work(Login login) { return «insert({ name: \"welcome\", data: «login.password» })» }";
    let marked = format!("{DECLARATIONS}\n{row}\n");
    let program = Program {
        path: WORK.path,
        item: WORK.item,
        source: &marked,
        beside: WORK.beside,
    };
    let says = [
        does_not_fit("Result<number, JsError>", "string").into(),
        T010::PasswordLeaves {}.into(),
    ];
    assert_eq!(wrong_errors(program, &says), None, "{row}");
    WORK.assert_mistakes(vec![(
        "function Result<Pii<string>, JsError> work(User user) { return kept({ name: \"a\", data: «user.email» }) }",
        T010::LabelNeedsReveal { inner: "string" }.into(),
        "function Result<Pii<string>, JsError> work(User user) { return kept({ name: \"a\", data: user.id }) }",
    )]);
}

/// "Where nothing could be done about a throw, there's no decision to make" (Guide → Modules and npm packages), so these
/// give a value and no `Result`, or an `Async`.
#[test]
fn it_is_checked_in_a_component_too() {
    assert_checked_on_each_way(
        &SEND,
        &[
            "<button on:click=@{() => note(§)}>Send</button>",
            "<button on:click=@{() => {\n  note(§)\n  note({ name: \"\", data: 1 })\n}}>Send</button>",
            "effect { note(§) }",
            "effect { note({ name: \"\", data: 1 }) } cleanup { note(§) }",
            "every(5s) { note(§) }",
            "function void send() { note(§) }",
            "mount number at = count(§)",
            "mount Async<void, JsError> sent = enqueue(§)",
            "mount Async<number, JsError> id = insert(§)",
            "Action<void, void, JsError> send = action(() => enqueue(§))",
            "Action<void, number, JsError> send = action(() => insert(§))",
            "derived number at = count(§).orBug(\"it only counts\")",
            "derived number at = await placeOf(count(§).orBug(\"it only counts\"))",
        ],
    );
}
