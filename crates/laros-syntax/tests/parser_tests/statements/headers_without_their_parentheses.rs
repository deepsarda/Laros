//! A header in code stands in parentheses: `if (…)`, `while (…)` and `after (…)` (Language
//! specification → Statements). One written without them, as in Go, Rust or Python, is one error over
//! what goes in them, and one that lacks its `(` alone is one error where that goes: "a `{` missing
//! after a header whose `(` is missing or never closed is part of that one mistake" (Compiler → 10. The
//! front end → The parser → Recovery, item 3). Its block is the statement's, and the lines below it
//! stay.

use laros_diagnostics::{
    Message, NoteId,
    messages::{S020, S194},
};
use laros_syntax::SyntaxKind;

use super::without_parentheses;
use crate::{Diag, Entry, assert_errors, assert_tree, at, diag};

/// The error of the header in `line`, which lacks its `(` alone: right behind the statement's own word,
/// where `found` comes next.
fn no_opening_paren(input: &str, line: &str, found: &str) -> Diag {
    let start = at(input, line, 0).start;
    let behind = start + line.find(' ').expect("a space after the first word");
    assert!(input[behind + 1..].starts_with(found));
    diag(
        S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with(["("])]),
        },
        behind..behind,
        "",
    )
}

/// The error of the test in `line`, which lacks its `(` or has nothing to put in parentheses: right behind
/// the statement's own `word`.
fn no_parens_behind(input: &str, line: &str, word: &str) -> Diag {
    let behind = at(input, line, 0).start + word.len();
    let message = S194::ParenthesesAroundATest { word };
    diag(message, behind..behind, "")
}

/// The error over the `test` of the statement in `line`, whose quick fix writes its parentheses.
fn bare_test(input: &str, line: &str, word: &str, test: &str) -> Diag {
    without_parentheses(at(input, line, 0).start + word.len() + 1, word, test)
}

#[test]
fn a_timer_without_its_parentheses_is_one_error_and_keeps_its_block() {
    for line in ["after 5s { g() }", "every 5s {\n  g()\n  h()\n}"] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_opening_paren(&input, line, "5s")];
        let checked = assert_errors(Entry::Body, &input, &expected);
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

#[test]
fn a_condition_without_its_opening_parenthesis_is_one_error_and_keeps_its_block() {
    for (line, word) in [
        ("if ok) { g() }", "if"),
        ("if n == 1) { g() }", "if"),
        ("if ok) {\n  g()\n  h()\n}", "if"),
        ("while ok) { g() }", "while"),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_parens_behind(&input, line, word)];
        let checked = assert_errors(Entry::Body, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::BLOCK), 1, "{input}");
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

/// The value after the operator isn't there yet, and the block is no map.
#[test]
fn a_condition_that_ends_with_its_operator_is_one_error_and_keeps_its_block() {
    for (line, word, test) in [
        ("if n == { g() }", "if", "n =="),
        ("while n < { g() }", "while", "n <"),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let message = S194::ParenthesesAroundATest { word };
        let expected = [diag(message, at(&input, test, 0), test)];
        let checked = assert_errors(Entry::Body, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::BLOCK), 1, "{input}");
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

#[test]
fn a_condition_without_its_parentheses_is_one_error_and_keeps_its_block() {
    for (line, word, test) in [
        ("if ok { g() }", "if", "ok"),
        ("if n == 1 { g() }", "if", "n == 1"),
        ("if f(1) { g() }", "if", "f(1)"),
        ("while n < 3 { g() }", "while", "n < 3"),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [bare_test(&input, line, word, test)];
        let checked = assert_errors(Entry::Body, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::BLOCK), 1, "{input}");
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

/// The `else` is the `if`'s, whose own header is another mistake when it lacks its `(` too.
#[test]
fn an_else_below_a_condition_without_its_parentheses_is_still_its_own() {
    let input = concat!(
        "if ok { g() } else { h() }\n",
        "if ok) {\n  g()\n} else if (n == 1) {\n  h()\n} else {\n  k()\n}\n",
        "b()\n",
    );
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            bare_test(input, "if ok { g() }", "if", "ok"),
            no_parens_behind(input, "if ok) {", "if"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 3);
}

/// With nothing before its block, the header lacks its `(` behind its word.
#[test]
fn a_block_right_after_a_headers_word_is_one_error_behind_the_word() {
    let needs = |word: &'static str| Message::from(S194::ParenthesesAroundATest { word });
    let lacks = || {
        Message::from(S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with(["{"]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with(["("])]),
        })
    };
    for (line, says, kind) in [
        ("if { g() }", needs("if"), SyntaxKind::IF_STMT),
        ("while {\n  g()\n}", needs("while"), SyntaxKind::WHILE_STMT),
        ("after { g() }", lacks(), SyntaxKind::TIMER_EXPR),
        ("every {\n  g()\n}", lacks(), SyntaxKind::TIMER_EXPR),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let behind = at(&input, line, 0).start + line.find(' ').expect("a space after its word");
        let expected = [diag(says, behind..behind, "")];
        let checked = assert_errors(Entry::Body, &input, &expected);
        assert_eq!(checked.count(kind), 1, "{input}");
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_headers_without_their_parentheses() {
    assert_tree(
        "condition_without_its_opening_one",
        Entry::Body,
        "a()\nif ok) { g() }\nb()\n",
    );
}
