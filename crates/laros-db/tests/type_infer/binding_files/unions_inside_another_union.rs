//! `Status | "archived"`, where `Status` is `"open" | "closed"` of another binding file or of a package. To TypeScript
//! that's one union of three texts, so it's one here: a value of it may be a `Closed`, and a `Status` goes into it.

use laros_diagnostics::messages::{T010, T012, T025};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

use super::LIB;

const ORDERS: &str = r#"
import type { Reply } from "./events";
export type Status = "open" | "closed";
export type Maybe = "open" | "closed" | null;
export interface OrderCreated { type: "order.created"; id: string }
export interface OrderPaid { type: "order.paid"; amount: number }
export type OrderEvent = OrderCreated | OrderPaid;
export type Thread = "empty" | Reply[];
export function now(): Status { throw 1; }
export function order(): OrderEvent { throw 1; }
"#;

/// Unions with a union in them. Those called `near` have it from this file.
const EVENTS: &str = r#"
import type { Status, Maybe, OrderEvent, Thread } from "./orders";
import type { Tone, Sound } from "bell-kit";
type Near = "open" | "closed";
type NearEvent = { type: "order.created"; id: string } | { type: "order.paid"; amount: number };
export interface Joined { type: "joined"; who: string }
export interface Plain { who: string }
export type Every = OrderEvent | Joined;
export type Reply = "none" | Thread;
export function status(): Status | "archived" { throw 1; }
export function setStatus(to: Status | "archived"): void {}
export function near(): Near | "archived" { throw 1; }
export function setNear(to: Near | "archived"): void {}
export function maybe(): Maybe | "archived" { throw 1; }
export function setMaybe(to: Maybe | "archived"): void {}
export function tone(): Tone | "huge" { throw 1; }
export function setTone(to: Tone | "huge"): void {}
export function paint(options: { tone: Tone | "huge" }): void {}
export function event(): OrderEvent | Joined { throw 1; }
export function take(event: OrderEvent | Joined): void {}
export function nearEvent(): NearEvent | Joined { throw 1; }
export function sound(): Sound | Joined { throw 1; }
export function plain(): OrderEvent | Plain { throw 1; }
"#;

const BELL_KIT: &str = r#"{
  "name": "bell-kit",
  "exports": {
    ".": {
      "Tone": { "type": { "union": [{ "text": "small" }, { "text": "big" }] } },
      "Bell": { "type": { "named": { "name": "Bell" } } },
      "Horn": { "type": { "named": { "name": "Horn" } } },
      "Sound": { "type": { "union": [{ "named": { "name": "Bell" } }, { "named": { "name": "Horn" } }] } },
      "best": { "value": { "named": { "name": "best" } } }
    }
  },
  "types": {
    "Bell": { "fields": [{ "name": "type", "type": { "text": "bell" } }, { "name": "size", "type": "number" }] },
    "Horn": { "fields": [{ "name": "type", "type": { "text": "horn" } }, { "name": "why", "type": "string" }] },
    "best": { "calls": [{ "params": [], "returns": { "union": [{ "text": "small" }, { "text": "big" }] } }] }
  }
}"#;

/// A row is a whole function `show`.
const BOTH: InProject<'static> = InProject {
    before: "\
import { status, setStatus, near, setNear, maybe, setMaybe, tone, setTone, paint } from \"~/bindings/events.ts\"
import { event, take, nearEvent, sound, plain, Every, Plain, Reply } from \"~/bindings/events.ts\"
import { now, order, Status, OrderCreated, OrderPaid, Thread } from \"~/bindings/orders.ts\"
import { best } from \"bell-kit\"",
    beside: &[
        ("bindings/orders.ts", ORDERS),
        ("bindings/events.ts", EVENTS),
        (".laros/npm/bell-kit.json", BELL_KIT),
    ],
    ..LIB
};

const STATUS: &str = "\"open\" | \"closed\" | \"archived\"";

fn left_out(cases: &'static str, example: &'static str) -> Says {
    T025::LeftOut { cases, example }.into()
}

/// `show`, which gives the text that a `match` on what `call` gives has for it.
fn match_on(call: &str, arms: &str) -> String {
    format!(
        "function Result<string, JsError> show() {{\n string text = match ({call}()?) {{ {arms} }}\n return Ok(text) }}"
    )
}

#[test]
fn its_texts_are_cases_of_the_union_around_it() {
    let arms = "Open => \"a\"; Closed => \"b\"; Archived => \"c\"; Unlisted(text, _) => text";
    BOTH.assert_right(&[
        &match_on("status", arms),
        &match_on("near", arms),
        &match_on("maybe", &format!("null => \"\"; {arms}")),
        &match_on(
            "tone",
            "Small => \"a\"; Big => \"b\"; Huge => \"c\"; Unlisted(text, _) => text",
        ),
    ]);
    let right = &*match_on("status", arms);
    BOTH.assert_mistakes(vec![
        (
            "function Result<string, JsError> show() {
 string text = «match (status()?) { Open => \"a\"; Archived => \"c\"; Unlisted(text, _) => text }»
 return Ok(text) }",
            left_out("`Closed`", "Closed"),
            right,
        ),
        (
            "function Result<string, JsError> show() {
 string text = «match (status()?) { Open => \"a\"; Closed => \"b\"; Unlisted(text, _) => text }»
 return Ok(text) }",
            left_out("`Archived`", "Archived"),
            right,
        ),
    ]);
}

/// `show`, which gives what `call` does.
fn calls(call: &str) -> String {
    format!("function Result<void, JsError> show() {{ return {call} }}")
}

#[test]
fn a_value_of_it_goes_into_the_union_around_it() {
    let of_status = ["\"open\"", "Open", "\"archived\"", "Archived", "now()?"];
    for value in of_status {
        BOTH.assert_right(&[
            &calls(&format!("setStatus({value})")),
            &calls(&format!("setNear({value})")),
            &calls(&format!("setMaybe({value})")),
        ]);
    }
    BOTH.assert_right(&[
        &calls("setMaybe(null)"),
        &calls("setTone(\"small\")"),
        &calls("setTone(Huge)"),
        &calls("setTone(best()?)"),
        &calls("paint({ tone: \"small\" })"),
        &calls("paint({ tone: Huge })"),
    ]);
    BOTH.assert_mistakes(vec![
        (
            &calls("setStatus(«\"opn\"»)"),
            does_not_fit("string", STATUS).into(),
            &calls("setStatus(\"open\")"),
        ),
        (
            &calls("setStatus(«Opn»)"),
            T012::NotMemberNear {
                target: "Opn",
                found: STATUS,
                near: "Open",
            }
            .into(),
            &calls("setStatus(Open)"),
        ),
        (
            &calls("setStatus(«null»)"),
            T010::NullNotTaken { expected: STATUS }.into(),
            &calls("setMaybe(null)"),
        ),
        // The other way, it may be `Archived`.
        (
            "function Result<Status, JsError> show() { Status first = «status()?»\n return Ok(first) }",
            does_not_fit(STATUS, "\"open\" | \"closed\"").into(),
            "function Result<Status, JsError> show() { Status first = now()?\n return Ok(first) }",
        ),
    ]);
}

#[test]
fn its_objects_are_cases_of_the_union_around_it() {
    let arms = "OrderCreated(o) => o.id; OrderPaid(p) => \"@{p.amount}\"; Joined(j) => j.who; Unlisted(tag, _) => tag";
    BOTH.assert_right(&[
        &match_on("event", arms),
        &match_on("nearEvent", arms),
        &match_on(
            "sound",
            "Bell(b) => \"@{b.size}\"; Horn(h) => h.why; Joined(j) => j.who; Unlisted(tag, _) => tag",
        ),
        // `Plain` has no tag, so each is a type and nothing more.
        &match_on(
            "plain",
            "OrderCreated o => o.id; OrderPaid p => \"@{p.amount}\"; Plain other => other.who",
        ),
        &calls("take(OrderCreated { id: \"a\" })"),
        &calls("take(Every.Joined { who: \"Asha\" })"),
        &calls("take({ type: \"joined\", who: \"Asha\" })"),
        &calls("take(order()?)"),
    ]);
    BOTH.assert_mistakes(vec![(
        "function Result<string, JsError> show() {
 string text = «match (event()?) { OrderCreated(o) => o.id; Joined(j) => j.who; Unlisted(tag, _) => tag }»
 return Ok(text) }",
        left_out("`OrderPaid`", "OrderPaid(value)"),
        &match_on("event", arms),
    )]);
}

/// A thread is a list of replies, and a reply may be a thread.
#[test]
fn two_unions_of_two_files_may_be_in_each_other() {
    BOTH.assert_right(&[
        "function Reply show(Reply reply) { return reply }",
        "function Thread show(Thread thread) { return thread }",
    ]);
}
