//! `never`: what `panic`, `unreachable`, `todo`, `redirect`, `raise` and `notFound` give, and a function of one's own that
//! returns it. It fits wherever a type is expected, and the code behind it knows what was tested (Language
//! specification → Types, `never`; Errors → Bugs).

use laros_diagnostics::messages::{T010, T015, T017};
use laros_diagnostics::{Arg, Message};

use crate::programs::{Around, Says, assert_no_row_is_wrong, assert_rows, wrong_rows};

const FUNCTION: Around = Around {
    path: "lib/a.lr",
    item: "a",
    before: "\
union Plan = Free | Pro | Team
function never stop(string why) { panic(\"stopped: @{why}\") }
function number run(number f()) { return f() }
function number a(number? n, string? name, boolean on, Plan plan) {
",
    after: "\n}\n",
};

const PAGE: Around = Around {
    path: "routes/a/page.lr",
    item: "A",
    before: "\
record Note { string text }
List<Note> notes = []
page A() {
  Note? note = notes.first
",
    after: "\n}\n",
};

const HANDLER: Around = Around {
    path: "ui/a.component.lr",
    item: "A",
    before: "\
component A(string address, Link? next, number? n) {
  <button on:click=@{() => {
",
    after: "\n  }}>a</button>\n}\n",
};

fn says(message: impl Into<Message>) -> Vec<Says> {
    vec![Says::Sentence(message.into())]
}

/// A function that returns a `number` has none to return then.
#[test]
fn a_path_that_never_goes_on_needs_no_return() {
    assert_rows(
        FUNCTION,
        &[
            ("panic(\"no\")", &["\"no\": string", "panic(\"no\"): never"]),
            ("unreachable()", &["unreachable(): never"]),
            ("return todo()", &["todo(): never"]),
            // A function of one's own that returns `never`.
            ("stop(\"no\")", &["\"no\": string", "stop(\"no\"): never"]),
            (
                "if (on) { return 1 } else { unreachable() }",
                &["on: boolean", "1: number", "unreachable(): never"],
            ),
            (
                "if (on) { return 1 }\npanic(\"it's off\")",
                &[
                    "on: boolean",
                    "1: number",
                    "\"it's off\": string",
                    "panic(\"it's off\"): never",
                ],
            ),
            (
                "match (plan) { Free => { return 1 }; Pro | Team => unreachable() }",
                &[
                    "plan: Plan",
                    "1: number",
                    "unreachable(): never",
                    "match (plan) { Free => { return 1 }; Pro | Team => unreachable() }: never",
                ],
            ),
        ],
        vec![],
    );
}

#[test]
fn never_fits_where_any_type_is_expected() {
    assert_rows(
        FUNCTION,
        &[
            // `x ?? panic("…")` has the type of `x` without its `?`.
            (
                "return n ?? panic(\"no n\")",
                &[
                    "n: number?",
                    "\"no n\": string",
                    "panic(\"no n\"): never",
                    "n ?? panic(\"no n\"): number",
                ],
            ),
            (
                "return n ?? stop(\"no n\")",
                &[
                    "n: number?",
                    "\"no n\": string",
                    "stop(\"no n\"): never",
                    "n ?? stop(\"no n\"): number",
                ],
            ),
            (
                "return if (on) 1 else todo()",
                &[
                    "on: boolean",
                    "1: number",
                    "todo(): never",
                    "if (on) 1 else todo(): number",
                ],
            ),
            (
                "return match (plan) { Free => 1; Pro | Team => unreachable() }",
                &[
                    "plan: Plan",
                    "1: number",
                    "unreachable(): never",
                    "match (plan) { Free => 1; Pro | Team => unreachable() }: number",
                ],
            ),
            // The lambda has the return type that `run` asks for.
            (
                "return run(() => panic(\"no\"))",
                &[
                    "\"no\": string",
                    "panic(\"no\"): never",
                    "() => panic(\"no\"): () => number",
                    "run(() => panic(\"no\")): number",
                ],
            ),
        ],
        vec![],
    );
}

#[test]
fn code_behind_a_test_that_never_goes_on_knows_the_value() {
    let ends = [
        (
            "panic(\"no n\")",
            vec!["\"no n\": string", "panic(\"no n\"): never"],
        ),
        ("unreachable()", vec!["unreachable(): never"]),
        ("todo()", vec!["todo(): never"]),
        (
            "stop(\"no n\")",
            vec!["\"no n\": string", "stop(\"no n\"): never"],
        ),
    ];
    let mut wrong = Vec::new();
    for (end, its_types) in &ends {
        let row = format!("if (n == null) {{ {end} }}\nreturn n + 1");
        let mut types = vec!["n: number?", "null: number?", "n == null: boolean"];
        types.extend(its_types);
        types.extend(["n: number", "1: number", "n + 1: number"]);
        wrong.extend(wrong_rows(FUNCTION, &[(&row, &types)], vec![]));
    }
    assert_no_row_is_wrong(ends.len(), &wrong);
}

/// The right side of `??` runs in the middle of an expression, and tests nothing for the code behind it.
#[test]
fn a_default_that_never_goes_on_tells_the_code_behind_it_nothing() {
    assert_rows(
        FUNCTION,
        &[],
        vec![(
            "number m = n ?? panic(\"no n\")\nreturn m + «n»",
            says(T010::MaybeNull { found: "number?" }),
        )],
    );
}

#[test]
fn a_page_ends_with_redirect_and_not_found() {
    assert_rows(
        PAGE,
        &[
            (
                "Note x = note ?? redirect(\"/\")\n<p>a</p>",
                &[
                    "notes: List<Note>",
                    "notes.first: Note?",
                    "note: Note?",
                    "\"/\": Link",
                    "redirect(\"/\"): never",
                    "note ?? redirect(\"/\"): Note",
                ],
            ),
            (
                "Note x = note ?? notFound\n<p>a</p>",
                &[
                    "notes: List<Note>",
                    "notes.first: Note?",
                    "note: Note?",
                    "notFound: never",
                    "note ?? notFound: Note",
                ],
            ),
            (
                "if (note == null) { redirect(\"/\") }\n<p>@{note.text}</p>",
                &[
                    "notes: List<Note>",
                    "notes.first: Note?",
                    "note: Note?",
                    "null: Note?",
                    "note == null: boolean",
                    "\"/\": Link",
                    "redirect(\"/\"): never",
                    "note: Note",
                    "note.text: string",
                ],
            ),
            (
                "if (note == null) { notFound }\n<p>@{note.text}</p>",
                &[
                    "notes: List<Note>",
                    "notes.first: Note?",
                    "note: Note?",
                    "null: Note?",
                    "note == null: boolean",
                    "notFound: never",
                    "note: Note",
                    "note.text: string",
                ],
            ),
        ],
        vec![],
    );
}

/// It's a click on a link, and the handler goes on behind it.
#[test]
fn navigate_ends_nothing() {
    assert_rows(
        HANDLER,
        &[
            (
                "navigate(\"/\")",
                &[
                    "\"/\": Link",
                    "navigate(\"/\"): void",
                    "() => { navigate(\"/\") }: () => void",
                ],
            ),
            (
                "navigate(\"/\", replace: true)",
                &[
                    "\"/\": Link",
                    "true: boolean",
                    "navigate(\"/\", replace: true): void",
                    "() => { navigate(\"/\", replace: true) }: () => void",
                ],
            ),
        ],
        vec![(
            "number? now = n\nif (now == null) { navigate(\"/\") }\nnumber x = «now» + 1",
            says(T010::MaybeNull { found: "number?" }),
        )],
    );
}

#[test]
fn navigate_takes_a_link() {
    assert_rows(
        HANDLER,
        &[
            (
                "Link there = \"/\"\nnavigate(there)",
                &[
                    "\"/\": Link",
                    "there: Link",
                    "navigate(there): void",
                    "() => { Link there = \"/\" navigate(there) }: () => void",
                ],
            ),
            (
                "navigate(next ?? \"/\")",
                &[
                    "next: Link?",
                    "\"/\": Link",
                    "next ?? \"/\": Link",
                    "navigate(next ?? \"/\"): void",
                    "() => { navigate(next ?? \"/\") }: () => void",
                ],
            ),
        ],
        vec![
            (
                "navigate(«3»)",
                says(T010::Mismatch {
                    found: "number",
                    expected: "Link",
                }),
            ),
            (
                "«navigate()»",
                says(T015::MissingArg {
                    callee: "navigate",
                    name: "to",
                }),
            ),
            (
                "navigate(\"/\", replace: «1»)",
                says(T010::Mismatch {
                    found: "number",
                    expected: "boolean",
                }),
            ),
            // Text that comes from somewhere could lead anywhere.
            (
                "navigate(«address»)",
                says(T010::StringForLink { found: "string" }),
            ),
        ],
    );
}

#[test]
fn an_address_from_elsewhere_is_made_a_link_first() {
    let page = Around {
        path: "routes/a/page.lr",
        item: "A",
        before: "string address = \"/\"\nLink there = \"/\"\npage A() {\n",
        after: "\n}\n",
    };
    assert_rows(
        page,
        &[
            (
                "redirect(there)",
                &["there: Link", "redirect(there): never"],
            ),
            ("<a href=@{there}>a</a>", &["there: Link"]),
        ],
        vec![
            (
                "redirect(«address»)",
                says(T010::StringForLink { found: "string" }),
            ),
            (
                "redirect(«3»)",
                says(T010::Mismatch {
                    found: "number",
                    expected: "Link",
                }),
            ),
        ],
    );
}

#[test]
fn what_stops_the_work_takes_its_message_and_nothing_else() {
    assert_rows(
        FUNCTION,
        &[],
        vec![
            ("panic(«3»)", says(T010::NumberForText {})),
            (
                "«panic()»",
                says(T015::MissingArg {
                    callee: "panic",
                    name: "message",
                }),
            ),
            (
                "«unreachable(\"no\")»",
                says(T015::WrongArgCount {
                    callee: "unreachable",
                    expected: "0 arguments",
                    found: Arg::Count(1),
                }),
            ),
            (
                "return «todo(\"later\")»",
                says(T015::WrongArgCount {
                    callee: "todo",
                    expected: "0 arguments",
                    found: Arg::Count(1),
                }),
            ),
        ],
    );
}

/// A `while (true)` that no `break` leaves only ends with a `return`, so the code never gets behind it.
#[test]
fn a_while_true_without_a_break_needs_no_return_behind_it() {
    let function = Around {
        path: "lib/a.lr",
        item: "a",
        before: "function number ",
        after: "\n",
    };
    let needs_one = || says(T017::MissingReturn { expected: "number" });
    assert_rows(
        function,
        &[
            (
                "a(boolean on) { while (true) { if (on) { return 1 } } }",
                &["true: boolean", "on: boolean", "1: number"],
            ),
            // This `break` leaves the loop inside.
            (
                "a(List<number> all) { while (true) { for (number n of all) { if (n > 3) { break } }\n return 1 } }",
                &[
                    "true: boolean",
                    "all: List<number>",
                    "n: number",
                    "3: number",
                    "n > 3: boolean",
                    "1: number",
                ],
            ),
            // In one branch.
            (
                "a(boolean on) { if (on) { return 1 }\n while (true) { if (on) { return 2 } } }",
                &[
                    "on: boolean",
                    "1: number",
                    "true: boolean",
                    "on: boolean",
                    "2: number",
                ],
            ),
        ],
        vec![
            (
                "«a»(boolean on) { while (true) { if (on) { break } } }",
                needs_one(),
            ),
            (
                "«a»(boolean on) { while (true) { if (on) { return 1 }\n if (!on) { break } } }",
                needs_one(),
            ),
            // It may be `false` before the first round.
            ("«a»(boolean on) { while (on) { return 1 } }", needs_one()),
            (
                "«a»(boolean on) { if (on) { while (true) { if (on) { return 1 } } } }",
                needs_one(),
            ),
        ],
    );
}

/// "Only a `never` expression fits it, so a function that returns `never` must end in one."
#[test]
fn a_function_that_returns_never_must_end_in_one() {
    let function = Around {
        path: "lib/a.lr",
        item: "a",
        before: "function never ",
        after: "\n",
    };
    assert_rows(
        function,
        &[(
            "a(string why) { panic(why) }",
            &["why: string", "panic(why): never"],
        )],
        vec![
            (
                "«a»() { log.info(\"a\") }",
                says(T017::MissingReturn { expected: "never" }),
            ),
            (
                "«a»(boolean on) { if (on) { panic(\"a\") } }",
                says(T017::MissingReturn { expected: "never" }),
            ),
            (
                "a() { return «1» }",
                says(T010::Mismatch {
                    found: "number",
                    expected: "never",
                }),
            ),
        ],
    );
}
