//! An element that stands in code an error skips. "Text inside a tag is plain text" (Language
//! specification → Markup → Text), there too: a bracket, a quote or a `//` in it does nothing to the
//! code around it, so the skipping ends where it does for an element with plain words, and there's
//! the one error.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, at, check, diag};

/// Code with one mistake before the element at `§`, which stands where a value can.
const SKIPPED: [&str; 11] = [
    "f(a b ?? §, 2)\ny = 1\n",
    "f(a if (c) § else 1, 2)\ny = 1\n",
    "f(a if (c) 1 else §, 2)\ny = 1\n",
    "f(a if (f(c)) § else 1, 2)\ny = 1\n",
    "x = [a b(() => §), 2]\ny = 1\n",
    "x = { a: 1 b: (if (c) § else 1), d: 2 }\ny = 1\n",
    "x = function(e) { if (c) § else { g() } }\ny = 1\n",
    "x = function(e) { for (T t of ts) § }\ny = 1\n",
    "x = function(e) { while (c) § }\ny = 1\n",
    "x = function(e) { return § }\ny = 1\n",
    "x = l.map(function(t) { return § })\ny = 1\n",
];

/// Text that would do something in code.
const TEXTS: [&str; 9] = [
    ":)", ":(", "d } e", "d { e", "d ] e", "it's", "5\" d", "http://x", "d /* e",
];

#[test]
fn an_elements_text_in_skipped_code_is_skipped_as_plain_words_are() {
    let mut wrong = Vec::new();
    for code in SKIPPED {
        for text in TEXTS {
            // Plain words that are as long.
            let words = "d".repeat(text.len());
            let read =
                |text: &str| check(Entry::Body, &code.replace('§', &format!("<i>{text}</i>")));
            let (checked, plain) = (read(text), read(&words));
            let [error] = &plain.diags[..] else {
                panic!("{code:?}: {:?}", plain.diags);
            };
            let last = |checked: &crate::Checked| {
                checked
                    .root()
                    .last_child()
                    .map(|node| without_trivia(&node))
            };
            let same = matches!(&checked.diags[..], [one] if (one.code, &one.at) == (error.code, &error.at));
            if !same || last(&checked) != last(&plain) {
                wrong.push(format!("{code:?} with {text:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, SKIPPED.len() * TEXTS.len());
}

/// A `<any>` that casts, and a `<p>` with no closing tag, open nothing that the line's own brackets
/// don't close: the function around them ends at its `}`, and what's below it stays.
#[test]
fn a_tag_with_no_end_in_a_skipped_function_ends_with_the_function() {
    for (name, line) in [
        (
            "cast_in_a_skipped_function_expression",
            "x = function(e) { g(<any>e.x) }",
        ),
        (
            "open_element_in_a_skipped_function_expression",
            "x = function(e) { return h(<p>a }",
        ),
    ] {
        let input = format!(
            "function void f() {{\n  {line}\n  h()\n}}\nrecord Below {{ string s }}\nnumber n = 1\n"
        );
        let expected = diag(
            Code::S096,
            at(&input, "function", 1),
            "function",
            "a `function` expression is JavaScript's. In Laros, a function used as a value is a lambda",
            "Write a lambda, like () => { … }, with a type before each parameter.",
        );
        let checked = assert_parse(name, Entry::File, &input, &[expected]);
        let below: Vec<SyntaxKind> = checked.root().children().map(|node| node.kind()).collect();
        assert_eq!(
            below,
            [
                SyntaxKind::FUNCTION_DECL,
                SyntaxKind::RECORD_DECL,
                SyntaxKind::VALUE_DECL
            ],
            "{input}"
        );
    }
}
