//! A generic record's literal and a generic union's case take their type arguments from the expected type or from their
//! fields. "Where neither gives one, declare the value with its type" (Language specification → Types → Generics, rule
//! 5).

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::T013;

use super::mismatch;
use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
record Page<T> { List<T> items; T? next = null }
union Load<T> = Idle | Ready(T value)
union Two<A, B> = First(A a) | Second(B b) | Neither
function T same<T>(T value) { return value }
function void takes(number n) {}
function void show(User user, Load<User> load) {
  ",
    after: "\n}\n",
};

/// The error at `code`, whose type `of` has the one open type argument `param`.
fn open(param: &'static str, of: &'static str, code: &'static str) -> Says {
    T013::OpenTypeArg { param, of, code }.into()
}

#[test]
fn a_type_argument_that_nothing_says_has_an_error_that_asks_for_it() {
    assert_rows(
        IN_SHOW,
        &[
            // Each side of an `==` says what the other one leaves open.
            (
                "log.info(\"a\", b: load == Load.Idle)",
                &[
                    "log: no type",
                    "\"a\": string",
                    "load: Load<User>",
                    "Load: no type",
                    "Load.Idle: Load<User>",
                    "load == Load.Idle: boolean",
                    "log.info(\"a\", b: load == Load.Idle): void",
                ],
            ),
            (
                "log.info(\"a\", b: Load.Idle == load)",
                &[
                    "log: no type",
                    "\"a\": string",
                    "Load: no type",
                    "Load.Idle: Load<User>",
                    "load: Load<User>",
                    "Load.Idle == load: boolean",
                    "log.info(\"a\", b: Load.Idle == load): void",
                ],
            ),
            (
                "Load<User> first = Load.Idle",
                &["Load: no type", "Load.Idle: Load<User>"],
            ),
            (
                "Page<User> page = Page { items: [], next: null }",
                &[
                    "[]: List<User>",
                    "null: User?",
                    "Page { items: [], next: null }: Page<User>",
                ],
            ),
            (
                "Two<User, number> two = Two.Neither",
                &["Two: no type", "Two.Neither: Two<User, number>"],
            ),
            // The value says it.
            (
                "log.info(\"a\", b: Load.Ready(user))",
                &[
                    "log: no type",
                    "\"a\": string",
                    "Load: no type",
                    "user: User",
                    "Load.Ready(user): Load<User>",
                    "log.info(\"a\", b: Load.Ready(user)): void",
                ],
            ),
        ],
        vec![
            (
                "log.info(\"a\", b: «Load.Idle»)",
                vec![open("T", "Load<T>", "Load.Idle")],
            ),
            (
                "log.info(\"a\", b: «Page { items: [], next: null }»)",
                vec![open("T", "Page<T>", "Page { items: [], next: null }")],
            ),
            (
                "log.info(\"a\", b: «Two.First(user)»)",
                vec![open("B", "Two<User, B>", "Two.First(user)")],
            ),
            (
                "log.info(\"a\", b: «Result.Ok(user)»)",
                vec![open("E", "Result<User, E>", "Result.Ok(user)")],
            ),
            (
                "log.info(\"a\", b: «Two.Neither»)",
                vec![
                    T013::OpenTypeArgs {
                        params: NoteId::Names.with(["A", "B"]),
                        of: "Two<A, B>",
                        code: "Two.Neither",
                    }
                    .into(),
                ],
            ),
            // The one inside asks for it.
            (
                "log.info(\"a\", b: Load.Ready(«Load.Idle»))",
                vec![open("T", "Load<T>", "Load.Idle")],
            ),
            // The call asks for its own type parameter, and nothing is said twice.
            (
                "log.info(\"a\", b: «same(Load.Idle)»)",
                vec![
                    T013::UninferredTypeParam {
                        callee: "same",
                        param: "T",
                    }
                    .into(),
                ],
            ),
            // Whatever `T` is, it would be no `number`.
            ("takes(«Load.Idle»)", vec![mismatch("Load", "number")]),
        ],
    );
}
