//! A one-line string whose `@{` closes on a later line, with a mistake of the lexer's own on the
//! lines between, like an escape that isn't one. "A `@{` closed on a later line, with the string's own
//! quote after its `}` on that line, takes the lines between with it" (Compiler → 10. The front end →
//! The parser → Recovery → 3. Lines), so that mistake is no error of its own, in broken code either.

use std::panic::catch_unwind;

use laros_diagnostics::Code;
use laros_syntax::SyntaxNode;

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Strings with a mistake below the line of their `@{`.
const STRINGS: &[&str] = &[
    "\"@{\n\"\\q\"}\"",
    "\"total @{price +\n\"\\d\"}\"",
    "\"@{f(\n\"\\q\",\n  \"a \\d\")}\"",
    "\"a @{b +\n\"\\q\" + \"\\u{zz}\"} c @{d}\"",
    "\"@{() => {\n  g(\"\\q\")\n}}\"",
    "\"@{a +\n\"\"\"\\q\"\"\"}\"",
    "\"@{a +\n// b\n  c}\"",
    "\"@{a +\n  /* b */ c}\"",
];

/// `text` with what's right, and as long, in the place of each mistake of [`STRINGS`].
fn put_right(text: &str) -> String {
    text.replace("\\q", "\\n")
        .replace("\\d", "\\t")
        .replace("\\u{zz}", "\\u{41}")
        .replace("// b", "    ")
        .replace("/* b */", "       ")
}

/// Broken code of many kinds, with `§` for the string: it stands in code that's skipped, in a part
/// that's read as another language's, or beside the mistake.
const BROKEN: &[(Entry, &str)] = &[
    // At the top level of a file.
    (Entry::File, "x §\n"),
    (Entry::File, "x = §\n"),
    (Entry::File, "f(§)\n"),
    (Entry::File, "if (a) { b(§) }\n"),
    (Entry::File, "function f({ a = § }) { }\n"),
    (Entry::File, "function void f({ a = § }: P) { g() }\n"),
    (Entry::File, "function void f([a = §]) { g() }\n"),
    (Entry::File, "function void f(string a = § b) { g() }\n"),
    (Entry::File, "component C({ a = § }) { <p>a</p> }\n"),
    (Entry::File, "const f = ({ a = § }) => { g(a) }\n"),
    (Entry::File, "const { a = § } = b\n"),
    (Entry::File, "class A { b = §; c() { return b } }\n"),
    (Entry::File, "class A { b() { return § } }\n"),
    (Entry::File, "enum A { B = § }\n"),
    (Entry::File, "import a from §\n"),
    (Entry::File, "record R { string s = § t }\n"),
    // In a body.
    (Entry::Body, "x §\n"),
    (Entry::Body, "x = a b §\n"),
    (Entry::Body, "x = [a b §]\n"),
    (Entry::Body, "x = f(a b(§), c)\n"),
    (Entry::Body, "x = { a: 1 § }\n"),
    (Entry::Body, "x = a + * §\n"),
    (Entry::Body, "x = a ? § : b\n"),
    (Entry::Body, "x = function(e) { g(§) }\n"),
    (Entry::Body, "l.map(({ a = § }) => a)\n"),
    (Entry::Body, "const { a = § } = b\n"),
    (Entry::Body, "for ({ a = § } of l) { g() }\n"),
    (Entry::Body, "switch (§) { case 1: g() }\n"),
    (Entry::Body, "try { g(§) } catch (e) { h(e) }\n"),
    (Entry::Body, "if § { g() }\n"),
    (Entry::Body, "if (a § b) { g() }\n"),
    (Entry::Body, "match (a) { § b => c }\n"),
    (Entry::Body, "x = <p title={§}>b</p>\n"),
    (Entry::Body, "x = <p title=`${§}`>b</p>\n"),
    (Entry::Body, "x = <p {...f(§)}>b</p>\n"),
    (Entry::Body, "x = <p title=@{a b §}>c</p>\n"),
    // In content.
    (Entry::Content, "<p>@{a b §}</p>\n"),
    (Entry::Content, "<p>@if (a §) { <b>c</b> }</p>\n"),
    (Entry::Content, "<p>@for (a b §) { <b>c</b> }</p>\n"),
    (Entry::Content, "<p>@else { @{§} }</p>\n"),
];

/// Every node and token that isn't trivia, with its place, as if no mistake were in it.
fn elements(root: &SyntaxNode) -> Vec<String> {
    root.descendants_with_tokens()
        .filter(|element| !element.kind().is_trivia())
        .map(|element| {
            let token = element.as_token().map(|token| put_right(token.text()));
            format!("{:?}@{:?} {token:?}", element.kind(), element.text_range())
        })
        .collect()
}

/// `diags` as if no mistake were in what they quote.
fn all_put_right(diags: &[Diag]) -> Vec<Diag> {
    let mut diags = diags.to_vec();
    for diag in &mut diags {
        diag.text = put_right(&diag.text);
        diag.message = put_right(&diag.message);
        diag.fix = put_right(&diag.fix);
    }
    diags
}

#[test]
fn a_mistake_below_an_open_hole_adds_nothing_to_the_errors_of_broken_code() {
    let mut wrong = Vec::new();
    for (entry, code) in BROKEN {
        for string in STRINGS {
            let input = code.replace('§', string);
            let meant = check(*entry, &code.replace('§', &put_right(string)));
            assert_ne!(meant.diags, [], "{code:?}");
            let Ok(checked) = catch_unwind(|| check(*entry, &input)) else {
                wrong.push(format!("{input:?}\n  panics"));
                continue;
            };
            if all_put_right(&checked.diags) != meant.diags
                || elements(&checked.root()) != elements(&meant.root())
            {
                wrong.push(format!(
                    "{input:?}\n  {:?}\n  put right: {:?}",
                    checked.diags, meant.diags
                ));
            }
        }
    }
    assert_none(&wrong, BROKEN.len() * STRINGS.len());
}

/// The code before a string that has no place there, with the string. Its message has no line breaks.
fn stands_at_the_top_level(input: &str) -> Diag {
    let code = input.trim_end();
    let message = format!(
        "a file's top level holds declarations and setup statements, so `{}` can't stand here",
        code.replace('\n', " ")
    );
    diag(
        Code::S072,
        0..code.len(),
        code,
        &message,
        "Move it into the component or function that uses it.",
    )
}

#[test]
fn a_mistake_below_an_open_hole_in_code_with_no_place_in_a_file_is_part_of_its_one_error() {
    for (name, input) in [
        ("mistake_in_a_hole_closed_later", "x \"@{\n\"\\q\"}\"\n"),
        (
            "mistake_after_an_operator_in_a_hole_closed_later",
            "x \"total @{price +\n\"\\d\"}\"\n",
        ),
    ] {
        assert_parse(name, Entry::File, input, &[stands_at_the_top_level(input)]);
    }
}

#[test]
fn a_mistake_below_an_open_hole_in_a_parameter_taken_apart_is_part_of_the_parameters_error() {
    let input = "function f(\n{ a = \"@{\n\"\\q\"}\" }) { }\n";
    let parameter = "{ a = \"@{\n\"\\q\"}\" }";
    assert_parse(
        "mistake_in_a_hole_closed_later_in_a_parameter",
        Entry::File,
        input,
        &[
            diag(
                Code::S103,
                at(input, "f", 1),
                "f",
                "`f` has no return type",
                "Write it before the name, like `function void f()`.",
            ),
            diag(
                Code::S108,
                at(input, parameter, 0),
                parameter,
                "`{ … }` can't stand in for a parameter, which is a type and a name",
                "Write a type and a name, like `Point point`, and read its fields in the body, like \
                 `point.x`.",
            ),
        ],
    );
}
