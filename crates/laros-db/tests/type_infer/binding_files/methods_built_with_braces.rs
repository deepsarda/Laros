//! An object whose type has methods, built with braces: `{ onOpen: () => …, onMessage: (string text) => … }`. In
//! JavaScript, `onOpen(): void` in an interface and `onOpen: () => void` are the same field that holds a function. So each
//! row stands here for both, and says the same.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T015};

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

const AS_METHODS: &str = r#"
export interface Handlers { onOpen(): void; onMessage(text: string): void; onClose?(code: number): void }
export interface Shelf { size: number; read(id: string): string | null; save(id: string, value: number): boolean }
export interface Named { handlers: Handlers }
export interface Opener { onOpen(): void; onFail?(): void }
export interface Door extends Opener { onShut(): void }
export interface Call { onEnd(code: number, why?: string): void }
export function listen(url: string, handlers: Handlers): void {}
export function keep(shelf: Shelf): void {}
export function open(opener: Opener): void {}
"#;

const AS_FIELDS: &str = r#"
export interface Handlers { onOpen: () => void; onMessage: (text: string) => void; onClose?: (code: number) => void }
export interface Shelf { size: number; read: (id: string) => string | null; save: (id: string, value: number) => boolean }
export interface Named { handlers: Handlers }
export interface Opener { onOpen: () => void; onFail?: () => void }
export interface Door extends Opener { onShut: () => void }
export interface Call { onEnd: (code: number, why?: string) => void }
export function listen(url: string, handlers: Handlers): void {}
export function keep(shelf: Shelf): void {}
export function open(opener: Opener): void {}
"#;

/// A row is a whole function `work`, with the types of `sockets`.
const fn with(sockets: &'static [(&'static str, &'static str)]) -> InProject<'static> {
    InProject {
        path: "lib/work.lr",
        item: "work",
        before: "\
import { Handlers, Shelf, Named, Door, Call, listen, keep, open } from \"~/bindings/sockets.ts\"
function void greet(string name) { log.info(\"hello\", name: name) }
function boolean isLong(string id, number value) { return id.length > value }",
        after: "",
        beside: sockets,
        without_a_type: &["log"],
    }
}

const BOTH: [InProject<'static>; 2] = [
    with(&[("bindings/sockets.ts", AS_FIELDS)]),
    with(&[("bindings/sockets.ts", AS_METHODS)]),
];

#[test]
fn braces_give_each_method_as_a_function() {
    for project in BOTH {
        project.assert_types(&[
            (
                "function Result<void, JsError> work() { return listen(\"ws://x\", { onOpen: () => log.info(\"open\"), onMessage: (string text) => log.info(\"got\", text: text) }) }",
                &[
                    "\"ws://x\": string",
                    "\"open\": string",
                    "log.info(\"open\"): void",
                    "() => log.info(\"open\"): () => void",
                    "\"got\": string",
                    "text: string",
                    "log.info(\"got\", text: text): void",
                    "(string text) => log.info(\"got\", text: text): (string) => void",
                    "{ onOpen: () => log.info(\"open\"), onMessage: (string text) => log.info(\"got\", text: text) }: Handlers",
                    "listen(\"ws://x\", { onOpen: () => log.info(\"open\"), onMessage: (string text) => log.info(\"got\", text: text) }): Result<void, JsError>",
                ],
            ),
            // Beside a field, with what each of them gives, and a function of yours by its name.
            (
                "function Shelf work(Map<string, string> texts) { return { size: 3, read: (string id) => texts[id], save: isLong } }",
                &[
                    "3: number",
                    "texts: Map<string, string>",
                    "id: string",
                    "texts[id]: string?",
                    "(string id) => texts[id]: (string) => string?",
                    "isLong: (string, number) => boolean",
                    "{ size: 3, read: (string id) => texts[id], save: isLong }: Shelf",
                ],
            ),
        ]);
        project.assert_right(&[
            // One that may be left out is given like the others.
            "function Result<void, JsError> work() { return listen(\"ws://x\", { onOpen: () => {}, onMessage: greet, onClose: (number code) => log.info(\"closed\", code: code) }) }",
            // In a variable, with the name of the type, and further in.
            "function Result<void, JsError> work() { Handlers them = { onOpen: () => {}, onMessage: greet }\n return listen(\"ws://x\", them) }",
            "function Result<void, JsError> work() { return listen(\"ws://x\", Handlers { onOpen: () => {}, onMessage: greet }) }",
            "function Named work() { return { handlers: { onOpen: () => {}, onMessage: greet } } }",
            // A parameter that a caller may leave out may be `null`, and a function need not take it.
            "function Call work() { return { onEnd: (number code, string? why) => log.info(\"over\", code: code, why: why) } }",
            "function Call work() { return { onEnd: (number code) => log.info(\"over\", code: code) } }",
        ]);
    }
}

/// Of several ways to call a method, a function that fits one is enough.
#[test]
fn a_function_stands_for_a_method_with_several_ways_to_call_it() {
    let reads = "export interface Reads { read(id: string): string; read(id: number): string }\n";
    InProject {
        before: "import { Reads } from \"~/bindings/reads.ts\"",
        beside: &[("bindings/reads.ts", reads)],
        ..with(&[])
    }
    .assert_right(&[
        "function Reads work() { return { read: (string id) => id } }",
        "function Reads work() { return { read: (number id) => \"@{id}\" } }",
    ]);
}

#[test]
fn a_method_that_is_missing_or_does_not_fit_is_an_error() {
    let misses =
        |record: &str, field: &str| -> Message { T015::MissingField { record, field }.into() };
    let near = |field: &str, near: &str| -> Message {
        let record = "Handlers";
        T015::NearField {
            record,
            field,
            near,
        }
        .into()
    };
    let listening = "function Result<void, JsError> work() { return listen(\"ws://x\", { onOpen: () => {}, onMessage: greet }) }";
    let keeping = "function Result<void, JsError> work() { return keep({ size: 3, read: (string id) => id, save: isLong }) }";
    for project in BOTH {
        project.assert_mistakes(vec![
            (
                "function Result<void, JsError> work() { return open(«{}») }",
                misses("Opener", "onOpen").into(),
                "function Result<void, JsError> work() { return open({ onOpen: () => {} }) }",
            ),
            // One of its parent.
            (
                "function Door work() { return «{ onShut: () => {} }» }",
                misses("Door", "onOpen").into(),
                "function Door work() { return { onShut: () => {}, onOpen: () => {} } }",
            ),
            (
                "function Result<void, JsError> work() { return listen(\"ws://x\", «{ onOpen: () => {} }») }",
                misses("Handlers", "onMessage").into(),
                listening,
            ),
            (
                "function Result<void, JsError> work() { return keep(«{ size: 3, read: (string id) => id }») }",
                misses("Shelf", "save").into(),
                keeping,
            ),
            (
                "function Result<void, JsError> work() { return listen(\"ws://x\", { onOpen: () => {}, «onMesage»: greet }) }",
                near("onMesage", "onMessage").into(),
                listening,
            ),
            // Its parameter, its result, and a value that's no function.
            (
                "function Result<void, JsError> work() { return listen(\"ws://x\", { onOpen: () => {}, onMessage: (number «text») => {} }) }",
                T010::LambdaParam {
                    name: "text",
                    written: "number",
                    given: "string",
                }
                .into(),
                listening,
            ),
            (
                "function Result<void, JsError> work() { return keep({ size: 3, read: (string id) => id, save: (string id, number value) => «id» }) }",
                does_not_fit("string", "boolean").into(),
                keeping,
            ),
            (
                "function Result<void, JsError> work() { return keep({ size: 3, read: «isLong», save: isLong }) }",
                does_not_fit("(string, number) => boolean", "(string) => string?").into(),
                keeping,
            ),
            (
                "function Result<void, JsError> work() { return listen(\"ws://x\", { onOpen: «\"open\"», onMessage: greet }) }",
                does_not_fit("string", "() => void").into(),
                listening,
            ),
        ]);
    }
}
