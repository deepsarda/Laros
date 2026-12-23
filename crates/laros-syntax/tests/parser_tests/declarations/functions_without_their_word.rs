//! A function is declared with the word `function`, then its return type (Language specification →
//! Declarations → Functions: `FunctionDecl = "function" ReturnType identifier …`). `number g() {
//! … }`, as C and Java write it, and `funtion`, with a letter lost or out of place, are each one
//! error that says to write the word, in a body, a store and at the top level alike. The lines
//! around the function stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// `S156` at `at_text`, which starts the function named `name` with the type `ty`.
fn write_function(input: &str, at_text: &str, written: &str, ty: &str, name: &str) -> Diag {
    diag(
        Code::S156,
        at(input, at_text, 0),
        at_text,
        &format!("Laros has no `{written}`"),
        &format!("Write a function, like function {ty} {name}() {{ … }}."),
    )
}

/// `S156` at the type and the name of a function that starts with them.
fn typed(input: &str, ty: &str, name: &str) -> Diag {
    let start = format!("{ty} {name}");
    write_function(input, &start, &format!("{start}(…)"), ty, name)
}

#[test]
fn a_function_that_starts_with_its_type_is_one_error() {
    let input = concat!(
        "number a(string s) { return 1 }\n",
        "export List<string> b() { return [] }\n",
        "@public expose void c() { a(\"x\") }\n",
        "store S {\n",
        "  mut number n = 0\n",
        "  number d() { return n }\n",
        "  function void e() { n = d() }\n",
        "}\n",
        "component C(boolean open) {\n",
        "  boolean? f(number x) { return null }\n",
        "  if (open) { void g() { a(\"y\") } }\n",
        "  <p>@{f(1)}</p>\n",
        "}\n",
        "function void h() {\n",
        "  number i() { return 1 }; a(\"z\")\n",
        "  number ok = i()\n",
        "}\n",
        "record R { string s }\n",
    );
    let checked = assert_parse(
        "functions_that_start_with_their_type",
        Entry::File,
        input,
        &[
            typed(input, "number", "a"),
            typed(input, "List<string>", "b"),
            typed(input, "void", "c"),
            typed(input, "number", "d"),
            typed(input, "boolean?", "f"),
            typed(input, "void", "g"),
            typed(input, "number", "i"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

#[test]
fn a_misspelled_function_is_one_error_at_the_word() {
    let input = concat!(
        "funtion void a() { }\n",
        "export fucntion number b(string s) { return 1 }\n",
        "@public expose functon List<string> c() { return [] }\n",
        "store S {\n",
        "  funcion number d() { return 1 }\n",
        "  mut number n = 0\n",
        "}\n",
        "function void e() {\n",
        "  funtion number f() { return 1 }\n",
        "  number ok = f()\n",
        "}\n",
    );
    let misspelled = |word: &str, ty: &str, name: &str| write_function(input, word, word, ty, name);
    let checked = assert_parse(
        "misspelled_functions",
        Entry::File,
        input,
        &[
            misspelled("funtion", "void", "a"),
            misspelled("fucntion", "number", "b"),
            misspelled("functon", "List<string>", "c"),
            misspelled("funcion", "number", "d"),
            diag(
                Code::S156,
                at(input, "funtion", 1),
                "funtion",
                "Laros has no `funtion`",
                "Write a function, like function number f() { … }.",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2);
}

/// A type and a name with no `(` start a value, a call has no type before its name, and a name
/// close to `function` is a name.
#[test]
fn a_value_a_call_and_a_name_like_function_are_none() {
    let input = concat!(
        "number a = g()\n",
        "function void f(number funtion) {\n",
        "  number b = (1)\n",
        "  g(1)\n",
        "  funtion = 2\n",
        "  number functions = funtion\n",
        "  mut List<string> c = g()\n",
        "}\n",
    );
    assert_parse("values_and_calls_of_functions", Entry::File, input, &[]);
}
