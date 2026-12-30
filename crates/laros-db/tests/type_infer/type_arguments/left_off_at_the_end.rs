//! "In `< >`, such a type parameter may be left off at the end": one that only options name, like that of the body in
//! `http.post<void>(url, body: contact)` (Language specification → Types → The expected type, rule 2).

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T013;

use super::mismatch;
use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
function T? answer<T, B>(string at, B? body = null, B? spare = null) { return null }
function T? answerTo<T, B>(string at, B body, B? spare = null) { return null }
function B? spareOf<T, B>(T of, B? spare = null) { return spare }
function T? turned<B, T>(string at, B? body = null) { return null }
function void show() {
  ",
    after: "\n}\n",
};

fn wrong_count(callee: &'static str, found: u32) -> Vec<Says> {
    let found = Arg::Count(found);
    let expected = "2 types";
    vec![
        T013::WrongTypeArgCount {
            callee,
            expected,
            found,
        }
        .into(),
    ]
}

#[test]
fn a_type_that_only_options_name_may_be_left_off_behind_the_others() {
    assert_rows(
        IN_SHOW,
        &[
            // The option gives it, or nothing of that type is there.
            (
                "User? got = answer<User>(\"a\", body: 3)",
                &[
                    "\"a\": string",
                    "3: number",
                    "answer<User>(\"a\", body: 3): User?",
                ],
            ),
            (
                "User? got = answer<User>(\"a\")",
                &["\"a\": string", "answer<User>(\"a\"): User?"],
            ),
            (
                "User? got = answer<User, number>(\"a\", body: 3)",
                &[
                    "\"a\": string",
                    "3: number",
                    "answer<User, number>(\"a\", body: 3): User?",
                ],
            ),
            (
                "User? got = answerTo<User, number>(\"a\", 3)",
                &[
                    "\"a\": string",
                    "3: number",
                    "answerTo<User, number>(\"a\", 3): User?",
                ],
            ),
            (
                "number? got = spareOf<string, number>(\"a\", spare: 3)",
                &[
                    "\"a\": string",
                    "3: number",
                    "spareOf<string, number>(\"a\", spare: 3): number?",
                ],
            ),
            (
                "User? got = turned<number, User>(\"a\")",
                &["\"a\": string", "turned<number, User>(\"a\"): User?"],
            ),
        ],
        vec![
            // Written out, it's what the option has to be.
            (
                "User? got = answer<User, string>(\"a\", body: «3»)",
                vec![mismatch("number", "string?")],
            ),
            // A parameter that every call fills names it, or the result does.
            (
                "User? got = «answerTo<User>(\"a\", 3)»",
                wrong_count("answerTo", 1),
            ),
            (
                "number? got = «spareOf<string>(\"a\", spare: 3)»",
                wrong_count("spareOf", 1),
            ),
            // It isn't at the end.
            (
                "User? got = «turned<User>(\"a\")»",
                wrong_count("turned", 1),
            ),
            (
                "User? got = «answer<User, number, number>(\"a\")»",
                wrong_count("answer", 3),
            ),
        ],
    );
}
