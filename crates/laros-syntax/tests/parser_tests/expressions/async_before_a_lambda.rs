//! `async (number a) => …`: "The lambda without the word: one that waits needs none" (Language
//! specification → Lexical structure → Operators and punctuation). It's one error at the word, and
//! what follows reads as the lambda without it does. `async` is no keyword, so anywhere else it's a
//! name. The trees of two are among `words_of_other_languages`.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

fn no_async(input: &str) -> Diag {
    diag(
        Code::S149,
        at(input, "async", 0),
        "async",
        "Laros has no `async`",
        "Write the lambda without it: one that waits needs no word for it.",
    )
}

/// Each place of a value, with `§` for the lambda.
const PLACES: [(Entry, &str); 13] = [
    (Entry::Body, "x = §\ny = 1\n"),
    (Entry::Body, "§\ny = 1\n"),
    (Entry::Body, "a()\n§\ny = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "l.map(§)\ny = 1\n"),
    (Entry::Body, "f(§, async)\ny = 1\n"),
    (Entry::Body, "f(a: §)\ny = 1\n"),
    (Entry::Body, "x = [§, 2]\ny = 1\n"),
    (Entry::Body, "x = Todo { a: § }\ny = 1\n"),
    (Entry::Body, "x = if (a) § else b\ny = 1\n"),
    (Entry::Body, "match (a) { 1 => 5; 2 => § }\ny = 1\n"),
    (Entry::Content, "<p on:click=@{§}>a</p>\n"),
    (Entry::File, "Todo a = §\nrecord Below { string s }\n"),
];

const LAMBDAS: [&str; 5] = [
    "() => 1",
    "() => { g() }",
    "() => {\n    g()\n  }",
    "(number a) => a",
    "(List<string> a, () => void b) => g(a, b)",
];

#[test]
fn async_before_a_lambda_is_one_error_and_the_lambda_reads_as_without_it() {
    for (entry, place) in PLACES {
        for lambda in LAMBDAS {
            let right = check(entry, &place.replace('§', lambda));
            assert_eq!(right.diags, [], "{lambda:?} in {place:?}");
            let input = place.replace('§', &format!("async {lambda}"));
            let checked = check(entry, &input);
            assert_eq!(checked.diags, [no_async(&input)], "{input:?}");
            let tree = without_trivia(&checked.root());
            let word = tree
                .iter()
                .position(|line| line.trim_start() == "NAME \"async\"")
                .expect("the word is in the tree");
            assert_eq!(tree[word - 1].trim_start(), "ERROR", "{input:?}");
            let mut without = tree;
            without.drain(word - 1..=word);
            assert_eq!(without, without_trivia(&right.root()), "{input:?}");
        }
    }
}

/// A parameter with no type is a mistake of its own, as it is without the word, and has its error on a line
/// of its own.
#[test]
fn async_before_a_lambda_with_no_types_is_an_error_beside_the_ones_of_its_parameters() {
    let input = concat!(
        "x = async a => a\n",
        "x = async (\n  d) => d\n",
        "f(async (\n  b,\n  c) => g(b))\n",
        "y = 1\n",
    );
    let no_type = |name: &str, nth: usize, like: &str| {
        let at = at(input, name, nth);
        diag(
            Code::S103,
            at,
            name,
            &format!("`{name}` has no type"),
            &format!("Write it before the name, like `{like}`."),
        )
    };
    let word = |nth| Diag {
        at: at(input, "async", nth),
        ..no_async(input)
    };
    assert_parse(
        "async_before_lambdas_with_no_types",
        Entry::Body,
        input,
        &[
            word(0),
            word(1),
            no_type("d", 0, "string d"),
            word(2),
            no_type("b", 0, "string b"),
            no_type("c", 3, "string c"),
        ],
    );
}

/// JavaScript's `function` expression is the one mistake, and `async` part of it.
#[test]
fn async_before_a_function_expression_is_one_error_with_it() {
    let input = "x = async function () { g() }\ny = 1\n";
    assert_parse(
        "async_before_a_function_expression",
        Entry::Body,
        input,
        &[diag(
            Code::S096,
            at(input, "async function", 0),
            "async function",
            "a `function` expression is JavaScript's. In Laros, a function used as a value is a lambda",
            "Write a lambda, like () => { … }, with a type before each parameter.",
        )],
    );
}

#[test]
fn async_with_no_lambda_after_it_on_its_line_is_a_name() {
    assert_parse(
        "async_as_a_value",
        Entry::Body,
        "x = async (a)\nx = async(a, b)\nx = async\n(number a) => a\nasync\nasync = async + 1\n",
        &[],
    );
}

/// The error of JavaScript's `function` in the `§` of a place, whose `async` starts at `start`.
fn no_function(start: usize) -> Diag {
    diag(
        Code::S096,
        start..start + "async function".len(),
        "async function",
        "a `function` expression is JavaScript's. In Laros, a function used as a value is a lambda",
        "Write a lambda, like () => { … }, with a type before each parameter.",
    )
}

/// A name or a result's type changes nothing about it: only where a statement starts does a `function`
/// declare one.
#[test]
fn async_before_a_function_with_a_name_is_one_error_with_it_wherever_a_value_goes() {
    let functions = [
        "async function f() { }",
        "async function () { }",
        "async function f() { return 1 }",
        "async function f(a, b) { g(a) }",
        "async function number f(number a) { return a }",
        "async function f() {\n    await g()\n    return 1\n  }",
    ];
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, place) in PLACES {
        // Where a statement starts, in a `@{ }` too, a `function` with a name declares it.
        let starts_one = ["§\ny = 1\n", "a()\n§\ny = 1\n"].contains(&place);
        if starts_one || matches!(entry, Entry::Content) {
            continue;
        }
        for function in functions {
            all += 1;
            wrong.extend(differs((entry, place), function, "() => 1", no_function));
        }
    }
    assert_none(&wrong, all);
}

/// Above a line with a function, `async` is the name of a value.
#[test]
fn async_at_the_end_of_a_line_above_a_function_is_a_name() {
    assert_parse(
        "async_above_a_function",
        Entry::File,
        concat!(
            "number async = 1\n",
            "number z = async\n",
            "function number f() { return 1 }\n",
            "List<number> l = [\n  async\n]\n",
            "function number g() {\n",
            "  number y = async\n",
            "  function number h() { return y }\n",
            "  return async\n",
            "}\n",
        ),
        &[],
    );
}
