//! A package that answers with `data` or `error` instead of a throw (API reference → 7.3 → Building a package's object,
//! and receiving into your types): "a result object fits a `Result` you write: `data` goes to `Ok`; `error`, or a throw,
//! to `Err`, read into your error type by its fields".

use laros_diagnostics::messages::T010;

use crate::rows_in_a_project::InProject;

use super::DRAW;

const MAILS: InProject<'static> = InProject {
    path: "lib/mails.server.lr",
    item: "send",
    before: "\
import { Resend, CreateEmailResponse } from \"resend\"
record ResendSent { string id }
record ResendError { string name; string message }
record Reason { string reason }
record Receipt { string id; string address }
Resend resend = Resend(\"re_test\")",
    after: "",
    beside: &[(".laros/npm/resend.json", include_str!("resend.json"))],
    without_a_type: &[],
};

const MAIL: &str =
    "{ from: \"a@shop.example\", to: to, subject: \"Your order\", text: \"Thank you\" }";

/// The types of `resend.emails.send(…)`, whose answer is one of two objects.
const SENT: [&str; 8] = [
    "resend: Resend",
    "resend.emails: Emails",
    "\"a@shop.example\": string",
    "to: string",
    "\"Your order\": string",
    "\"Thank you\": string",
    "{ from: \"a@shop.example\", to: to, subject: \"Your order\", text: \"Thank you\" }: CreateEmailOptions",
    "resend.emails.send({ from: \"a@shop.example\", to: to, subject: \"Your order\", text: \"Thank you\" }): Result<CreateEmailResponse.Sent | CreateEmailResponse.Failed, JsError>",
];

#[test]
fn an_answer_is_held_as_a_result_of_yours() {
    let sent = |rest: &[&'static str]| [&SENT[..], rest].concat();
    let row = |around: &str| around.replace("MAIL", MAIL);
    MAILS.assert_types(&[
        // As the API reference sends its receipt.
        (
            &row(
                "function void send(string to) { Result<ResendSent, ResendError> sent = resend.emails.send(MAIL)\n sent.orUnavailable(\"Resend answers every valid send\")? }",
            ),
            &sent(&[
                "sent: Result<ResendSent, ResendError>",
                "\"Resend answers every valid send\": string",
                "sent.orUnavailable(\"Resend answers every valid send\"): Result<ResendSent, never>",
                "sent.orUnavailable(\"Resend answers every valid send\")?: ResendSent",
            ]),
        ),
        (
            &row(
                "function Result<ResendSent, ResendError> send(string to) { return resend.emails.send(MAIL) }",
            ),
            &sent(&[]),
        ),
        // Held as the package's own type.
        (
            &row(
                "function Result<CreateEmailResponse, JsError> send(string to) { return resend.emails.send(MAIL) }",
            ),
            &sent(&[]),
        ),
    ]);
}

#[test]
fn each_half_is_compared_field_by_field() {
    let call = |result: &str, call: &str| {
        format!("function Result<{result}> send(string to) {{ return {call} }}")
            .replace("MAIL", MAIL)
    };
    let right = call("ResendSent, ResendError", "resend.emails.send(MAIL)");
    MAILS.assert_mistakes(vec![
        (
            &call("ResendSent, Reason", "«resend.emails.send(MAIL)»"),
            T010::FieldNotReceived {
                to: "Reason",
                field: "reason",
                from: "ErrorResponse",
            }
            .into(),
            &right,
        ),
        (
            &call("Receipt, ResendError", "«resend.emails.send(MAIL)»"),
            T010::FieldNotReceived {
                to: "Receipt",
                field: "address",
                from: "CreateEmailResponseSuccess",
            }
            .into(),
            &right,
        ),
    ]);
}

/// One object with a `data` and an `error` that may both be `null`, and two with a `success` beside one of them.
#[test]
fn an_answer_of_one_object_and_one_with_a_success_are_a_result_too() {
    let saved = r#"{
  "exports": { ".": { "load": { "value": { "named": { "name": "load" } } }, "parse": { "value": { "named": { "name": "parse" } } } } },
  "types": {
    "load": { "calls": [{ "params": [], "returns": { "named": { "name": "Response" } } }] },
    "parse": { "calls": [{ "params": [], "returns": { "union": [{ "named": { "name": "Parsed" } }, { "named": { "name": "Refused" } }] } }] },
    "Response": { "fields": [
      { "name": "data", "type": { "union": [{ "named": { "name": "Row" } }, "null"] } },
      { "name": "error", "type": { "union": [{ "named": { "name": "Problem" } }, "null"] } }
    ] },
    "Parsed": { "fields": [{ "name": "success", "type": "boolean" }, { "name": "data", "type": { "named": { "name": "Row" } } }] },
    "Refused": { "fields": [{ "name": "success", "type": "boolean" }, { "name": "error", "type": { "named": { "name": "Problem" } } }] },
    "Row": { "fields": [{ "name": "id", "type": "string" }, { "name": "made", "type": { "named": { "name": "Date" } } }] },
    "Problem": { "fields": [{ "name": "message", "type": "string" }] }
  }
}"#;
    let answers = InProject {
        before: "\
import { load, parse } from \"answers\"
record Row { string id; Instant made }
record Problem { string message }",
        beside: &[(".laros/npm/answers.json", saved)],
        ..DRAW
    };
    answers.assert_types(&[
        (
            "function Result<Row, Problem> draw() { return load() }",
            &["load(): Result<Response, JsError>"],
        ),
        (
            "function Result<Row, Problem> draw() { return parse() }",
            &["parse(): Result<Parsed | Refused, JsError>"],
        ),
    ]);
}
