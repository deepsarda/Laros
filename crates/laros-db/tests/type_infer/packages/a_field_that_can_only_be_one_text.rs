//! `Mail mail = { to: "a" }` for a `Mail` with `kind: "mail"`: "A field that can only be one text may be left out, and the
//! compiler writes it. Only among the objects of a union, braces without the object's own name write it, since it says
//! which one is meant" (API reference → 7.3 → Building a package's object).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T015};

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

use super::braces_behind_the_name_of_their_type::{
    assert_mistakes_on_both_ways, assert_types_on_both_ways,
};

const POST: &str = r#"
export interface Mail { kind: "mail"; to: string }
export interface Sms { kind: "sms"; to: string; text: string }
export type Any = Mail | Sms;
export interface Letter { mail: Mail; any?: Any; mails?: Mail[] }
export interface Ping { kind: "ping" }
export interface Signed { kind: "signed"; by: "us"; to: string }

export class Card { constructor(public to: string) {} }
export type MailOrNone = "none" | Mail;
export type MailOrCard = Mail | Card;

export function send(it: Mail): void {}
export function sendAll(all: Mail[]): void {}
export function sendAny(it: Any): void {}
export function sendAnys(all: Any[]): void {}
"#;

/// A row is a whole function `work`.
const SENT: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { Mail, Sms, Any, Letter, Ping, Signed, MailOrNone, MailOrCard } from \"~/bindings/post.ts\"
import { send, sendAll, sendAny, sendAnys } from \"~/bindings/post.ts\"
record User { string id; Pii<string> email }",
    after: "",
    beside: &[("bindings/post.ts", POST)],
    without_a_type: &[],
};

fn misses(record: &str, field: &str) -> Message {
    T015::MissingField { record, field }.into()
}

#[test]
fn it_may_be_left_out_with_the_name_of_the_type_and_without_it() {
    assert_types_on_both_ways(
        &SENT,
        &[
            (
                "function Mail work() { return §Mail { to: \"a\" } }",
                &["\"a\": string", "§Mail { to: \"a\" }: Mail"],
            ),
            (
                "function Mail work() {\n  Mail it = §Mail { to: \"a\" }\n  return it\n}",
                &["\"a\": string", "§Mail { to: \"a\" }: Mail", "it: Mail"],
            ),
            (
                "function Mail? work() { return §Mail { to: \"a\" } }",
                &["\"a\": string", "§Mail { to: \"a\" }: Mail"],
            ),
            (
                "function Result<void, JsError> work() { return send(§Mail { to: \"a\" }) }",
                &[
                    "\"a\": string",
                    "§Mail { to: \"a\" }: Mail",
                    "send(§Mail { to: \"a\" }): Result<void, JsError>",
                ],
            ),
            (
                "function Result<void, JsError> work() { return sendAll([§Mail { to: \"a\" }]) }",
                &[
                    "\"a\": string",
                    "§Mail { to: \"a\" }: Mail",
                    "[§Mail { to: \"a\" }]: List<Mail>",
                    "sendAll([§Mail { to: \"a\" }]): Result<void, JsError>",
                ],
            ),
            // Inside another object.
            (
                "function Letter work() { return §Letter { mail: §Mail { to: \"a\" }, mails: [§Mail { to: \"b\" }] } }",
                &[
                    "\"a\": string",
                    "§Mail { to: \"a\" }: Mail",
                    "\"b\": string",
                    "§Mail { to: \"b\" }: Mail",
                    "[§Mail { to: \"b\" }]: List<Mail>",
                    "§Letter { mail: §Mail { to: \"a\" }, mails: [§Mail { to: \"b\" }] }: Letter",
                ],
            ),
            // It may also be written.
            (
                "function Mail work() { return §Mail { kind: \"mail\", to: \"a\" } }",
                &[
                    "\"mail\": \"mail\"",
                    "\"a\": string",
                    "§Mail { kind: \"mail\", to: \"a\" }: Mail",
                ],
            ),
        ],
    );
    // Nothing else is in it, or there are two.
    SENT.assert_right(&[
        "function Ping work() { return {} }",
        "function Ping work() { return Ping {} }",
        "function Signed work() { return { to: \"a\" } }",
        "function Signed work() { return Signed { by: \"us\", to: \"a\" } }",
    ]);
}

#[test]
fn every_other_field_is_checked_as_before() {
    assert_mistakes_on_both_ways(
        &SENT,
        vec![
            (
                "function Mail work() { return §Mail { kind: «\"sms\"», to: \"a\" } }",
                does_not_fit("string", "\"mail\""),
                "function Mail work() { return §Mail { kind: \"mail\", to: \"a\" } }",
            ),
            (
                "function Mail work() { return «§Mail {}» }",
                misses("Mail", "to"),
                "function Mail work() { return §Mail { to: \"a\" } }",
            ),
            (
                "function Mail work(User who) { return §Mail { to: «who.email» } }",
                T010::LabelNeedsReveal { inner: "string" }.into(),
                "function Mail work(User who) { return §Mail { to: who.id } }",
            ),
        ],
    );
}

/// The field says which one is meant, unless the object's own name does.
#[test]
fn it_is_written_among_the_objects_of_a_union() {
    let kind = || misses("Mail", "kind").into();
    SENT.assert_mistakes(vec![
        (
            "function Any work() { return «{ to: \"a\" }» }",
            kind(),
            "function Any work() { return { kind: \"mail\", to: \"a\" } }",
        ),
        (
            "function Any work() {\n  Any it = «{ to: \"a\" }»\n  return it\n}",
            kind(),
            "function Any work() {\n  Any it = Mail { to: \"a\" }\n  return it\n}",
        ),
        (
            "function Result<void, JsError> work() { return sendAny(«{ to: \"a\" }») }",
            kind(),
            "function Result<void, JsError> work() { return sendAny({ kind: \"mail\", to: \"a\" }) }",
        ),
        (
            "function Result<void, JsError> work() { return sendAnys([«{ to: \"a\" }», Sms { to: \"b\", text: \"c\" }]) }",
            kind(),
            "function Result<void, JsError> work() { return sendAnys([Mail { to: \"a\" }, Sms { to: \"b\", text: \"c\" }]) }",
        ),
        (
            "function Letter work() { return { mail: { to: \"a\" }, any: «{ to: \"a\" }» } }",
            kind(),
            "function Letter work() { return { mail: { to: \"a\" }, any: { kind: \"mail\", to: \"a\" } } }",
        ),
    ]);
}

/// Braces can build only one of these, so nothing has to say which one is meant.
#[test]
fn it_may_be_left_out_where_a_union_has_one_object() {
    SENT.assert_types(&[
        (
            "function MailOrNone work() { return { to: \"a\" } }",
            &["\"a\": string", "{ to: \"a\" }: Mail"],
        ),
        (
            "function MailOrCard work() { return { to: \"a\" } }",
            &["\"a\": string", "{ to: \"a\" }: Mail"],
        ),
    ]);
}
