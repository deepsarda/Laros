//! Functions that go into JavaScript and those that come out of it (API reference → 7.3 → Calling package values, tagged
//! strings and callbacks): "anything with a call signature can be called, also when it's held in a field", and "an
//! overloaded function's call is picked … by the number and names of the arguments, … and by the arguments' types, a
//! field typed as one literal included".

use laros_diagnostics::messages::{T010, T014, T015, T017, T019};

use crate::programs::{Says, does_not_fit};

use super::DRAWING;

const CALL: &str = "(number, Named) => void";

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn param(name: &'static str, given: &'static str, written: &'static str) -> Says {
    T010::LambdaParam {
        name,
        written,
        given,
    }
    .into()
}

/// JavaScript calls `on`'s callback with two arguments, and one that needs fewer leaves them off from the end.
#[test]
fn a_callback_takes_as_many_arguments_as_javascript_gives_or_fewer() {
    DRAWING.assert_right(&[
        "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", () => log.info(\"picked\")) }",
        "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", (number at) => log.info(\"picked\", at: at)) }",
        "function Result<() => Result<void, JsError>, JsError> sketch() { return on(Drop, (number at, Named by) => log.info(\"dropped\", by: by.id)) }",
        // `listen` takes a `Listener`, an interface that can only be called.
        "function Result<void, JsError> sketch() { return listen((number at) => log.info(\"heard\", at: at)) }",
        // `at?: number`.
        "function Result<void, JsError> sketch() { return later((number? at) => log.info(\"later\", at: at ?? 0)) }",
        "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: () => log.info(\"done\") }) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", «(number at, Named by, number of) => log.info(\"picked\")») }",
            T010::LambdaParamCount {
                found: "3 arguments",
                given: "2 arguments",
            }
            .into(),
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", (number at, Named by) => log.info(\"picked\")) }",
        ),
        (
            "function Result<void, JsError> sketch() { return listen(«(number at, Named by, number of) => log.info(\"heard\")») }",
            T010::LambdaParamCount {
                found: "3 arguments",
                given: "2 arguments",
            }
            .into(),
            "function Result<void, JsError> sketch() { return listen((number at, Named by) => log.info(\"heard\")) }",
        ),
        (
            "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: «(number at, number of) => log.info(\"done\")» }) }",
            T010::LambdaParamCount {
                found: "2 arguments",
                given: "1 argument",
            }
            .into(),
            "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: (number at) => log.info(\"done\") }) }",
        ),
    ]);
}

#[test]
fn a_callback_takes_what_javascript_gives_it() {
    DRAWING.assert_mistakes(vec![
        (
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", (string «at») => log.info(\"picked\")) }",
            param("at", "number", "string"),
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", (number at) => log.info(\"picked\")) }",
        ),
        (
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", (number at, string «by») => log.info(\"picked\")) }",
            param("by", "Named", "string"),
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", (number at, Named by) => log.info(\"picked\")) }",
        ),
        // It may be called without one.
        (
            "function Result<void, JsError> sketch() { return later((number «at») => log.info(\"later\")) }",
            param("at", "number?", "number"),
            "function Result<void, JsError> sketch() { return later((number? at) => log.info(\"later\")) }",
        ),
        // The name of what it listens to is a text of the union.
        (
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(«\"up\"», () => log.info(\"picked\")) }",
            mismatch("string", "\"pick\" | \"drop\""),
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"drop\", () => log.info(\"picked\")) }",
        ),
    ]);
}

#[test]
fn a_callback_gives_what_javascript_expects_of_it() {
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch() { return each(() => \"same\") }",
        "function Result<void, JsError> sketch() { return sized(() => Small) }",
        // `Promise<boolean> | boolean`.
        "function Result<void, JsError> sketch() { return asked((number at) => at > 3) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Result<void, JsError> sketch() { return each((number at) => «at») }",
            mismatch("number", "string"),
            "function Result<void, JsError> sketch() { return each((number at) => \"@{at}\") }",
        ),
        (
            "function Result<void, JsError> sketch() { return each((number at) => «log.info(\"at\")») }",
            mismatch("void", "string"),
            "function Result<void, JsError> sketch() { return each((number at) => \"at\") }",
        ),
        (
            "function Result<void, JsError> sketch() { return sized((number at) => «\"big\"») }",
            mismatch(
                "string",
                "\"small\" | \"extra-large\" | \"extra_large\" | \"2d\"",
            ),
            "function Result<void, JsError> sketch() { return sized((number at) => \"small\") }",
        ),
        // Nobody would notice its error: JavaScript doesn't look at what this one gives.
        (
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", () => «draw(\"2d\")») }",
            T017::DroppedWithoutCaller {}.into(),
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", () => draw(\"2d\").orBug(\"a size that's listed\")) }",
        ),
    ]);
}

/// The same for a function with a name.
#[test]
fn a_function_of_yours_is_given_as_a_callback() {
    let named = super::InProject {
        before: "\
import { on, listen, each, Named } from \"~/bindings/drawing.ts\"
function void note(number at) { log.info(\"at\", at: at) }
function void both(number at, Named by) { log.info(\"by\", by: by.id) }
function void three(number at, Named by, number of) { log.info(\"of\", of: of) }
function void text(string at) { log.info(\"at\", at: at) }
function string word(number at) { return \"@{at}\" }",
        ..DRAWING
    };
    named.assert_right(&["function Result<void, JsError> sketch() { return listen(note) }"]);
    named.assert_mistakes(vec![
        (
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", «three») }",
            mismatch("(number, Named, number) => void", CALL),
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", both) }",
        ),
        (
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", «text») }",
            mismatch("(string) => void", CALL),
            "function Result<() => Result<void, JsError>, JsError> sketch() { return on(\"pick\", note) }",
        ),
        (
            "function Result<void, JsError> sketch() { return each(«note») }",
            mismatch("(number) => void", "(number) => string"),
            "function Result<void, JsError> sketch() { return each(word) }",
        ),
    ]);
}

/// "JavaScript can throw anywhere", so a call of a function that it hands out is a call into the package.
#[test]
fn a_function_that_javascript_hands_out_gives_a_result() {
    DRAWING.assert_types(&[
        (
            "function Result<string, JsError> sketch(Writer writer) { return writer.show(3) }",
            &[
                "writer: Writer",
                "3: number",
                "writer.show(3): Result<string, JsError>",
            ],
        ),
        (
            "function Result<void, JsError> sketch(Listener listener, Named by) { return listener(1, by) }",
            &[
                "1: number",
                "by: Named",
                "listener(1, by): Result<void, JsError>",
            ],
        ),
    ]);
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch(Named by) { return beep(1, by) }",
        // What `on` gives is called right away.
        "function Result<void, JsError> sketch() { return on(\"pick\", () => log.info(\"picked\"))() }",
        // One that came out goes back in.
        "function Result<void, JsError> sketch(Listener listener) { return listen(listener) }",
        "function Result<void, JsError> sketch(Writer writer) { return each(writer.show) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function string sketch(Writer writer) { return «writer.show(3)» }",
            T019::StillInResult { value: "string" }.into(),
            "function string sketch(Writer writer) { return writer.show(3).orBug(\"it shows any number\") }",
        ),
        (
            "function void sketch(Listener listener, Named by) { «listener(1, by)» }",
            T017::DroppedResult {}.into(),
            "function void sketch(Listener listener, Named by) { listener(1, by).orBug(\"it takes any number\") }",
        ),
        (
            "function Result<string, JsError> sketch(Writer writer) { return writer.show(«\"3\"») }",
            mismatch("string", "number"),
            "function Result<string, JsError> sketch(Writer writer) { return writer.show(3) }",
        ),
        (
            "function Result<void, JsError> sketch(Named by) { return «beep(1)» }",
            T015::MissingArg {
                callee: "beep",
                name: "by",
            }
            .into(),
            "function Result<void, JsError> sketch(Named by) { return beep(1, by) }",
        ),
    ]);
}

/// "A callable value or a handle the package handed you can be handed back as itself." Its form has to fit: `spoken`
/// can do without its second parameter, and `either` has a form for a `number`.
#[test]
fn a_function_that_a_file_exports_is_a_value() {
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch() { return listen(beep) }",
        "function Result<void, JsError> sketch() { return each(roman) }",
        "function Result<void, JsError> sketch() { return each(spoken) }",
        "function Result<void, JsError> sketch() { return each(either) }",
        "function Result<void, JsError> sketch() { return listen(itself) }",
        "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: roman }) }",
        "function List<Result<string, JsError>> sketch() { return [1, 2].map(roman) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Result<void, JsError> sketch() { return each(«letters») }",
            mismatch("(string) => string", "(number) => string"),
            "function Result<void, JsError> sketch() { return each(roman) }",
        ),
        (
            "function Result<void, JsError> sketch() { return each(«beep») }",
            mismatch(CALL, "(number) => string"),
            "function Result<void, JsError> sketch() { return listen(beep) }",
        ),
        // No form of it takes a `number` and gives a `Size`. The first one is named.
        (
            "function Result<void, JsError> sketch() { return sized(«either») }",
            mismatch(
                "(string) => number",
                "(number) => \"small\" | \"extra-large\" | \"extra_large\" | \"2d\"",
            ),
            "function Result<void, JsError> sketch() { return each(either) }",
        ),
        (
            "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: «letters» }) }",
            mismatch("(string) => string", "((number) => void)?"),
            "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: roman }) }",
        ),
        (
            "function string sketch() { return «roman» }",
            mismatch("(number) => Result<string, JsError>", "string"),
            "function string sketch() { return roman(3).orBug(\"it writes any number\") }",
        ),
    ]);
}

/// JavaScript calls a class only with `new`, so it isn't a function that a package can call.
#[test]
fn a_class_goes_where_a_class_is_expected() {
    let class = "{ new (at: number): Clock }";
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch() { return wind(Clock) }",
        "function Result<Clock, JsError> sketch() { return Clock(3) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Result<void, JsError> sketch() { return each(«Clock») }",
            mismatch(class, "(number) => string"),
            "function Result<void, JsError> sketch() { return each(roman) }",
        ),
        // `=> void` takes any result, but a class doesn't get that far.
        (
            "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: «Clock» }) }",
            mismatch(class, "((number) => void)?"),
            "function Result<void, JsError> sketch() { return frame({ size: \"2d\", done: (number at) => log.info(\"at\", at: at) }) }",
        ),
    ]);
}

/// It "gives a `Result` too, so there's always an `Err` to decide about", and "a type that hides it is a compile error".
#[test]
fn a_function_of_javascript_that_a_variable_holds_gives_a_result() {
    let hidden = |expected, right, example| {
        let says = T010::HiddenError {
            expected,
            right,
            example,
        };
        Says::from(says)
    };
    DRAWING.assert_mistakes(vec![
        (
            "function string sketch() { (number) => string write = «roman»\n return write(3) }",
            hidden(
                "(number) => string",
                "(number) => Result<string, JsError>",
                "(number at) => roman(at).orBug(\"…\")",
            ),
            "function Result<string, JsError> sketch() { (number) => Result<string, JsError> write = roman\n return write(3) }",
        ),
        (
            "function Result<void, JsError> sketch() { () => void stop = «on(\"pick\", beep)?»\n stop()\n return Ok() }",
            hidden(
                "() => void",
                "() => Result<void, JsError>",
                "() => stop().orBug(\"…\")",
            ),
            "function Result<void, JsError> sketch() { () => Result<void, JsError> stop = on(\"pick\", beep)?\n return stop() }",
        ),
        (
            "function void sketch(Named by) { (number, Named) => void ring = «beep»\n ring(1, by) }",
            hidden(
                CALL,
                "(number, Named) => Result<void, JsError>",
                "(number at, Named by) => beep(at, by).orBug(\"…\")",
            ),
            "function Result<void, JsError> sketch(Named by) { (number, Named) => Result<void, JsError> ring = beep\n return ring(1, by) }",
        ),
        // The call itself, as when nothing holds the function.
        (
            "function string sketch() { return «roman(3)» }",
            T019::StillInResult { value: "string" }.into(),
            "function string sketch() { return roman(3).orBug(\"it writes any number\") }",
        ),
    ]);
}

/// `pen` is two signatures, for `"2d"` and for `"webgl"`. `open` has one for `"2d"`, and one for any other text.
#[test]
fn a_text_picks_the_signature_that_names_it() {
    DRAWING.assert_types(&[
        (
            "function Result<Circle, JsError> sketch() { return pen(\"2d\", 1) }",
            &[
                "\"2d\": \"2d\"",
                "1: number",
                "pen(\"2d\", 1): Result<Circle, JsError>",
            ],
        ),
        (
            "function Result<Named, JsError> sketch() { return pen(\"webgl\", 1) }",
            &[
                "\"webgl\": \"webgl\"",
                "1: number",
                "pen(\"webgl\", 1): Result<Named, JsError>",
            ],
        ),
        (
            "function Result<Circle, JsError> sketch() { return open(\"2d\") }",
            &["\"2d\": \"2d\"", "open(\"2d\"): Result<Circle, JsError>"],
        ),
        (
            "function Result<Named, JsError> sketch() { return open(\"3d\") }",
            &["\"3d\": string", "open(\"3d\"): Result<Named, JsError>"],
        ),
        (
            "function Result<Named, JsError> sketch(string kind) { return open(kind) }",
            &["kind: string", "open(kind): Result<Named, JsError>"],
        ),
    ]);
    DRAWING.assert_mistakes(vec![
        // "Where none fits, the errors are that one's", the first in the file's order.
        (
            "function Result<Circle, JsError> sketch() { return pen(«\"3d\"», 1) }",
            mismatch("string", "\"2d\""),
            "function Result<Circle, JsError> sketch() { return pen(\"2d\", 1) }",
        ),
        (
            "function Result<Circle, JsError> sketch(string kind) { return pen(«kind», 1) }",
            mismatch("string", "\"2d\""),
            "function Result<Named, JsError> sketch(string kind) { return open(kind) }",
        ),
        // The text has picked one, and the other argument is wrong for it.
        (
            "function Result<Named, JsError> sketch() { return pen(\"webgl\", «\"1\"») }",
            mismatch("string", "number"),
            "function Result<Named, JsError> sketch() { return pen(\"webgl\", 1) }",
        ),
        // What it gives is that signature's: a `Named` has no `radius`.
        (
            "function Result<number, JsError> sketch() { return «pen(\"webgl\", 1).radius» }",
            T014::NoSuchMember {
                ty: "Named",
                name: "radius",
            }
            .into(),
            "function Result<number, JsError> sketch() { return pen(\"2d\", 1).radius }",
        ),
    ]);
}
