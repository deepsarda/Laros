//! JavaScript's `function` where a value goes, `xs.map(function (a) { … })`, is one mistake, with
//! whatever is written before it and in its header: "a run of broken text is one error", and everything
//! around it stays intact (Compiler → 10. The front end → The parser → Recovery, rule 1). "What the
//! advice already writes is no error of its own" (Language specification → Declarations → The order of
//! parts), but only beside that advice: a function is never without any error there.

use laros_diagnostics::Code;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, check, diag};

/// The error of the function that's written as `function` and starts at `start`: at the word `function`
/// and the ones before it.
fn no_function(start: usize, function: &str) -> Diag {
    let word = function.find("function").expect("a function");
    let words = &function[..word + "function".len()];
    diag(
        Code::S096,
        start..start + words.len(),
        words,
        "a `function` expression is JavaScript's. In Laros, a function used as a value is a lambda",
        "Write a lambda, like () => { … }, with a type before each parameter.",
    )
}

/// Asserts that each of `functions` is one error in each of [`PLACES`], with each of `before` in front of
/// it, and that what stands around it reads as around a value. No other error is found that only isn't
/// shown because it's on the same line.
#[track_caller]
fn assert_one_error_each(before: &[&str], functions: &[&str]) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        for before in before {
            for function in functions {
                // The code in a string's `@{ }`, or in a quoted value's `@{ }`, stands on one line.
                let on_one_line = text.contains("\"c @{");
                // Where a statement starts, in markup's `@{ }` too, a `function` declares something.
                let starts_one = (text.contains("@{§") && entry == Entry::Content)
                    || text.contains("c()\n§")
                    || text.contains("c(); §");
                // An arm's `function` with a name declares it: a statement, which goes in braces there.
                let is_declared = text.contains("1 => §")
                    && before.is_empty()
                    && function.starts_with("function f");
                // A line that starts with a `-` may go on with the one above.
                let is_unclear = text.contains("c()\n§") && *before == "-";
                if (on_one_line && function.contains('\n'))
                    || (starts_one && before.is_empty())
                    || is_declared
                    || is_unclear
                {
                    continue;
                }
                all += 1;
                let written = format!("{before}{function}");
                let right = format!("{before}b");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    no_function(start + before.len(), function)
                }));
                let found = check(entry, &text.replace('§', &written)).found;
                if found.len() != 1 {
                    wrong.push(format!("{written:?} in {text:?}, not shown:\n  {found:?}"));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// What takes a value behind it.
const OPERATORS: [&str; 12] = [
    "a + ",
    "a - ",
    "a * ",
    "a == ",
    "a < ",
    "a && ",
    "a || ",
    "a ?? ",
    "a && b || ",
    "!",
    "-",
    "await ",
];

#[test]
fn a_function_with_words_before_it_is_one_error_behind_any_operator() {
    assert_one_error_each(
        &OPERATORS,
        &[
            "function f() { }",
            "async function () { }",
            "async function f() { }",
            "async function f(a, b) { return a }",
            "async function number f() { return 1 }",
            "private function f() { }",
            "static function f() { }",
            "private static async function f() { }",
        ],
    );
}

/// The words that other languages write before a declaration, and Laros has none of.
const WORDS: [&str; 20] = [
    "abstract",
    "async",
    "default",
    "extern",
    "final",
    "inline",
    "internal",
    "open",
    "override",
    "private",
    "protected",
    "pub",
    "public",
    "readonly",
    "sealed",
    "static",
    "suspend",
    "unsafe",
    "value",
    "virtual",
];

#[test]
fn a_function_with_words_before_it_is_one_error_wherever_a_value_starts() {
    let mut functions = vec![
        "static function () { }".to_owned(),
        "private static function f(a) { return a }".to_owned(),
        "private static function number f() { return 1 }".to_owned(),
    ];
    functions.extend(WORDS.map(|word| format!("{word} function f() {{ }}")));
    let functions: Vec<&str> = functions.iter().map(String::as_str).collect();
    assert_one_error_each(&["", "a + "], &functions);
}

/// Result types as TypeScript writes them. In the last ones, the first `{` isn't the body's.
const RESULT_TYPES: [&str; 8] = [
    "number",
    "void",
    "Promise<number>",
    "string[]",
    "string | null",
    "{ a: number }",
    "{ a: { b: number } }",
    "Promise<{ a: number }>",
];

#[test]
fn a_function_with_a_result_type_is_one_error_with_it() {
    let headers = [
        "function (a: number)",
        "function f(a: number)",
        "async function ()",
        "async function f(a)",
    ];
    let bodies = [
        "{ return a }",
        "{ }",
        "{\n    g(a)\n    return { b: a }\n  }",
    ];
    let mut functions = Vec::new();
    for header in headers {
        for result in RESULT_TYPES {
            for body in bodies {
                functions.push(format!("{header}: {result} {body}"));
            }
        }
    }
    let functions: Vec<&str> = functions.iter().map(String::as_str).collect();
    assert_one_error_each(&["", "a ?? "], &functions);
}

/// Such a word at the end of a value is a name, so no error is about it. Then the ones of the
/// declaration right after it, on its line, aren't told by any other.
#[test]
fn a_declaration_right_after_a_value_is_never_without_an_error() {
    let declarations = [
        "function f() { }",
        "function void f() { }",
        "function f(a) { return a }",
        "function f(): number { return 1 }",
        "record R { string s }",
        "component C() { <p>x</p> }",
        "mut number n = 1",
        "number n = 1",
        "const n = 1",
        "let f = () => 1",
        "class C { }",
    ];
    let (mut silent, mut all) = (Vec::new(), 0);
    for (entry, place) in [
        (Entry::Body, "x = §\ny = 1\n"),
        (Entry::Body, "return §\n"),
        (Entry::Body, "x = [§]\ny = 1\n"),
        (Entry::Body, "§\ny = 1\n"),
        (Entry::File, "number x = §\nrecord Below { string s }\n"),
    ] {
        for word in WORDS.iter().chain(&["export"]) {
            for value in ["", "a + ", "!", "b.", "a ?? ", "f()."] {
                for declaration in declarations {
                    let is_statement = place.starts_with('§') && value.is_empty();
                    all += 1;
                    let input = place.replace('§', &format!("{value}{word} {declaration}"));
                    if check(entry, &input).diags.is_empty() && !is_statement {
                        silent.push(input);
                    }
                }
            }
        }
    }
    assert_none(&silent, all);
}

/// Where such a word is a name, no error is about it, so the function behind it or below it keeps its
/// own: only an error that was given stands for another.
#[test]
fn a_function_after_a_name_like_such_a_word_keeps_its_own_error() {
    let no_type = |at: usize| {
        diag(
            Code::S103,
            at..at + 1,
            "f",
            "`f` has no return type",
            "Write it before the name, like `function void f()`.",
        )
    };
    let type_behind = |at: usize| {
        diag(
            Code::S104,
            at..at + ": Promise<number>".len(),
            ": Promise<number>",
            "`: Promise<number>` is in TypeScript's order: in Laros the type comes first",
            "Write `function number f`.",
        )
    };
    let (mut wrong, mut all) = (Vec::new(), 0);
    for word in WORDS {
        for before in [
            format!("x = b.{word} "),
            format!("x = {word}\n"),
            format!("x = a + {word}\n"),
            format!("x = !{word}\n"),
            format!("x = b.{word}\n"),
            format!("return b.{word}\n"),
        ] {
            let untyped = format!("{before}function f() {{ }}\n");
            let typed = format!("{before}function f(): Promise<number> {{ return 1 }}\n");
            let name = before.len() + "function ".len();
            for (input, expected) in [
                (untyped, no_type(name)),
                (typed, type_behind(name + "f()".len())),
            ] {
                all += 1;
                let diags = check(Entry::Body, &input).diags;
                if diags != [expected] {
                    wrong.push(format!("{input:?}\n  {diags:?}"));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// On the line below, a function is a statement of its own, whatever name the value above ends with.
#[test]
fn a_function_below_a_value_that_ends_with_such_a_word_has_no_error() {
    let mut wrong = Vec::new();
    let values = ["§", "z + §", "!§", "z.§", "z ?? §", "z && §", "f(§).§"];
    for word in WORDS {
        for value in values {
            let value = value.replace('§', word);
            for (entry, input) in [
                (
                    Entry::Body,
                    format!("x = {value}\nfunction number f() {{ return 1 }}\n"),
                ),
                (
                    Entry::Body,
                    format!("return {value}\nfunction void f() {{ }}\n"),
                ),
                (
                    Entry::File,
                    format!("number x = {value}\nfunction number f() {{ return 1 }}\n"),
                ),
            ] {
                let diags = check(entry, &input).diags;
                if !diags.is_empty() {
                    wrong.push(format!("{input:?}\n  {diags:?}"));
                }
            }
        }
    }
    assert_none(&wrong, 3 * WORDS.len() * values.len());
}

/// A `:` and a `{` behind a `)` that's no function's.
#[test]
fn a_colon_and_a_brace_behind_other_parentheses_read_as_ever() {
    let input = concat!(
        "x = { \"a\": (b), \"c\": { \"d\": 1 } }\n",
        "x = f(a: (b), c: { \"d\": 1 })\n",
        "x = [(b), { \"c\": 1 }]\n",
        "x = R { a: f(b), c: { \"d\": 1 } }\n",
        "x = if (a) (b) else { \"c\": 1 }\n",
        "x = match (a) { 1 => (b); _ => { \"c\": 1 } }\n",
        "f((number a) => { g(a) }, b: { \"c\": 1 })\n",
    );
    assert_parse(
        "colons_and_braces_behind_parentheses",
        Entry::Body,
        input,
        &[],
    );
}

/// The `:` of JavaScript's `? :` may follow a `)` or a function's `}`, and what's behind it is the other
/// value. The function's own error is on the same line, so it shows once the `?` is gone.
#[test]
fn the_colon_of_a_ternary_starts_no_result_type() {
    let ternary = |input: &str, first: &str| {
        let at = input.find('?').expect("a question mark");
        let fix = format!("Write if (a) {first} else {{ \"c\": 1 }}.");
        let message = "`? :` is JavaScript's, and Laros has no such operator";
        diag(Code::S059, at..at + 1, "?", message, &fix)
    };
    // The advice needs no parentheses around a name.
    for (value, advised) in [
        ("b", "b"),
        ("(b)", "b"),
        ("f(b)", "f(b)"),
        ("b.c(1)", "b.c(1)"),
    ] {
        let input = format!("x = a ? {value} : {{ \"c\": 1 }}\ny = 1\n");
        let expected = [ternary(&input, advised)];
        assert_eq!(check(Entry::Body, &input).diags, expected, "{input:?}");
    }
    for function in [
        "function () { g() }",
        "function f(b) { return b }",
        "function (b: number): number { return b }",
        "function (b): { d: number } { return b }",
        "function f(b): Promise<number> { return b }",
        "async function f(b): Promise<number> { return b }",
    ] {
        let input = format!("x = a ? {function} : {{ \"c\": 1 }}\ny = 1\n");
        let start = input.find(function).expect("the function");
        let both = [ternary(&input, "…"), no_function(start, function)];
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, both[..1], "{input:?}");
        assert_eq!(checked.found, both, "{input:?}");
    }
}
