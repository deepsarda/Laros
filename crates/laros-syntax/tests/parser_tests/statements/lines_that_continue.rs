//! "A line break ends a statement when the last token on the line can end one" (Language
//! specification → Lexical structure → Statements and line breaks). A line break anywhere else is
//! white space, so the tree is the one of the text on one line.

use crate::Entry;
use crate::reads_as::assert_goes_on;

/// Values whose last token can end a statement: a name, a call, brackets and literals.
const VALUES: [&str; 14] = [
    "a",
    "a.b",
    "a.if",
    "f(1)",
    "(a)",
    "l[0]",
    "f()?",
    "self",
    "1",
    "\"s @{a}\"",
    "[1, 2]",
    "{ \"a\": 1 }",
    "Todo { a: 1 }",
    "match (a) { _ => b }",
];

/// Rule 2: `.` or `?.`, a `?` after a value, a binary operator and `is`.
#[test]
fn a_line_that_starts_with_an_operator_or_a_dot_goes_on_with_the_value_above() {
    for value in VALUES {
        for line in [
            ".b",
            ".b(1)",
            "?.b",
            "?",
            "?.b",
            "* b",
            "/ b",
            "% b",
            "+ b",
            "< b",
            "<= b",
            "> b",
            ">= b",
            "== b",
            "!= b",
            "&& b",
            "|| b",
            "?? b",
            "is string",
            "is List<string>",
        ] {
            assert_goes_on(Entry::Body, &format!("x = {value}"), line);
            assert_goes_on(Entry::Body, &format!("return {value}"), line);
            assert_goes_on(Entry::Body, &format!("boolean x = !{value}"), line);
        }
    }
    // A long chain, each step on its line.
    assert_goes_on(
        Entry::Body,
        "x = users\n  .filter((User u) => u.active)",
        ".map(f)\n  + 1\n  > 2",
    );
}

#[test]
fn a_line_that_starts_with_an_assignment_goes_on_with_the_target_above() {
    for target in ["a", "a.b", "l[0]", "a.b.c", "number a", "mut string a"] {
        assert_goes_on(Entry::Body, target, "= 1");
    }
    for operator in ["+=", "-=", "*=", "/=", "%="] {
        assert_goes_on(Entry::Body, "a.b", &format!("{operator} 1"));
    }
}

#[test]
fn an_arrow_an_else_a_body_and_a_cleanup_go_on_with_the_line_above() {
    for (first, second) in [
        ("x = (number n)", "=> n + 1"),
        ("x = match (a) { Ok(number n)", "=> n; _ => 2 }"),
        ("x = if (a) 1", "else 2"),
        ("x = if (a) { 1 }", "else { 2 }"),
        ("if (a) { b() }", "else { c() }"),
        ("if (a) { b() }", "else if (c) { d() }"),
        // The header's body, on any line.
        ("if (a)", "{ b() }"),
        ("if (a) { b() } else", "{ c() }"),
        ("if (a) { b() } else if (c)", "{ d() }"),
        ("while (a)", "{ b() }"),
        ("for (string s of l)", "{ b(s) }"),
        ("x = match (a)", "{ _ => 1 }"),
        ("match (a)", "{ _ => b() }"),
        ("function void g()", "{ b() }"),
        ("mount Chart c = Chart(a)", "cleanup { c.destroy() }"),
        ("mount Chart c = make()?", "cleanup { c.destroy() }"),
        ("effect { b() }", "cleanup { c() }"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// Rule 1: "a line break after any other token, like `+`, `,`, `=` or `(`, continues the
/// statement".
#[test]
fn a_line_that_ends_with_a_token_that_ends_nothing_goes_on_below() {
    for operator in [
        "*", "/", "%", "+", "-", "<", "<=", ">", ">=", "==", "!=", "&&", "||", "??",
    ] {
        assert_goes_on(Entry::Body, &format!("x = a {operator}"), "b");
        assert_goes_on(Entry::Body, &format!("return f(1) {operator}"), "(b)");
    }
    for (first, second) in [
        ("x =", "1"),
        ("x +=", "f()"),
        ("number x =", "1"),
        ("mut", "number x = 1"),
        ("x = a.", "b"),
        ("x = a?.", "b()"),
        ("x = !", "a"),
        ("x = -", "a"),
        ("x = await", "f()"),
        ("x = a is", "string"),
        ("x = (number n) =>", "n"),
        ("x = if (a) 1 else", "2"),
        ("x = match (a) { _ =>", "2 }"),
        ("function", "void g() { b() }"),
        ("function void", "g() { b() }"),
        ("Todo x = () =>", "a = 1"),
        ("x = () =>", "a += 1"),
        ("x = () =>", "a()"),
        ("mount Chart c =", "page cleanup { g() }"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// Rule 3: "Inside `( )`, `[ ]` and the braces of a map literal, a line break never ends a
/// statement", so a `-` that starts a line there subtracts.
#[test]
fn no_line_break_inside_brackets_ends_anything() {
    for (first, second) in [
        ("f(", "a, b)"),
        ("f(a", ", b)"),
        ("f(a,", "b)"),
        ("f(a, b", ")"),
        ("f(a, b,", ")"),
        ("f(id:", "a)"),
        ("x = (a", "- b)"),
        ("x = [a", "- b, c]"),
        ("x = l[a", "- 1]"),
        ("x = (a.", "b)"),
        ("f(a.", "b, c)"),
        ("x = { \"a\": b?.", "c }"),
        ("x = [f,", "(b)]"),
        ("x = { \"a\"", ": b }"),
        ("x = { \"a\": b", "- c, \"d\": 1 }"),
        ("x = f((number n)", "=> n)"),
        ("if (a", "&& b) { c() }"),
        ("while (a", "- b > 0) { c() }"),
        ("for (string s", "of l) { b(s) }"),
        ("for (string s of", "l) { b(s) }"),
        ("x = match (a", "- b) { _ => 1 }"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// A `?` and an assignment's operator go on from the line above inside brackets as they do outside
/// them.
#[test]
fn a_question_mark_and_an_assignment_on_the_line_below_go_on_inside_brackets() {
    for (first, second) in [
        ("x = (load()", "?)"),
        ("f(load()", "?, 1)"),
        ("x = [load()", "?]"),
        ("x = { \"a\": load()", "? }"),
        ("if (load()", "?) { c() }"),
        ("f(() => a", "= 1)"),
        ("f(() => a.b", "+= 1, c)"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// "A line break never ends a statement" there either when the line below could be a value of its
/// own: a `(` after a value is a call, and a `[` an index.
#[test]
fn a_call_and_an_index_on_the_line_below_go_on_inside_brackets() {
    for (first, second) in [
        ("x = (f", "(b))"),
        ("x = [f", "(b), c]"),
        ("x = [l", "[0], c]"),
        ("g(f", "(b))"),
        ("x = { \"a\": l", "[0] }"),
        ("x = { \"a\": f", "(b), \"c\": 1 }"),
        ("x = l[f", "(b)]"),
        // A condition's parentheses, and a loop's.
        ("if (f", "(b)) { c() }"),
        ("while (l", "[0]) { c() }"),
        ("for (string s of f", "(b)) { c() }"),
        ("x = match (f", "(b)) { _ => c }"),
        // A timer's own parentheses.
        ("f(after", "(5s) { b() })"),
        ("x = [every", "(1m) { b() }, c]"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// A less-than, a rate's `per`, a record literal's `{` and the name after a pattern's type can each
/// start a line inside brackets, a header's too.
#[test]
fn the_middle_of_a_value_or_a_pattern_on_the_line_below_goes_on_inside_brackets() {
    for (first, second) in [
        ("f(a", "< b, c)"),
        ("x = [a.b", "< 3]"),
        ("if (a", "< b) { c() }"),
        ("while (f(a)", "< b) { c() }"),
        ("x = f(5", "per 1m)"),
        ("x = [5", "per 1m, c]"),
        ("x = { \"a\": 5", "per 1m }"),
        ("x = f(Todo", "{ a: 1 })"),
        ("if (a == Todo", "{ a: 1 }) { b() }"),
        ("while (f(Todo", "{ a: 1 })) { b() }"),
        ("for (string s of Todo", "{ a: 1 }.names) { b(s) }"),
        ("x = match (a) { A(User", "u) => 1 }"),
        ("x = match (a) { A(B", "(c)) => 1 }"),
        ("x = match (a) { A(List<B>", "c, D\n  e) => 1 }"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// An arm's `=>` can't end a statement, so what the arm does may stand on the line below.
#[test]
fn a_loop_on_the_line_below_an_arms_arrow_is_the_arms() {
    for (first, second) in [
        ("match (a) {\n  A =>", "for (string s of l) { b(s) }\n}"),
        ("match (a) {\n  A =>", "if (b) { c() }\n  _ => d()\n}"),
        ("match (a) {\n  A =>", "{ b() }\n  _ => d()\n}"),
        ("match (a) {\n  A =>", "b()\n  _ => d()\n}"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}
