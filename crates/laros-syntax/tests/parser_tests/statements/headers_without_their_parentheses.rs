//! A header in code stands in parentheses: `if (…)`, `while (…)` and `for (… of …)` (Language
//! specification → Statements). One written without them, as in Go, Rust or Python, is one error over
//! what goes in them, and one that lacks its `(` alone is one error where that goes: "a `{` missing
//! after a header whose `(` is missing or never closed is part of that one mistake" (Compiler → 10. The
//! front end → The parser → Recovery, item 3). Its block is the statement's, and the lines below it
//! stay.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S025, S159},
};
use laros_syntax::SyntaxKind;

use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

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

/// A header with an item, a list and the word between them is another language's loop, so the error
/// is over the loop's word and all of it, and says what that loop is in Laros (Statements → Statements
/// of other languages).
#[test]
fn a_loop_of_another_language_is_one_error_over_its_header_and_keeps_its_block() {
    let pairs = |list: &str, map: &str| {
        format!(
            "For a list, write `for (number i of List.range(0, {list}.length)) {{ … }}`, and read \
             each item in the block, like `{list}[i]`. For a map, write `for (MapEntry<string, \
             number> e of {map}.entries) {{ … }}`, and read `e.key` and `e.value` in the block."
        )
    };
    let over_names = write("for (string n of names)");
    for (name, line, header, fix) in [
        (
            "loop_with_two_names",
            "for a, b of names { g(a, b) }",
            "a, b of names",
            &pairs("names", "names"),
        ),
        (
            "loop_with_in",
            "for n in names { g(n) }",
            "n in names",
            &over_names,
        ),
        (
            "loop_with_its_type",
            "for string n of names { g(n) }",
            "string n of names",
            &over_names,
        ),
        (
            "loop_with_no_type",
            "for n of names { g(n) }",
            "n of names",
            &over_names,
        ),
        (
            "loop_over_lines",
            "for n of names {\n  g(n)\n  h()\n}",
            "n of names",
            &over_names,
        ),
        // The names tell of no list, so the advice has the spec's.
        (
            "loop_with_two_names_and_no_of",
            "for i, v names { g(i, v) }",
            "i, v names",
            &pairs("todos", "ages"),
        ),
        (
            "loop_with_two_names_alone",
            "for i, v",
            "i, v",
            &pairs("todos", "ages"),
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let written = format!("for {header}");
        let expected = [diag(
            S159 {
                word: &written,
                fix,
            },
            at(&input, &written, 0),
            &written,
        )];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

#[test]
fn a_loop_without_its_parentheses_is_one_error_and_keeps_its_block() {
    let example = write("for (Todo todo of todos)");
    for (name, line, header, fix) in [
        (
            "loop_over_a_list_alone",
            "for names { g(names) }",
            "names",
            &write("for (string name of names)"),
        ),
        (
            "loop_with_as",
            "for names as n { g(n) }",
            "names as n",
            &write("for (string n of names)"),
        ),
        (
            "loop_with_a_name_and_no_of",
            "for n names { g(n) }",
            "n names",
            &example,
        ),
        (
            "loop_with_a_type_in_lowercase",
            "for todo t of todos { g(t) }",
            "todo t of todos",
            &write("for (Todo t of todos)"),
        ),
        (
            "loop_that_awaits",
            "for await number n of numbers() { g(n) }",
            "await number n of numbers()",
            &example,
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_parens(&input, line, header, fix)];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}

#[test]
fn a_loop_without_its_opening_parenthesis_is_one_error_and_keeps_its_block() {
    for (name, line, found) in [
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
            "loop_that_awaits_without_its_opening_one",
            "for await number n of numbers()) { g(n) }",
            "await",
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let expected = [no_opening_paren(&input, line, found)];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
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

/// In markup the header is the whole of what tells `@for` from text, so its one error is over the
/// line's start, and says how to write both (Language specification → Markup → Modes → Back to
/// code with @, rule 3).
#[test]
fn a_loop_in_markup_without_its_opening_one_is_one_error_and_keeps_its_block() {
    for (name, header, fix) in [
        (
            "markup_loop_without_its_opening_one",
            "Row r of rows",
            NoteId::WriteIt.with(["@for (Row r of rows; key r.id) {"]),
        ),
        (
            "markup_loop_taken_apart_without_its_opening_one",
            "const [name, age] of ages; key name",
            NoteId::ReadEntryInTheBlock
                .with(["@for (MapEntry<string, number> e of ages.entries; key e.key) {"]),
        ),
    ] {
        let input = format!("<ul>@for {header}) {{ <li>a</li> }}</ul>\n<p>b</p>\n");
        let checked = assert_parse(
            name,
            Entry::Content,
            &input,
            &[diag(
                S025 {
                    found: format!("@for {header}) {{"),
                    word: "a @for",
                    missing: NoteId::ParensAroundHeader,
                    fix,
                    text: "@for",
                    escaped: "\\@for",
                },
                at(&input, "@for", 0),
                "@for",
            )],
        );
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 3, "{input}");
    }
}

/// A loop's word alone on its line has no header at all: that's the error of its line. The line below it,
/// which may start a statement, stays that statement, with its own mistake if it has one.
#[test]
fn a_loops_word_alone_above_any_line_is_one_error_and_keeps_the_line() {
    for below in ["i", "i, v", "i, v names", "x = 1", "g(i)", "if (a) { g() }"] {
        let line = check(Entry::Body, below);
        let input = format!("a()\nfor\n{below}\n");
        let checked = check(Entry::Body, &input);
        let start = input.find(below).expect("the line is in the input");
        let mut expected = vec![diag(
            S020 {
                expected: NoteId::Quoted.with(["("]),
                found: NoteId::ALineBreak,
                fix: NoteId::AddHere.with([NoteId::Quoted.with(["("])]),
            },
            start - 1..start - 1,
            "",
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
