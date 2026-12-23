//! A header in code stands in parentheses: `if (…)`, `while (…)` and `for (… of …)` (Language
//! specification → Statements). One written without them, as in Go, Rust or Python, or that lacks
//! its `(` alone, is one error where the `(` goes: "a `{` missing after a header whose `(` is
//! missing or never closed is part of that one mistake" (Compiler → 10. The front end → The parser
//! → Recovery, item 3). Its block is the statement's, and the lines below it stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at `found`, the first word of the header in `line`, after the statement's own word.
fn no_paren(input: &str, line: &str, found: &str) -> Diag {
    let header = at(input, line, 0).start;
    let start = header + line.find(' ').expect("a space after the first word") + 1;
    diag(
        Code::S020,
        start..start + found.len(),
        found,
        &format!("expected `(`, found `{found}`"),
        "Add `(` here.",
    )
}

#[test]
fn a_loop_without_its_parentheses_is_one_error_and_keeps_its_block() {
    for (name, line, found) in [
        ("loop_over_a_list_alone", "for names { g(names) }", "names"),
        ("loop_with_two_names", "for a, b of names { g(a, b) }", "a"),
        ("loop_with_as", "for names as n { g(n) }", "names"),
        ("loop_with_in", "for n in names { g(n) }", "n"),
        (
            "loop_with_its_type",
            "for string n of names { g(n) }",
            "string",
        ),
        ("loop_with_no_type", "for n of names { g(n) }", "n"),
        ("loop_over_lines", "for n of names {\n  g(n)\n  h()\n}", "n"),
        (
            "loop_without_its_opening_one",
            "for string n of names) { g(n) }",
            "string",
        ),
        (
            "loop_over_a_record_without_its_opening_one",
            "for Todo t of todos) { g(t) }",
            "Todo",
        ),
        (
            "loop_with_two_names_and_no_of",
            "for i, v names { g(i, v) }",
            "i",
        ),
        ("loop_with_a_name_and_no_of", "for n names { g(n) }", "n"),
        (
            "loop_with_a_type_in_lowercase",
            "for todo t of todos { g(t) }",
            "todo",
        ),
        ("loop_with_two_names_alone", "for i, v", "i"),
        (
            "loop_that_awaits",
            "for await number n of numbers() { g(n) }",
            "await",
        ),
        (
            "loop_that_awaits_without_its_opening_one",
            "for await number n of numbers()) { g(n) }",
            "await",
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let checked = assert_parse(name, Entry::Body, &input, &[no_paren(&input, line, found)]);
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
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
        let expected = [no_paren(&input, line, "5s")];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

#[test]
fn a_condition_without_its_parentheses_is_one_error_and_keeps_its_block() {
    for (name, line, found) in [
        ("condition_without_its_opening_one", "if ok) { g() }", "ok"),
        (
            "comparison_without_its_opening_one",
            "if n == 1) { g() }",
            "n",
        ),
        ("condition_without_parentheses", "if ok { g() }", "ok"),
        ("comparison_without_parentheses", "if n == 1 { g() }", "n"),
        ("call_without_parentheses", "if f(1) { g() }", "f"),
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
        (
            "loops_condition_without_parentheses",
            "while n < 3 { g() }",
            "n",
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
        let checked = assert_parse(name, Entry::Body, &input, &[no_paren(&input, line, found)]);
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
            no_paren(input, "if ok { g() }", "ok"),
            no_paren(input, "if ok) {", "ok"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 3);
}

/// In markup the header is the whole of what tells `@for` from text, so its one error is over the
/// line's start, and says how to write both (Language specification → Markup → Modes → Back to
/// code with @, rule 3).
#[test]
fn a_loop_in_markup_without_its_opening_one_is_one_error_and_keeps_its_block() {
    for (name, header, fix) in [
        (
            "markup_loop_without_its_opening_one",
            "Row r of rows",
            "Write `@for (Row r of rows; key …) {`. To show the text \"@for\", write `@@for`.",
        ),
        (
            "markup_loop_taken_apart_without_its_opening_one",
            "const [name, age] of ages; key name",
            "Write `@for (… of ages; key name) {`. To show the text \"@for\", write `@@for`.",
        ),
    ] {
        let input = format!("<ul>@for {header}) {{ <li>a</li> }}</ul>\n<p>b</p>\n");
        let checked = assert_parse(
            name,
            Entry::Content,
            &input,
            &[diag(
                Code::S025,
                at(&input, "@for", 0),
                "@for",
                &format!(
                    "`@for {header}) {{` looks like a @for without the parentheses around its header"
                ),
                fix,
            )],
        );
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 3, "{input}");
    }
}

/// A loop's word alone on its line has no header at all, and the line below it, which may start a
/// statement, stays that statement, with its own mistake if it has one.
#[test]
fn a_loops_word_alone_above_any_line_is_one_error_and_keeps_the_line() {
    for below in ["i", "i, v", "i, v names", "x = 1", "g(i)", "if (a) { g() }"] {
        let line = check(Entry::Body, below);
        let input = format!("a()\nfor\n{below}\n");
        let checked = check(Entry::Body, &input);
        let first = below.split([' ', ',', '(']).next().unwrap_or_default();
        let start = input.find(below).expect("the line is in the input");
        let mut expected = vec![diag(
            Code::S020,
            start..start + first.len(),
            first,
            &format!("expected `(`, found `{first}`"),
            "Add `(` here.",
        )];
        // The line's own mistake, a `,` between two values.
        expected.extend(line.diags.iter().cloned().map(|mut own| {
            own.at = own.at.start + start..own.at.end + start;
            own
        }));
        assert_eq!(checked.diags, expected, "{input:?}");
        let mut meant = without_trivia(&check(Entry::Body, "a()\n").root());
        meant.extend(["  FOR_STMT".to_owned(), "   KW_FOR \"for\"".to_owned()]);
        meant.extend(without_trivia(&line.root()).drain(1..));
        assert_eq!(without_trivia(&checked.root()), meant, "{input:?}");
    }
}

/// With nothing before its block, the header lacks its `(` at the `{`.
#[test]
fn a_block_right_after_a_headers_word_is_one_error_at_its_brace() {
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
        let expected = [no_paren(&input, line, "{")];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.count(kind), 1, "{input}");
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}
