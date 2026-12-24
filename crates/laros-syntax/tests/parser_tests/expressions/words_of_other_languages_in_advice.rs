//! No advice tells anyone to write an operator of another language: "None of the words is a keyword",
//! so where one is an operator, what's advised has the operator of Laros (Language specification →
//! Lexical structure → Operators and punctuation). Each line here has such a word in code that some
//! error repeats, among them lines with a second mistake beside it. What each says in full is in
//! [`laros_operators_in_advice`](super::laros_operators_in_advice) and the modules of those mistakes.

use crate::around::assert_none;
use crate::{Entry, check};

const LINES: &[&str] = &[
    "x = a and b ?? c",
    "x = a or b ?? c",
    "x = a ?? b and c",
    "x = a ?? b or c",
    "x = not a in l",
    "x = not a not in l",
    "x = not (a in l)",
    "x = not a in l and b",
    "x = not a in [1, 2]",
    "x = not a in \"abc\"",
    "x = not a in 'abc'",
    "x = not a + 1 in l",
    "x = not a in f(b)",
    "x = not a == b",
    "x = not a === b",
    "x = not a is Todo",
    "x = not a is not Todo",
    "x = not a is null",
    "x = not a instanceof Todo",
    "x = not (a and b)",
    "x = not not a",
    "x = not a <> b",
    "x = (a and b) in l",
    "x = a in (b or c)",
    "x = a in l in m",
    "x = f(a in l) in m",
    "x = (not a) in m",
    "x = (a is not null) in m",
    "x = typeof (a and b)",
    "x = typeof (a and b) == \"string\"",
    "x = f(a and b)->c",
    "x = (a and b) as T",
    "x = a[b and c] = 1",
    "f(a and b).c = d or e",
    "x = new Foo(a and b)",
    "x = new Foo(a and b).c",
    "x = new Todo { title: a and b }",
    "x = new List<string> { a and b, c }",
    "x = [...new Set(a and b)]",
    "x = [...new Set(l.filter((x) => x and y))]",
    "x = Array.from({ length: a or b }, (_, i) => i)",
    "x = l.map(x -> not x)",
    "x = l.map((x) -> x in m)",
    "x = l.filter(x => x is not null)",
    "if (a = b and c) { g() }",
    "if (a and b = c) { g() }",
    "g({ x = a and b })",
    "x = { a = b and c }",
    "x = (a and b)!",
    "x = (a and b)!.c",
    "x = a and b if c or d else e",
    "x = a is Todo or User",
    "x = a is Todo and User",
    "x = a is Todo or b in l",
    "x = a and b is Todo or User",
    "x = (a in l) is Todo or User",
    "x = f(a in l) is Todo or User",
    "x = f(a in l) is not Todo",
    "x = f(a and b) is not null",
    "x = f(a and b) == null ? 1 : 2",
    "x = match (a) { a and b => 1, _ => 2 }",
    "x = match (a) { Todo t if t in l => 1, _ => 2 }",
    "x = match (a) { Todo t if t and b: 1, _ => 2 }",
    "x = match (a) { case 1: a and b; default: not c }",
    "x = match (a) { 1 => a and b; b in c; _ => 2 }",
    "x = f(a and b)++",
    "f(a and b).c++",
    "x = a and b ? c : d",
    "x = a in l ? c : d",
    "x = not a ? c : d",
    "x = not a in l ? c : d",
    "x = f(async (a) => a and b)",
    "x = f((a) => { return a and b })",
    "x = f(function(a) { return a and b })",
    "x = f(function(a) { return a not in b })",
    "x = f(lambda a: a and b)",
    "x = f(lambda a: a in b)",
    "x = Todo { a and b }",
    "x = Todo { title: a and b, c in d }",
    "x = { ...a and b }",
    "x = f(**a and b)",
    "x = f(a=b and c)",
    "x = f(a = b in c)",
    "x = f(a := b in c)",
    "x += a in b",
    "x = a in l |> f",
    "x = \"a\" \"b\" and c",
    "x = a and",
    "x = a in",
    "x = [...a and b, 3]",
    "x = { ...a not in l, \"k\": 1 }",
    "x = a() += b and c",
    "x = g(a.b = c or d)",
    "if a and b { g() }",
    "if not a { g() }",
    "if a not in l and b { g() }",
    "if (a and b) and c { g() }",
    "while a in l { g() }",
    "if a is Todo or User { g() }",
    "if a instanceof Todo { g() }",
    "for (let i = 0; i < n and b; i++) { g() }",
    "x = if a in l then b else c",
    "if (a = b in c) { g() }",
    "if (f(a and b) = c) { g() }",
    "return a = b and c",
    "if (let x = a and b) { g() }",
    "return x := a in b",
    "g(a and b) = 1",
    "a?.b = c in d",
    "x = typeof f(a and b) == \"string\"",
    "x = a[b and c]->d",
    "x = f(a and b) is 1",
    "x = -a in l",
    "x = not a.b in c.d",
    "x = not not a in l",
    "x = a and not b in c",
    "number x = a and b ?? c",
    "x = a or b and c ?? d",
];

/// The words that are operators in other languages.
const WORDS: [&str; 5] = ["and", "or", "not", "in", "instanceof"];

/// Each of the words in `line` with a character of the value on each side of it, as in `a and b`. A
/// `not` stands before its value.
fn words_with_their_values(line: &str) -> Vec<String> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut found = Vec::new();
    for word in WORDS {
        for (start, _) in line.match_indices(word) {
            let (before, after) = (&line[..start], &line[start + word.len()..]);
            if before.ends_with(is_name) || after.starts_with(is_name) {
                continue;
            }
            let left = before.trim_end().chars().next_back();
            let right = after.trim_start().chars().next();
            found.extend(match (left, right) {
                (_, Some(right)) if word == "not" => Some(format!("{word} {right}")),
                (Some(left), Some(right)) => Some(format!("{left} {word} {right}")),
                _ => None,
            });
        }
    }
    found
}

#[test]
fn no_advice_repeats_a_word_that_stands_as_an_operator() {
    let mut wrong = Vec::new();
    for line in LINES {
        let words = words_with_their_values(line);
        let found = check(Entry::Body, &format!("{line}\nend()\n")).diags;
        assert!(!found.is_empty(), "{line:?} has no error");
        for error in found {
            if words.iter().any(|word| error.fix.contains(word)) {
                wrong.push(format!("{line:?}\n  {:?}", error.fix));
            }
        }
    }
    assert_none(&wrong, LINES.len());
}

#[test]
fn a_word_is_found_with_the_values_beside_it() {
    let line = "x = f(a and b)->c or not (d in \"in\") and handle.in";
    let mut found = words_with_their_values(line);
    found.sort();
    assert_eq!(
        found,
        [
            "\" in \"", ") and h", "a and b", "c or n", "d in \"", "not ("
        ]
    );
}
