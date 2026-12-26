//! `const add = (a: number, b: number) => a + b`, and with `let`, `var` or `async`: "one error at the word
//! in front: "A function in Laros starts with the word `function`"" (Language specification →
//! Declarations → The order of parts).

use laros_diagnostics::messages::S196;

use crate::around::{assert_none, differs};
use crate::{EXPORTS, Entry, assert_parse, at, diag};

/// What's written after the name.
const FUNCTIONS: [&str; 14] = [
    "() => 1",
    "(a: number, b: number) => a + b",
    "(a: number, b: number): number => a + b",
    "(a?: number, b = 1) => a",
    "a => a + 1",
    "_ => g()",
    "<T>(a: T): T => a",
    "<T extends Named>(a: T): string => a.name",
    "(): void => { g() }",
    "async (id: string): Promise<User> => { return get(id) }",
    "async () => {\n  await g()\n}",
    "function () { g() }",
    "function (a, b) { return a + b }",
    "async function named(a: number) { return a }",
];

#[test]
fn a_function_kept_in_a_variable_is_one_error_at_the_word_in_front() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    let places = [
        (Entry::File, "§\nrecord R { string s }\n"),
        (Entry::File, "number n = 1\n§;\n"),
        (
            Entry::File,
            "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        ),
        (Entry::File, "store S {\n  §\n  number n = 1\n}\n"),
        (Entry::Body, "§\ny = 2\n"),
        (Entry::Body, "f(() => {\n  §\n  g()\n})\n"),
    ];
    let exported =
        EXPORTS.map(|(entry, export)| (entry, "§\nrecord R { string s }\n", "export ", export));
    for (entry, text, before, kept) in places
        .map(|(entry, text)| (entry, text, "", ""))
        .into_iter()
        .chain(exported)
    {
        let right = format!("{kept}function void f() {{ g() }}");
        for word in ["const", "let", "var"] {
            for function in FUNCTIONS {
                all += 1;
                let written = format!("{before}{word} f = {function}");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    let start = start + before.len();
                    let at = start..start + word.len();
                    diag(S196::FunctionInAVariable {}, at, word)
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// An arrow with a type before its name is Laros's own, so nothing here is an error.
#[test]
fn a_lambda_with_its_type_before_the_name_is_valid() {
    assert_parse(
        "lambdas_with_their_type_before_the_name",
        Entry::File,
        concat!(
            "(number, number) => number add = (number a, number b) => a + b\n",
            "() => void run = () => { g() }\n",
            "component A() {\n",
            "  () => void close = () => { open = false }\n",
            "  <button on:click=@{close}>a</button>\n",
            "}\n",
        ),
        &[],
    );
}

#[test]
fn the_trees_of_functions_kept_in_a_variable() {
    let input = concat!(
        "const add = (a: number, b: number) => a + b\n",
        "component A() {\n",
        "  const close = async function (e) { open = false }\n",
        "  <button on:click=@{close}>a</button>\n",
        "}\n",
    );
    let error = |nth| {
        diag(
            S196::FunctionInAVariable {},
            at(input, "const", nth),
            "const",
        )
    };
    assert_parse(
        "functions_kept_in_a_variable",
        Entry::File,
        input,
        &[error(0), error(1)],
    );
}
