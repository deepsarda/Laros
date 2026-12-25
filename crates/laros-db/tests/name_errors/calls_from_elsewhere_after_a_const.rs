//! "Where the name tells the value and its type, both together are one error, whose advice is the Laros
//! form: `const n = len(xs)` gets 'Write its type, and `xs.length`, like `number n = xs.length`.' One that gives no value, like `useEffect` or `onMount`, is told to write
//! its statement, and nothing about a type. It goes by the name alone, even where the file has a
//! function of its own called that" (API reference → 3.10 JavaScript globals and what replaces them).
//! So are the calls of JavaScript's own globals there, like `Math.max(a, b)` and `parseInt(text)`.
//! The calls of React and Node that declare something, like `useState` and `require`, are in
//! `names_declared_as_in_react.rs`.

use laros_diagnostics::{Arg, NoteId, messages::S156};

use crate::{
    Expected, assert_declares, assert_errors, assert_no_errors, assert_undeclared, error,
    not_laros, unknown,
};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// `S156`, at the declaration's word or at the function's name.
fn no(name: &str, fix: impl Into<Arg>) -> Expected {
    error(S156 { word: name, fix })
}

/// The error of a declaration with `word` whose value is `value` in Laros, where `declared` is all of it.
fn write_its_type(word: &str, value: &str, declared: &str) -> Expected {
    no(word, NoteId::WriteItsTypeAndValue.with([value, declared]))
}

/// Where a declaration stands, with `§` for it and `¤` for what's read below it. Each has the same
/// four names beside it, of the types that the calls want.
const PLACES: [(&str, &str); 4] = [
    (
        LR,
        "List<string> xs = []\nnumber count = 1\nstring title = \"a\"\nboolean done = true\n§\nfunction void f() { log.info(¤) }\n",
    ),
    (
        LR,
        "function void f(List<string> xs, number count, string title, boolean done) {\n  §\n  log.info(¤)\n}\n",
    ),
    (
        LR,
        "function void f(List<string> xs, number count, string title, boolean done) {\n  if (done) {\n    §\n    log.info(¤)\n  }\n}\n",
    ),
    (
        COMPONENT,
        "component C(List<string> xs, number count, string title, boolean done) {\n  §\n  <p title=@{title}>@{[¤]}</p>\n}\n",
    ),
];

/// The words that declare a value, and what Laros writes for them.
const WORDS: [(&str, &str); 3] = [("const", ""), ("let", "mut "), ("var", "mut ")];

/// The calls that give a value, and what they are in Laros: the type and the value, "with the code's own
/// names and values".
#[rustfmt::skip]
const VALUES: [(&str, &str, &str); 33] = [
    ("len(xs)", "number", "xs.length"),
    ("len(title)", "number", "title.length"),
    ("len(\"abc\")", "number", "\"abc\".length"),
    ("len(xs[0])", "number", "xs[0].length"),
    ("len(xs.filter(kept))", "number", "xs.filter(kept).length"),
    ("len(title + title)", "number", "(title + title).length"),
    ("len(range(count))", "number", "List.range(0, count).length"),
    ("str(count)", "string", "\"@{count}\""),
    ("str(count + 1)", "string", "\"@{count + 1}\""),
    ("str(xs.length)", "string", "\"@{xs.length}\""),
    ("str(len(xs))", "string", "\"@{xs.length}\""),
    ("range(5)", "List<number>", "List.range(0, 5)"),
    ("range(count)", "List<number>", "List.range(0, count)"),
    ("range(xs.length)", "List<number>", "List.range(0, xs.length)"),
    ("range(count + 1)", "List<number>", "List.range(0, count + 1)"),
    ("range(2, count)", "List<number>", "List.range(2, count)"),
    ("not(done)", "boolean", "!done"),
    ("not(done && done)", "boolean", "!(done && done)"),
    ("not(count == 1)", "boolean", "!(count == 1)"),
    ("not(xs.isEmpty())", "boolean", "!xs.isEmpty()"),
    ("typeof(count)", "boolean", "count is string"),
    ("typeof(xs[0])", "boolean", "xs[0] is string"),
    ("f\"hi {title}\"", "string", "\"hi @{title}\""),
    ("f'hi {title}'", "string", "\"hi @{title}\""),
    ("f\"{title}{count}\"", "string", "\"@{title}@{count}\""),
    ("f\"hi\"", "string", "\"hi\""),
    ("Math.max(count, 2)", "number", "math.max(count, 2)"),
    ("Math.random()", "number", "random.number()"),
    ("parseInt(title)", "number?", "number.parse(title)"),
    ("Number.isInteger(count)", "boolean", "math.isWhole(count)"),
    ("JSON.stringify(xs)", "string", "json.stringify(xs)"),
    ("Date.now()", "Instant", "time.now()"),
    ("encodeURIComponent(title)", "string", "Url.encode(title)"),
];

/// The statements that are written alone, "`effect { … }`" for example.
const PRINT: NoteId = NoteId::UseLogInfo;
const EFFECT: NoteId = NoteId::UseEffectOrMount;

const AFTER: NoteId = NoteId::UseAfter;

/// The calls that give nothing, with marks around the name, and the advice for each.
#[rustfmt::skip]
const STATEMENTS: [(&str, NoteId); 11] = [
    ("«print»(title)", PRINT),
    ("«println»(title)", PRINT),
    ("«printf»(\"a\", count)", PRINT),
    ("«useEffect»(() => { log.info(count) }, [count])", EFFECT),
    ("«useEffect»(() => log.info(count))", EFFECT),
    ("«useLayoutEffect»(() => { log.info(count) }, [])", EFFECT),
    ("«onMount»(() => { log.info(count) })", EFFECT),
    ("React.«useEffect»(() => { log.info(count) }, [count])", EFFECT),
    ("React.«useLayoutEffect»(() => { log.info(count) }, [])", EFFECT),
    ("«console.log»(title)", PRINT),
    ("«setTimeout»(() => { log.info(count) }, 500)", AFTER),
];

/// What's between the marks of `call`.
fn marked(call: &str) -> &str {
    let (_, rest) = call.split_once('«').expect("a mark");
    rest.split_once('»').expect("a mark").0
}

const WITH_KEPT: &str = "function boolean kept(string s) { return s != \"\" }\n";

#[test]
fn a_call_that_gives_a_value_is_one_error_with_its_type_and_its_laros_form() {
    for (path, place) in PLACES {
        for (call, ty, value) in VALUES {
            for (word, changes) in WORDS {
                // A file's constant never changes.
                let changes = if place.starts_with("List") {
                    ""
                } else {
                    changes
                };
                let expected = write_its_type(word, value, &format!("{changes}{ty} n = {value}"));
                assert_declares(
                    (path, &format!("{place}{WITH_KEPT}")),
                    (&format!("«{word}» n = {call}"), ""),
                    "«n»",
                    &[expected],
                );
            }
        }
    }
}

/// "Its advice is what works in Laros": written as it says, the file has no error.
#[test]
fn what_the_advice_writes_for_a_call_has_no_error() {
    for (path, place) in PLACES {
        for (_, ty, value) in VALUES {
            for changes in ["", "mut "] {
                // A file's constant never changes.
                if changes == "mut " && place.starts_with("List") {
                    continue;
                }
                println!("{changes}{ty} n = {value}");
                let file = place
                    .replace('§', &format!("{changes}{ty} n = {value}"))
                    .replace('¤', "n");
                assert_no_errors(&[(path, &format!("{file}{WITH_KEPT}"))]);
            }
        }
    }
}

#[test]
fn a_call_that_gives_no_value_is_one_error_that_says_nothing_of_a_type() {
    for (path, place) in PLACES {
        for (call, statement) in STATEMENTS {
            let fix = NoteId::WriteOnlyItsStatement.with([statement]);
            for (word, _) in WORDS {
                assert_declares(
                    (path, place),
                    (&format!("{word} n = {call}"), ""),
                    "«n»",
                    &[no(marked(call), fix.clone())],
                );
            }
        }
    }
}

/// JavaScript's names tell no type here. The advice for `JSON.parse` has a `…` for it, and `fetch`, whose
/// answer has more than one form in Laros, is the line's error by its own row.
#[test]
fn a_call_that_gives_a_value_of_any_type_is_one_error_that_leaves_the_type_open() {
    let parse = NoteId::WriteItsTypeAndValue.with([
        "json.parse<…>(title)",
        "Result<…, DecodeError> n = json.parse<…>(title)",
    ]);
    let http = NoteId::WriteItsTypeAndUse.with([Arg::from("… n"), Arg::from(NoteId::UseHttp)]);
    for (path, place) in PLACES {
        let fetch = not_laros("fetch");
        for (written, expected) in [
            (
                "«const» n = JSON.parse(title)",
                vec![no("const", parse.clone())],
            ),
            ("const n = «fetch»(title)", vec![fetch.clone()]),
            ("const n = await «fetch»(title)", vec![fetch.clone()]),
            (
                "«const» n =\n    «fetch»(title)",
                vec![no("const", http.clone()), fetch],
            ),
        ] {
            assert_declares((path, place), (written, ""), "«n»", &expected);
        }
    }
    assert_no_errors(&[(
        LR,
        "function void f(string title) {\n  Result<number, DecodeError> n = json.parse<number>(title)\n  log.info(n)\n}\n",
    )]);
}

/// With a type after the name, as TypeScript has it, there's no type to ask for.
#[test]
fn a_call_after_a_name_with_its_type_is_one_error_that_writes_the_declaration() {
    for (path, place) in PLACES {
        for (written, declared) in [
            ("«const» n: number = len(xs)", "number n = xs.length"),
            ("«const» n: string = str(count)", "string n = \"@{count}\""),
            (
                "«const» n: List<number> = range(5)",
                "List<number> n = List.range(0, 5)",
            ),
            ("«const» n: boolean = not(done)", "boolean n = !done"),
            (
                "«const» n: string = f\"hi {title}\"",
                "string n = \"hi @{title}\"",
            ),
            // Text that's no number gives `null` in Laros.
            (
                "«const» n: number = parseInt(title)",
                "number? n = number.parse(title)",
            ),
        ] {
            assert_declares(
                (path, place),
                (written, ""),
                "«n»",
                &[no("const", NoteId::WriteType.with([declared]))],
            );
        }
    }
}

/// What the call is given is read as ever.
#[test]
fn a_name_given_to_such_a_call_is_looked_up() {
    for (written, value, declared) in [
        (
            "«const» n = len(«wrong1»)",
            "wrong1.length",
            "number n = wrong1.length",
        ),
        (
            "«let» n = str(«wrong1»)",
            "\"@{wrong1}\"",
            "mut string n = \"@{wrong1}\"",
        ),
        (
            "«var» n = not(«wrong1»)",
            "!wrong1",
            "mut boolean n = !wrong1",
        ),
        (
            "«const» n = range(«wrong1»)",
            "List.range(0, wrong1)",
            "List<number> n = List.range(0, wrong1)",
        ),
    ] {
        println!("{written}");
        let file = format!("function void f() {{\n  {written}\n  log.info(n)\n}}\n");
        assert_errors(
            &[(LR, &file)],
            &[
                write_its_type(marked(written), value, declared),
                unknown("wrong1", None),
            ],
        );
    }
}

/// "It goes by the name alone, even where the file has a function of its own called that, since such a
/// line is an error in any case." With a type before the name, the call is the function's.
#[test]
fn a_function_of_the_files_own_is_told_the_laros_form_after_a_const_alone() {
    let own = "function number len(List<string> l) { return l.length }\n";
    let file = format!(
        "{own}function void f(List<string> xs) {{\n  «const» n = len(xs)\n  number m = len(xs)\n  log.info(n, m, len(xs))\n}}\n"
    );
    assert_errors(
        &[(LR, &file)],
        &[write_its_type("const", "xs.length", "number n = xs.length")],
    );
}

/// The names that a program is likeliest to have as its own.
const OWN: [&str; 11] = [
    "len",
    "str",
    "range",
    "not",
    "print",
    "onMount",
    "useEffect",
    "useContext",
    "useCallback",
    "parseInt",
    "fetch",
];

#[test]
fn a_typed_value_from_a_function_of_the_files_own_has_no_error() {
    for name in OWN {
        for (text, declaration, uses) in [
            (
                "§\nfunction void go() { log.info(¤) }\n",
                "function number NAME(number a) { return a }\nnumber n = NAME(1)",
                "«NAME»(2), «n»",
            ),
            (
                "§\nfunction void go() { mut number n = «NAME»(1); n = «NAME»(n); log.info(n) }\n",
                "function number NAME(number a) { return a }",
                "",
            ),
        ] {
            let text = text.replace("NAME", name);
            let declaration = declaration.replace("NAME", name);
            if uses.is_empty() {
                println!("{name}");
                assert_undeclared(&[(LR, &text.replace('§', ""))]);
                let file = text.replace('§', &declaration).replace(['«', '»'], "");
                assert_no_errors(&[(LR, &file)]);
            } else {
                let uses = uses.replace("NAME", name);
                assert_declares((LR, &text), (&declaration, ""), &uses, &[]);
            }
        }
    }
}

/// `const` is the one mistake where Laros has what's called: a function of the file's own, a method, or a
/// function of the standard library.
#[test]
fn a_call_of_anything_else_after_a_const_is_the_error_of_the_const_alone() {
    for call in [
        "total(xs)",
        "lens(xs)",
        "xs.join(\", \")",
        "tools.len(xs)",
        "tools.print(xs)",
        "number.parse(\"1\")",
        "math.max(1, 2)",
    ] {
        println!("{call}");
        let file = format!(
            "import * as tools from \"tools\"\nfunction number total(List<string> l) {{ return l.length }}\nfunction number lens(List<string> l) {{ return l.length }}\nfunction void f(List<string> xs) {{\n  «const» n = {call}\n  log.info(n, tools)\n}}\n"
        );
        assert_errors(&[(LR, &file)], &[no("const", "Write a type, like … n.")]);
    }
}
