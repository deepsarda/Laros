//! A string whose hole is left open, inside code that the parser reads ahead: a conditional's
//! condition, a list that may be a lambda's, braces that may hold a map. Such a reading goes on
//! through the string's holes, and past the line of one left open. "A string or a hole ends at its
//! line" (Compiler → 10. The front end → The parser → Recovery → 3. Lines), so what it found there
//! tells nothing of the code in the hole, which reads as it does with nothing below it.

use std::panic::catch_unwind;

use crate::around::assert_none;
use crate::{Entry, check};

use super::holes_open_above_a_bracket::{CODE, read_in};

/// What stands before the string on its line.
const BEFORE: &[&str] = &[
    "x = c ? ",
    "x = c ? f(",
    "x = c ? [",
    "x = (a, ",
    "f((a, ",
    "x = { ",
    "x = { a: ",
    "A < ",
    "x = f<",
    "const { a = ",
    "function f({ a = ",
    "f(({ a }: { b: ",
    "if (",
];

/// The line below, which may end what the string stands in, and what the hole's code opens.
const BELOW: &[&str] = &[
    ": d", ") : d", "] : d", ") => d", ")) => d", "}) => d", ": 1 }", "} = d", "> d = 1", ">(1)",
    ">> d = 1",
];

/// Code that asks about what's ahead of it, beside [`CODE`].
const ASKS_AHEAD: &[&str] = &[
    "b ? c",
    "b ? c ? ",
    "{ b",
    "{ \"b\"",
    "List<T",
    "Map<A, List<B",
    "f<T",
    "({ b }: T",
    "(b): { c",
    "let b: { c",
    "const { b } = { c",
];

#[test]
fn what_is_read_ahead_past_a_string_tells_nothing_of_the_code_in_its_open_hole() {
    let mut wrong = Vec::new();
    let codes = [CODE, ASKS_AHEAD].concat();
    for before in BEFORE {
        for code in &codes {
            let line = format!("{before}\"${{{code}\"");
            // What's around the string may take the line below with it, as a comparison does.
            let in_string = before.len() + "\"".len()..line.len();
            let alone = read_in(&check(Entry::Body, &line), &in_string);
            for below in BELOW {
                let input = format!("{line}\n{below}");
                let Ok(checked) = catch_unwind(|| check(Entry::Body, &input)) else {
                    wrong.push(format!("{input:?}\n  panics"));
                    continue;
                };
                let together = read_in(&checked, &in_string);
                if together != alone {
                    wrong.push(format!(
                        "{input:?}\n  {:?}\n  alone: {:?}",
                        together.1, alone.1
                    ));
                }
            }
        }
    }
    assert_none(&wrong, BEFORE.len() * codes.len() * BELOW.len());
}
