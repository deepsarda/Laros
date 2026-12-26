//! A header in code stands in parentheses: `if (…)`, `while (…)` and `after (…)` (Language
//! specification → Statements). One written without them, as in Go, Rust or Python, is one error over
//! what goes in them, and one that lacks its `(` alone is one error where that goes: "a `{` missing
//! after a header whose `(` is missing or never closed is part of that one mistake" (Compiler → 10. The
//! front end → The parser → Recovery, item 3). Its block is the statement's, and the lines below it
//! stay.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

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

/// The error over `header`, all that goes in the parentheses which the header in `line` lacks.
fn no_parens(input: &str, line: &str, header: &str, fix: &str) -> Diag {
    let start = at(input, line, 0).start + at(line, header, 0).start;
    let found = header
        .split([' ', '('])
        .next()
        .expect("the header's first word");
    diag(
        S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with([found]),
            fix,
        },
        start..start + header.len(),
        header,
    )
}

/// What to write for a header without its parentheses: `line`, the whole of it in Laros.
fn write(line: &str) -> String {
    format!("Write `{line} {{ … }}` instead.")
}

#[test]
fn a_timer_without_its_parentheses_is_one_error_and_keeps_its_block() {
    for (name, line) in [
        ("after_without_its_parentheses", "after 5s { g() }"),
        (
            "every_without_its_parentheses",
            "every 5s {\n  g()\n  h()\n}",
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_opening_paren(&input, line, "5s")];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

#[test]
fn a_condition_without_its_opening_parenthesis_is_one_error_and_keeps_its_block() {
    for (name, line, found) in [
        ("condition_without_its_opening_one", "if ok) { g() }", "ok"),
        (
            "comparison_without_its_opening_one",
            "if n == 1) { g() }",
            "n",
        ),
        (
            "condition_over_lines_without_its_opening_one",
            "if ok) {\n  g()\n  h()\n}",
            "ok",
        ),
        (
            "loops_condition_without_its_opening_one",
            "while ok) { g() }",
            "ok",
        ),
        // The value after the operator isn't there yet, and the block is no map.
        (
            "condition_that_ends_with_its_operator",
            "if n == { g() }",
            "n",
        ),
        (
            "loops_condition_that_ends_with_its_operator",
            "while n < { g() }",
            "n",
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_opening_paren(&input, line, found)];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::BLOCK), 1, "{input}");
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

#[test]
fn a_condition_without_its_parentheses_is_one_error_and_keeps_its_block() {
    for (name, line, condition, fix) in [
        (
            "condition_without_parentheses",
            "if ok { g() }",
            "ok",
            &write("if (ok)"),
        ),
        (
            "comparison_without_parentheses",
            "if n == 1 { g() }",
            "n == 1",
            &write("if (n == 1)"),
        ),
        (
            "call_without_parentheses",
            "if f(1) { g() }",
            "f(1)",
            &write("if (f(1))"),
        ),
        (
            "loops_condition_without_parentheses",
            "while n < 3 { g() }",
            "n < 3",
            &write("while (n < 3)"),
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_parens(&input, line, condition, fix)];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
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
    let checked = assert_parse(
        "else_below_a_condition_without_parentheses",
        Entry::Body,
        input,
        &[
            no_parens(input, "if ok { g() }", "ok", &write("if (ok)")),
            no_opening_paren(input, "if ok) {", "ok"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 3);
}

/// With nothing before its block, the header lacks its `(` behind its word.
#[test]
fn a_block_right_after_a_headers_word_is_one_error_behind_the_word() {
    for (name, line, kind) in [
        ("if_with_no_header", "if { g() }", SyntaxKind::IF_STMT),
        (
            "while_with_no_header",
            "while {\n  g()\n}",
            SyntaxKind::WHILE_STMT,
        ),
        (
            "after_with_no_header",
            "after { g() }",
            SyntaxKind::TIMER_EXPR,
        ),
        (
            "every_with_no_header",
            "every {\n  g()\n}",
            SyntaxKind::TIMER_EXPR,
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_opening_paren(&input, line, "{")];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.count(kind), 1, "{input}");
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}
