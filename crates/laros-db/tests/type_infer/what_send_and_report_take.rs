//! What `send(chunk)` and `report(status)` take, and where each works: the chunk is what the function's `Stream` holds,
//! and the status is the record that the function `reports` (Language specification → Types → Streams, rules 5 and 6;
//! API reference → 10.3 Streams from a server). What `send` answers is in `chunks_of_a_stream.rs`.

use laros_diagnostics::messages::{T010, T015, T018};

use crate::programs::{
    Around, Program, Says, assert_rows, does_not_fit, wrong_errors, wrong_errors_of_the_checker,
};

const STEPS: Around = Around {
    path: "lib/a.server.lr",
    item: "answer",
    before: "\
union Step = Thinking | Said(string text)
union Broken = Offline
function Stream<Step, Broken> answer(List<string> words, string word, string? maybe, number count) {
  ",
    after: "\n}\n",
};

const WORDS: Around = Around {
    before: "\
union Broken = Offline
function Stream<string, Broken> answer(List<string> words, string word, string? maybe, number count) {
  ",
    ..STEPS
};

/// A function that gives its value at once.
const NO_STREAM: Around = Around {
    before: "\
record Summary { string text }
function Summary answer(string word) {
  ",
    after: "\n  return Summary { text: word }\n}\n",
    ..STEPS
};

const NOTHING_BACK: Around = Around {
    before: "function void answer(List<string> words, string word) {\n  ",
    ..STEPS
};

const PROGRESS: Around = Around {
    before: "\
record Progress { number done = 0; string at = \"\" }
function number answer(List<string> words, number count) reports Progress {
  ",
    after: "\n  return 1\n}\n",
    ..STEPS
};

fn mismatch(expected: &'static str, found: &'static str) -> Vec<Says> {
    vec![does_not_fit(found, expected).into()]
}

fn takes_one(callee: &'static str, found: u32) -> Vec<Says> {
    let expected = "1 argument";
    vec![
        T015::WrongArgCount {
            callee,
            expected,
            found,
        }
        .into(),
    ]
}

fn missing(callee: &'static str, name: &'static str) -> Vec<Says> {
    vec![T015::MissingArg { callee, name }.into()]
}

fn no_stream(function: &'static str, returns: &'static str) -> Vec<Says> {
    vec![T018::SendWithoutStream { function, returns }.into()]
}

fn outside() -> Vec<Says> {
    vec![T018::SendOutsideStream {}.into()]
}

fn no_clause() -> Vec<Says> {
    vec![T018::ReportWithoutClause {}.into()]
}

#[test]
fn a_chunk_is_what_the_stream_holds() {
    assert_rows(
        WORDS,
        &[
            (
                "for (string one of words) { if (!send(one)) { return } }",
                &[
                    "words: List<string>",
                    "one: string",
                    "send(one): boolean",
                    "!send(one): boolean",
                ],
            ),
            (
                "send(maybe ?? word)",
                &[
                    "maybe: string?",
                    "word: string",
                    "maybe ?? word: string",
                    "send(maybe ?? word): boolean",
                ],
            ),
            // It may end without a chunk.
            (
                "if (count == 0) { return }\n  send(word)",
                &[
                    "count: number",
                    "0: number",
                    "count == 0: boolean",
                    "word: string",
                    "send(word): boolean",
                ],
            ),
        ],
        vec![
            ("send(«count»)", mismatch("string", "number")),
            ("send(«maybe»)", mismatch("string", "string?")),
            ("send(«words»)", mismatch("string", "List<string>")),
            ("«send()»", missing("send", "chunk")),
            ("«send(word, word)»", takes_one("send", 2)),
        ],
    );
}

#[test]
fn a_chunk_may_be_a_case_of_a_union() {
    assert_rows(
        STEPS,
        &[
            (
                "send(Thinking)",
                &["Thinking: Step", "send(Thinking): boolean"],
            ),
            (
                "send(Said(word))",
                &[
                    "word: string",
                    "Said(word): Step",
                    "send(Said(word)): boolean",
                ],
            ),
        ],
        vec![
            (
                "send(«\"Thinking\"»)",
                vec![
                    T010::CaseAsText {
                        case: "Thinking",
                        r#union: "Step",
                    }
                    .into(),
                ],
            ),
            ("send(«word»)", mismatch("Step", "string")),
            ("send(Said(«count»))", mismatch("string", "number")),
        ],
    );
}

/// The type of the chunks may be a type parameter of the function.
#[test]
fn a_chunk_may_be_of_a_type_parameter() {
    let around = Around {
        before: "\
union Broken = Offline
function Stream<T, Broken> answer<T>(List<T> all, string word) {
  ",
        ..STEPS
    };
    assert_rows(
        around,
        &[(
            "for (T one of all) { send(one) }",
            &["all: List<T>", "one: T", "send(one): boolean"],
        )],
        vec![("send(«word»)", mismatch("T", "string"))],
    );
}

#[test]
fn a_function_that_returns_no_stream_sends_nothing() {
    assert_rows(
        NO_STREAM,
        &[(
            "string text = word",
            &[
                "word: string",
                "word: string",
                "Summary { text: word }: Summary",
            ],
        )],
        vec![("«send(word)»", no_stream("answer", "Summary"))],
    );
}

#[test]
fn a_function_that_returns_nothing_sends_nothing() {
    assert_rows(
        NOTHING_BACK,
        &[(
            "words.forEach((string one) => log.info(\"word\", one: one))",
            &[
                "words: List<string>",
                "log: no type",
                "\"word\": string",
                "one: string",
                "log.info(\"word\", one: one): void",
                "(string one) => log.info(\"word\", one: one): (string) => void",
                "words.forEach((string one) => log.info(\"word\", one: one)): void",
            ],
        )],
        vec![
            ("«send(word)»", no_stream("answer", "void")),
            // A lambda returns nothing to the caller of the function.
            ("words.forEach((string one) => «send(one)»)", outside()),
        ],
    );
}

/// "In the body of a function that returns `Stream<C, E>` and its blocks, never a lambda."
#[test]
fn a_lambda_and_a_function_inside_a_streams_function_send_nothing() {
    assert_rows(
        WORDS,
        &[(
            "for (string one of words) { send(one) }",
            &["words: List<string>", "one: string", "send(one): boolean"],
        )],
        vec![
            ("words.forEach((string one) => { «send(one)» })", outside()),
            (
                "function void sendBoth(string a) { «send(a)» }\n  sendBoth(word)",
                no_stream("sendBoth", "void"),
            ),
        ],
    );
}

#[test]
fn a_component_sends_nothing() {
    let source = "\
component Answer(string word) {
  <button on:click=@{() => { «send(word)» }}>Send</button>
}
";
    let program = Program {
        path: "ui/answer.component.lr",
        item: "Answer",
        source,
        beside: &[],
    };
    let says: Says = T018::SendOutsideStream {}.into();
    assert_eq!(wrong_errors(program, &[says]), None);
}

/// The misspelt type has its own error, from the front end.
#[test]
fn a_function_with_a_misspelt_return_type_gets_no_second_error_at_send() {
    let source = "\
union Broken = Offline
function Strean<string, Broken> answer(string word) {
  send(word)
}
";
    let program = Program {
        path: "lib/a.server.lr",
        item: "answer",
        source,
        beside: &[],
    };
    assert_eq!(wrong_errors_of_the_checker(program, &[]), None);
}

#[test]
fn a_status_is_the_record_that_the_function_reports() {
    assert_rows(
        PROGRESS,
        &[
            (
                "report(Progress { done: 1, at: \"a\" })",
                &[
                    "1: number",
                    "\"a\": string",
                    "Progress { done: 1, at: \"a\" }: Progress",
                    "report(Progress { done: 1, at: \"a\" }): void",
                    "1: number",
                ],
            ),
            // Each field has a default.
            (
                "for (string one of words) { report(Progress { at: one }) }",
                &[
                    "words: List<string>",
                    "one: string",
                    "Progress { at: one }: Progress",
                    "report(Progress { at: one }): void",
                    "1: number",
                ],
            ),
        ],
        vec![
            ("report(«count»)", mismatch("Progress", "number")),
            (
                "report(Progress { done: «\"1\"» })",
                mismatch("number", "string"),
            ),
            ("«report()»", missing("report", "status")),
            (
                "words.forEach((string one) => { «report(Progress { at: one })» })",
                no_clause(),
            ),
        ],
    );
}

#[test]
fn a_function_without_the_clause_reports_nothing() {
    let around = Around {
        before: "\
record Progress { number done = 0; string at = \"\" }
function number answer(List<string> words, number count) {
  ",
        ..PROGRESS
    };
    assert_rows(
        around,
        &[],
        vec![("«report(Progress { done: count })»", no_clause())],
    );
}
