//! What an error quotes of an element is what the person wrote. The text of `<p>say 'x' or 'y'</p>` is what
//! the page says, and no code of another language: advice that writes it as `say "x" || "y"` would change the
//! page. "What's looped over stays as it's written", and the advice for a statement has "Laros's operators in
//! it" (Language specification → Statements → Statements of other languages), which are the code's alone.
//!
//! So each mistake here is written with a plain element, and with ones whose text looks like code. The errors
//! are the same ones, at the same code, with the element wherever they have the plain one. And the plain one is
//! quoted wherever a name in its place is.

use std::ops::Range;

use crate::around::assert_none;
use crate::{Diag, Entry, check};

/// The name that stands where an element goes, and is nowhere else in a text or a message.
const NAME: &str = "vvv";
const PLAIN: &str = "<p>vvv</p>";

/// Elements with text and attributes that look like code of another language, or like a part of what's around
/// them.
const ELEMENTS: [&str; 7] = [
    "<p>say 'x' or 'y', and not z</p>",
    "<p>a === b; c of d as e</p>",
    r#"<p>it isn't ") \{</p>"#,
    "<p>$a->b := c ? d : e</p>",
    r#"<p title="a and 'b') {">c</p>"#,
    r#"<A b=@{g("c or 'd') {")}/>"#,
    r#"<p>@{g(") {")}, x in y..z</p>"#,
];

/// Mistakes with `§` for a value.
#[rustfmt::skip]
const IN_CODE: &[&str] = &[
    // Statements of other languages.
    "switch (f(§)) { 1 => g() }",
    "switch (a and f(§)) { 1 => g() }",
    "swich (f(§)) { 1 => g() }",
    "unless (f(§)) { g() }",
    "until (a or f(§)) { g() }",
    "do { g() } while (f(§))",
    "do { g() } until (f(§))",
    "throw f(§)",
    "delete f(§).b",
    "delete f(§)[0]",
    "retry(§) { g() }",
    "retry(a, § ) { g() }",
    "whlie (f(§)) { g() }",
    // Loops.
    "for todo in f(§) { g(todo) }",
    "for (todo in f(§)) { g(todo) }",
    "for (const todo of f(§)) { g(todo) }",
    "for (const { id } of f(§)) { g(id) }",
    "for (const [i, todo] of f(§).entries()) { g(i) }",
    "for _, todo := range f(§) { g(todo) }",
    "for (String todo : f(§)) { g(todo) }",
    "for todo in f(§)[1..3] { g(todo) }",
    "for i in range(f(§)) { g(i) }",
    "for i in 0..f(§) { g(i) }",
    "for (let i = 0; i < f(§); i++) { g(i) }",
    "for (let i = f(§) - 1; i >= 0; i--) { g(i) }",
    "for (let i = 0; i < f(§); i += 2) { g(i) }",
    "foreach (f(§) as todo) { g(todo) }",
    "foreach (f(§) as i => todo) { g(todo) }",
    // Conditions.
    "if f(§) { g() }",
    "if a and f(§) { g() }",
    "if (a) && f(§) { g() }",
    "while not f(§) { g() }",
    "if a in f(§) { g() }",
    "if a not in [§, b] { g() }",
    "if (a) { g() } elif (f(§)) { h() }",
    "if (a) { g() } elif b or f(§) { h() }",
    "if (a) { g() } else (f(§)) { h() }",
    "if (f(§)) then g() else h()",
    "if (a = f(§)) { g() }",
    // Values.
    "x = f(§) === a",
    "x = a !== f(§)",
    "x = a and f(§)",
    "x = not f(§)",
    "x = f(§) ? a : b",
    "x = a ? § : b",
    "x = a ? b : §",
    "x = § if a else b",
    "f(a, b = §)",
    "f(b = f(§))",
    "f(...f(§))",
    "x = f(§)!",
    "x = f(§) as string",
    "x = typeof f(§)",
    "x = new Todo(§)",
    "x = y => f(§)",
    "x = (y) => f(§) === y",
    "x = function (y) { return f(§) }",
    "x = [f(§) for y in l]",
    "x = f(§)->b",
    "x := f(§)",
    "f(§).b++",
    "x = g(f(§).b++)",
    // Declarations.
    "let x = f(§)",
    "const x = f(§)",
    "const x = a ? § : b",
    "const f = () => §",
];

const IN_MARKUP: &[&str] = &[
    "<ul>@for (const todo of f(§)) { <li>a</li> }</ul>",
    "<ul>@for (todo of f(§); track todo.id) { <li>a</li> }</ul>",
    "<ul>@foreach (f(§) as todo) { <li>a</li> }</ul>",
    "<p>@if (a) and f(§) { <b>a</b> }</p>",
    "<p>@unless (f(§)) { <b>a</b> }</p>",
    "<p>@switch (f(§)) { 1 => <b>a</b> }</p>",
    "<p>@while (f(§)) { <b>a</b> }</p>",
    "<p>@if (a) { <b>a</b> } elif (f(§)) { <b>b</b> }</p>",
    "<p>@if (a) { <b>a</b> } @elseif (b or f(§)) { <b>b</b> }</p>",
    "<p>@{f(§) ? a : b}</p>",
    "<p>@{a ? § : b}</p>",
    "<p>@{a === f(§)}</p>",
    "<p>@{f(a, b = §)}</p>",
    "<p title={f(§)}>a</p>",
];

const IN_FILES: &[&str] = &[
    "function number f() { return a ? § : b }",
    "function number f() { return f(§) ? a : b }",
    "function number f() { return a and f(§) }",
    "function f() { return § }",
    "component C() { return § }",
    "component C() { return a ? § : null }",
    "component C() { if (a) return §\n<p>b</p> }",
    "const C = () => §",
    "const x = f(§)",
    "let x = f(§)",
];

/// `at` in a text with the plain element at the bytes `plain`, once `element` stands there instead: it's moved
/// past each one before it.
fn moved(at: &Range<usize>, plain: &[usize], element: &str) -> Range<usize> {
    let to = |byte: usize| {
        let before = plain.iter().filter(|&&start| start < byte).count();
        byte + before * element.len() - before * PLAIN.len()
    };
    to(at.start)..to(at.end)
}

/// The error of a text with the plain element, for the text that has `element` there.
fn with_the_element(error: &Diag, plain: &[usize], element: &str) -> Diag {
    let text = |text: &str| text.replace(PLAIN, element);
    Diag {
        code: error.code,
        at: moved(&error.at, plain, element),
        text: text(&error.text),
        message: text(&error.message),
        fix: text(&error.fix),
        safe: error.safe.as_deref().map(text),
        not_safe: error.not_safe.as_deref().map(text),
        over: error.over.as_ref().map(|over| moved(over, plain, element)),
    }
}

/// How often the errors say `value`.
fn times_quoted(errors: &[Diag], value: &str) -> usize {
    let said = errors.iter().flat_map(|error| [&error.message, &error.fix]);
    said.map(|text| text.matches(value).count()).sum()
}

/// Every mistake, with `§` for its value, and valid code after it.
fn mistakes() -> Vec<(Entry, String)> {
    let tables = [
        (Entry::Body, IN_CODE, "\ny = 2\n"),
        (Entry::Content, IN_MARKUP, "\n<i>c</i>\n"),
        (Entry::File, IN_FILES, "\nrecord R { string s }\n"),
    ];
    let texts = |(entry, mistakes, after): (Entry, &[&str], &str)| -> Vec<_> {
        let whole = |mistake: &&str| (entry, format!("{mistake}{after}"));
        mistakes.iter().map(whole).collect()
    };
    tables.into_iter().flat_map(texts).collect()
}

#[test]
fn an_error_quotes_an_element_wherever_it_quotes_a_name() {
    let mut wrong = Vec::new();
    for (entry, text) in mistakes() {
        let [with_name, with_element] =
            [NAME, PLAIN].map(|value| check(entry, &text.replace('§', value)).diags);
        let has_both = !with_name.is_empty() && !with_element.is_empty();
        if !has_both || times_quoted(&with_element, PLAIN) < times_quoted(&with_name, NAME) {
            wrong.push(format!("{text:?}\n  {with_name:?}\n  {with_element:?}"));
        }
    }
    assert_none(&wrong, mistakes().len());
}

/// A word like `@foreach` needs its parentheses, which are counted byte by byte. So with one alone in the
/// element's text, there's no such word.
fn hides_the_word(text: &str, element: &str) -> bool {
    let words = ["@foreach", "@unless", "@switch", "@while", "@elseif"];
    let count = |sign: char| element.matches(sign).count();
    words.iter().any(|word| text.contains(word)) && count('(') != count(')')
}

#[test]
fn an_error_quotes_an_element_as_the_person_wrote_it() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (entry, text) in mistakes() {
        let with_plain = text.replace('§', PLAIN);
        let plain: Vec<usize> = with_plain.match_indices(PLAIN).map(|(at, _)| at).collect();
        let errors = check(entry, &with_plain).diags;
        for element in ELEMENTS {
            if hides_the_word(&text, element) {
                continue;
            }
            all += 1;
            let input = text.replace('§', element);
            let found = check(entry, &input).diags;
            let meant: Vec<Diag> = errors
                .iter()
                .map(|error| with_the_element(error, &plain, element))
                .collect();
            if found != meant {
                wrong.push(format!("{input:?}\n  found {found:?}\n  meant {meant:?}"));
            }
        }
    }
    assert_eq!(all, mistakes().len() * ELEMENTS.len() - 5 * 4);
    assert_none(&wrong, all);
}
