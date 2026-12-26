//! A `function` below a value is a statement of its own, and a `:` or a `{` behind a `)` that's no function's
//! starts no result type and no body (Language specification → Declarations → Functions).

use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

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
