//! A `match` whose own `}` is left out. The next `}` closes it, so it's the block around it that looks
//! open. The lines tell which one it is: "a suspect ends at the first line below it whose first token
//! stands at or left of its opening line's indentation" (Compiler → 10. The front end → The parser →
//! Recovery, rule 4). So it's one error, at the `match`'s `{`. The statements below it are no arms, though
//! a call, a name or a value may start a pattern too, and all of them stay where they were meant.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `{` at `start`.
fn never_closed(start: usize, fix: &str) -> Diag {
    diag(
        Code::S021,
        start..start + 1,
        "{",
        "this `{` is never closed",
        fix,
    )
}

const CLOSE_MATCH: &str = "Close it with `}`.";
const CLOSE_BLOCK: &str = "Close it with `}` where its block ends.";

/// Asserts that `text` without what stands between its `¦` has the one error at the `{` after `head`,
/// and is read as it is with it.
#[track_caller]
fn assert_only_the_end_is_missing(text: &str, head: &str) {
    let parts: Vec<&str> = text.split('¦').collect();
    let [before, end, after] = parts[..] else {
        panic!("one end between two `¦` in {text:?}")
    };
    let broken = format!("{before}{after}");
    let start = at(&broken, head, 0).end - 1;
    let expected = never_closed(start, CLOSE_MATCH);
    let meant = format!("{before}{end}{after}");
    assert_reads_as(Entry::File, &broken, &meant, &[], &[expected]);
}

/// The first line of a `match`, up to its `{`.
const HEADS: [&str; 4] = [
    "  match (s) {",
    "  x = match (s) {",
    "  number x = match (s) {",
    "  x = 1 + match (s) {",
];

const ARMS: [&str; 5] = [
    "    A => a()\n",
    "    A => a()\n    B(n) => n\n",
    "    A => a()\n    _ => { b() }\n",
    "    A => a()\n    _ => {\n      b()\n    }\n",
    "    \"a\" => 1\n\n    <!-- the rest -->\n    2 | 3 => a\n      .b()\n",
];

/// What stands below it. Many of them start as an arm does.
const BELOW: [&str; 14] = [
    "  b()\n",
    "  b()\n  c()\n",
    "  B(n)\n",
    "  b\n",
    "  \"b\"\n",
    "  n = 1\n",
    "  number k = 1\n  b(k)\n",
    "  Todo t = first\n",
    "  if (n) { c() }\n",
    "  for (Todo t of ts) {\n    c(t)\n  }\n  d()\n",
    "  return\n",
    "  g((Todo a) => a)\n",
    "  y = match (t) { A => 1 }\n",
    "  match (t) {\n    A => a()\n  }\n",
];

#[test]
fn a_match_that_lacks_its_brace_ends_above_the_next_statement() {
    for head in HEADS {
        for arms in ARMS {
            for below in BELOW {
                let text = format!(
                    "function void f(Status s) {{\n{head}\n{arms}¦  }}\n¦{below}}}\n\
                     function void g() {{\n  a()\n}}\n"
                );
                assert_only_the_end_is_missing(&text, head);
            }
        }
    }
}

/// At the end of its block, the `}` that stands further left is the block's.
#[test]
fn a_match_that_lacks_its_brace_ends_above_the_end_of_its_block() {
    for head in HEADS {
        for arms in ARMS {
            let text = format!(
                "function void f(Status s) {{\n{head}\n{arms}¦  }}\n¦}}\nrecord R {{ string s }}\n"
            );
            assert_only_the_end_is_missing(&text, head);
        }
    }
}

#[test]
fn a_match_that_lacks_its_brace_inside_other_brackets_ends_with_its_lines() {
    for (text, head) in [
        // In a block, whose own `}` stands at its lines.
        (
            "function void f(Status s) {\n  if (a) {\n    match (s) {\n      A => a()\n      _ => { b() }\n\
             ¦    }\n¦    c()\n  }\n  d()\n}\nrecord R { string s }\n",
            "match (s) {",
        ),
        // In another one's arm.
        (
            "function void f(Status s) {\n  match (s) {\n    A => {\n      match (t) {\n        C => c()\n\
             \x20       D => d()\n¦      }\n¦      e()\n    }\n    B => b()\n  }\n  c()\n}\n\
             record R { string s }\n",
            "match (t) {",
        ),
        // In a call, whose `)` tells.
        (
            "function void f(Status s) {\n  g(match (s) {\n    A => a()\n    B => b()\n  ¦}¦)\n  c()\n}\n\
             record R { string s }\n",
            "match (s) {",
        ),
        // In markup, whose closing tag tells.
        (
            "component C(Status s) {\n  <p>@match (s) {\n    A => <b>a</b>\n    B => <i>b</i>\n¦  }\n¦\
             \x20 </p>\n  <p>c</p>\n}\nrecord R { string s }\n",
            "@match (s) {",
        ),
    ] {
        assert_only_the_end_is_missing(text, head);
    }
}

#[test]
fn the_tree_of_a_match_that_lacks_its_brace_keeps_the_statements_and_the_function_below() {
    let input = concat!(
        "function void f(Status s) {\n",
        "  match (s) {\n",
        "    Paid => a()\n",
        "    Sent(by) => b(by)\n",
        "  close(s)\n",
        "  count = 1\n",
        "}\n",
        "function void g() {\n",
        "  a()\n",
        "}\n",
    );
    let error = never_closed(at(input, "match (s) {", 0).end - 1, CLOSE_MATCH);
    let checked = assert_parse("match_left_open", Entry::File, input, &[error]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// Two mistakes are two errors: the `if` lacks its `}`, and the arm's second line its braces. That
/// line stands left of its arm, and it's the arm's all the same, since its `match` has its `}`.
#[test]
fn a_block_left_open_around_an_arm_of_two_lines_is_an_error_beside_it() {
    let input = concat!(
        "function void f(Status s) {\n",
        "  if (a) {\n",
        "    match (s) {\n",
        "      A => a()\n",
        "    b()\n",
        "      _ => g()\n",
        "    }\n",
        "  c()\n",
        "}\n",
        "record R { string s }\n",
    );
    let left_over = diag(
        Code::S147,
        at(input, "b()", 0),
        "b()",
        "an arm without braces holds one thing, and `b()` is left over",
        "Write `A => { a(); b() }` instead.",
    );
    let checked = assert_parse(
        "block_left_open_around_an_arm_of_two_lines",
        Entry::File,
        input,
        &[
            never_closed(at(input, "if (a) {", 0).end - 1, CLOSE_BLOCK),
            left_over,
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}
