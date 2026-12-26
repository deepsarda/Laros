//! "Where a call of one is the value of a `const`, a `let` or a `var`, the line's error is the one about the
//! name": `len` in `const n = len(xs)`. "Where the file has a function of its own called that, the error is the
//! one about the `const`" (API reference → 3.10 JavaScript globals and what replaces them). The calls of React
//! and Node that declare something, like `useState` and `require`, are in `names_declared_as_in_react.rs`.

use laros_diagnostics::words::Place;

use crate::{
    assert_declares, assert_errors, assert_no_errors, assert_undeclared, not_laros, of_word,
    unknown_or_text,
};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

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

/// The calls, with marks around the name that isn't Laros's.
const CALLS: [&str; 14] = [
    "«len»(xs)",
    "«str»(count + 1)",
    "«range»(2, count)",
    "«not»(done && done)",
    "«parseInt»(title)",
    "«JSON.parse»(title)",
    "«Date.now»()",
    "«encodeURIComponent»(title)",
    "«fetch»(title)",
    "await «fetch»(title)",
    // These give nothing.
    "«print»(title)",
    "«console.log»(title)",
    "«useEffect»(() => { log.info(count) }, [count])",
    "«setTimeout»(() => { log.info(count) }, 500)",
];

/// What's between the marks of `call`.
fn marked(call: &str) -> &str {
    let (_, rest) = call.split_once('«').expect("a mark");
    rest.split_once('»').expect("a mark").0
}

#[test]
fn a_call_from_elsewhere_after_a_const_is_one_error_at_its_name_and_the_variable_is_declared() {
    for place in PLACES {
        for call in CALLS {
            for word in ["const", "let", "var"] {
                let written = format!("{word} n = {call}");
                let expected = [not_laros(marked(call))];
                assert_declares(place, (&written, ""), "«n»", &expected);
            }
        }
    }
}

/// What the row of each such name has the reader write, as the value of a variable with its type.
#[rustfmt::skip]
const RIGHT: [(&str, &str); 32] = [
    ("number", "xs.length"),
    ("number", "title.length"),
    ("number", "\"abc\".length"),
    ("number", "xs[0].length"),
    ("number", "xs.filter(kept).length"),
    ("number", "(title + title).length"),
    ("number", "List.range(0, count).length"),
    ("string", "\"@{count}\""),
    ("string", "\"@{count + 1}\""),
    ("string", "\"@{xs.length}\""),
    ("List<number>", "List.range(0, 5)"),
    ("List<number>", "List.range(0, count)"),
    ("List<number>", "List.range(0, xs.length)"),
    ("List<number>", "List.range(0, count + 1)"),
    ("List<number>", "List.range(2, count)"),
    ("boolean", "!done"),
    ("boolean", "!(done && done)"),
    ("boolean", "!(count == 1)"),
    ("boolean", "!xs.isEmpty()"),
    ("boolean", "count is string"),
    ("boolean", "xs[0] is string"),
    ("string", "\"hi @{title}\""),
    ("string", "\"@{title}@{count}\""),
    ("string", "\"hi\""),
    ("number", "math.max(count, 2)"),
    ("number", "random.number()"),
    ("number?", "number.parse(title)"),
    ("boolean", "math.isWhole(count)"),
    ("string", "json.stringify(xs)"),
    ("Instant", "time.now()"),
    ("string", "Url.encode(title)"),
    ("Result<number, DecodeError>", "json.parse<number>(title)"),
];

#[test]
fn what_laros_has_for_these_calls_has_no_error() {
    for (path, place) in PLACES {
        for (ty, value) in RIGHT {
            for changes in ["", "mut "] {
                // A file's constant never changes.
                if changes == "mut " && place.starts_with("List") {
                    continue;
                }
                println!("{changes}{ty} n = {value}");
                let file = place
                    .replace('§', &format!("{changes}{ty} n = {value}"))
                    .replace('¤', "n");
                let kept = "function boolean kept(string s) { return s != \"\" }\n";
                assert_no_errors(&[(path, &format!("{file}{kept}"))]);
            }
        }
    }
}

/// What the call is given is read as ever.
#[test]
fn a_name_given_to_such_a_call_is_looked_up() {
    for call in [
        "«len»(«wrong1»)",
        "«str»(«wrong1»)",
        "«not»(«wrong1»)",
        "«range»(«wrong1»)",
        "«print»(«wrong1»)",
    ] {
        println!("{call}");
        let file = format!("function void f() {{\n  const n = {call}\n  log.info(n)\n}}\n");
        let expected = [not_laros(marked(call)), unknown_or_text("wrong1")];
        assert_errors(&[(LR, &file)], &expected);
    }
}

/// With a type before the name, the call of the file's own function is right.
#[test]
fn a_function_of_the_files_own_leaves_the_error_to_the_const() {
    let own = "function number len(List<string> l) { return l.length }\n";
    let file = format!(
        "{own}function void f(List<string> xs) {{\n  «const» n = len(xs)\n  number m = len(xs)\n  log.info(n, m, len(xs))\n}}\n"
    );
    assert_errors(&[(LR, &file)], &[of_word("const", Place::Statement)]);
}

/// The names that a program is likeliest to have as its own.
const OWN: [&str; 13] = [
    "len",
    "str",
    "range",
    "not",
    "print",
    "onMount",
    "useEffect",
    "useContext",
    "useCallback",
    "useState",
    "require",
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
        assert_errors(&[(LR, &file)], &[of_word("const", Place::Statement)]);
    }
}
