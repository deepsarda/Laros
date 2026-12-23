//! "An extra one is skipped, and the text after it is read as if it weren't there: `if (a)) { … }`
//! keeps its body" (Compiler → 10. The front end → The parser → Recovery, rule 2). So the tree is
//! the one of the text with no extra closer, but for the error node that holds it.

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at a closer that no bracket is open for.
fn closes_nothing(input: &str, closer: &str, nth: usize) -> Diag {
    let opener = if closer == ")" { "(" } else { "[" };
    diag(
        Code::S022,
        at(input, closer, nth),
        closer,
        &format!("this `{closer}` closes nothing: no `{opener}` is open here"),
        &format!("Remove it, or add the `{opener}` it was meant to close."),
    )
}

/// Each `(broken, meant)` differs by one closer, the `nth` of its kind, which is the one error.
fn assert_skipped(entry: Entry, closer: &str, cases: &[(&str, usize, &str)]) {
    for (broken, nth, meant) in cases {
        let expected = closes_nothing(broken, closer, *nth);
        assert_reads_as(entry, broken, meant, &[closer], &[expected]);
    }
}

#[test]
fn after_a_statements_header_it_leaves_the_header_its_body() {
    let cases = [
        ("if (a)) { b() }\nc()\n", 1, "if (a) { b() }\nc()\n"),
        ("while (a)) { b() }\nc()\n", 1, "while (a) { b() }\nc()\n"),
        (
            "for (string n of l)) { b() }\nc()\n",
            1,
            "for (string n of l) { b() }\nc()\n",
        ),
        (
            "match (s)) { 1 => 2 }\nc()\n",
            1,
            "match (s) { 1 => 2 }\nc()\n",
        ),
        ("after(5s)) { a() }\nc()\n", 1, "after(5s) { a() }\nc()\n"),
        (
            "everyFrame(number dt)) { a() }\nc()\n",
            1,
            "everyFrame(number dt) { a() }\nc()\n",
        ),
        ("if (a))\n{ b() }\nc()\n", 1, "if (a)\n{ b() }\nc()\n"),
        ("while (a))\n{ b() }\nc()\n", 1, "while (a)\n{ b() }\nc()\n"),
        (
            "if (a) { f(b))\n  c()\n}\nd()\n",
            2,
            "if (a) { f(b)\n  c()\n}\nd()\n",
        ),
    ];
    assert_skipped(Entry::Body, ")", &cases);
    let brackets = [("if (a)] { b() }\nc()\n", 0, "if (a) { b() }\nc()\n")];
    assert_skipped(Entry::Body, "]", &brackets);
}

/// "A closing bracket that the text around it can't use is one error of its own, and gives no
/// second one", so the missing block isn't another.
#[test]
fn after_a_header_with_no_block_it_is_the_one_error() {
    for (name, input) in [
        ("extra_paren_after_an_if_alone", "if (a))\ny = 2\n"),
        ("extra_paren_after_a_while_alone", "while (a))\ny = 2\n"),
        ("extra_paren_after_an_if_at_the_end", "if (a))"),
    ] {
        let expected = [closes_nothing(input, ")", 1)];
        assert_parse(name, Entry::Body, input, &expected);
    }
}

/// With a `(` open further out, the closer isn't one that closes nothing, but one more than there
/// are to close.
#[test]
fn in_a_record_a_map_or_a_list_in_a_call_it_leaves_the_call_its_own_paren() {
    for (broken, meant) in [
        ("f(Todo { a: g(1)) })\nc()\n", "f(Todo { a: g(1) })\nc()\n"),
        ("f({ \"a\": g(1)) })\nc()\n", "f({ \"a\": g(1) })\nc()\n"),
        ("f([g(1))])\nc()\n", "f([g(1)])\nc()\n"),
    ] {
        let expected = diag(
            Code::S148,
            at(broken, ")", 1),
            ")",
            "this `)` is one too many",
            "Remove it.",
        );
        assert_reads_as(Entry::Body, broken, meant, &[")"], &[expected]);
    }
}

/// Two in a row are one run of broken text, so one error, at the first (rule 1).
#[test]
fn two_in_a_row_are_one_error() {
    let input = "if ((a)))) { b() }\nc()\n";
    assert_reads_as(
        Entry::Body,
        input,
        "if ((a)) { b() }\nc()\n",
        &["))"],
        &[closes_nothing(input, ")", 2)],
    );
}

#[test]
fn in_a_value_it_leaves_the_value_whole() {
    let cases = [
        (
            "number x = if (a)) 1 else 2\nc()\n",
            1,
            "number x = if (a) 1 else 2\nc()\n",
        ),
        (
            "number x = if (a)) { 1 } else { 2 }\nc()\n",
            1,
            "number x = if (a) { 1 } else { 2 }\nc()\n",
        ),
        (
            "number x = if (a) b) else c\nd()\n",
            1,
            "number x = if (a) b else c\nd()\n",
        ),
        (
            "number x = match (s)) { 1 => 2 }\nc()\n",
            1,
            "number x = match (s) { 1 => 2 }\nc()\n",
        ),
        (
            "number x = f(a)) + 1\nc()\n",
            1,
            "number x = f(a) + 1\nc()\n",
        ),
        (
            "number x = (1 + 2)) * 3\nc()\n",
            1,
            "number x = (1 + 2) * 3\nc()\n",
        ),
        ("f(a)).b()\nc()\n", 1, "f(a).b()\nc()\n"),
        ("f(a))[0]\nc()\n", 1, "f(a)[0]\nc()\n"),
        (
            "boolean b = f(a)) is Foo\nc()\n",
            1,
            "boolean b = f(a) is Foo\nc()\n",
        ),
        (
            "run(() => f(a)) + 1)\nc()\n",
            3,
            "run(() => f(a)) + 1\nc()\n",
        ),
        ("a) = 3\nc()\n", 0, "a = 3\nc()\n"),
        ("a) += 3\nc()\n", 0, "a += 3\nc()\n"),
        (
            "s = \"a ${f(b))} c\"\nd()\n",
            1,
            "s = \"a ${f(b)} c\"\nd()\n",
        ),
        ("s = \"a ${b)} c\"\nd()\n", 0, "s = \"a ${b} c\"\nd()\n"),
    ];
    assert_skipped(Entry::Body, ")", &cases);
    let brackets = [
        ("z = [1, 2]]\nc()\n", 1, "z = [1, 2]\nc()\n"),
        ("z = [1, 2]].b\nc()\n", 1, "z = [1, 2].b\nc()\n"),
    ];
    assert_skipped(Entry::Body, "]", &brackets);
}

/// Inside a bracket of another kind, the list around it goes on.
#[test]
fn in_a_list_a_map_or_a_record_it_leaves_the_items_after_it() {
    let cases = [
        ("l = [f(1)), 2]\nc()\n", 1, "l = [f(1), 2]\nc()\n"),
        ("l = [f(1)) + 2]\nc()\n", 1, "l = [f(1) + 2]\nc()\n"),
        (
            "l = [\n  f(1)),\n  2\n]\nc()\n",
            1,
            "l = [\n  f(1),\n  2\n]\nc()\n",
        ),
        (
            "l = [\n  1,\n  f(2))\n]\nc()\n",
            1,
            "l = [\n  1,\n  f(2)\n]\nc()\n",
        ),
        (
            "l = [\n  f(1)) + 2,\n  3\n]\nc()\n",
            1,
            "l = [\n  f(1) + 2,\n  3\n]\nc()\n",
        ),
        (
            "m = {\n  \"a\": f(1)),\n  \"b\": 2\n}\nc()\n",
            1,
            "m = {\n  \"a\": f(1),\n  \"b\": 2\n}\nc()\n",
        ),
        (
            "r = R {\n  a: f(1))\n  b: 2\n}\nc()\n",
            1,
            "r = R {\n  a: f(1)\n  b: 2\n}\nc()\n",
        ),
    ];
    assert_skipped(Entry::Body, ")", &cases);
    let brackets = [("f(a, [b]], c)\nd()\n", 1, "f(a, [b], c)\nd()\n")];
    assert_skipped(Entry::Body, "]", &brackets);
}

#[test]
fn in_a_pattern_or_an_arm_it_leaves_the_arms_after_it() {
    let cases = [
        (
            "number n = match (s) {\n  Circle(r)) => 1\n  _ => 4\n}\nc()\n",
            2,
            "number n = match (s) {\n  Circle(r) => 1\n  _ => 4\n}\nc()\n",
        ),
        (
            "number n = match (s) {\n  Dot => f(2))\n  _ => 4\n}\nc()\n",
            2,
            "number n = match (s) {\n  Dot => f(2)\n  _ => 4\n}\nc()\n",
        ),
        (
            "number n = match (s) {\n  Dot => 1\n  )\n  _ => 4\n}\nc()\n",
            1,
            "number n = match (s) {\n  Dot => 1\n  _ => 4\n}\nc()\n",
        ),
    ];
    assert_skipped(Entry::Body, ")", &cases);
}

#[test]
fn in_a_declaration_it_leaves_the_declaration_whole() {
    let cases = [
        (
            "function void g(number a, number b)) { c() }\nfunction void h() { }\n",
            1,
            "function void g(number a, number b) { c() }\nfunction void h() { }\n",
        ),
        (
            "component A() {\n  <p>@{f(a))}</p>\n  <b>x</b>\n}\n",
            2,
            "component A() {\n  <p>@{f(a)}</p>\n  <b>x</b>\n}\n",
        ),
    ];
    assert_skipped(Entry::File, ")", &cases);
    let brackets = [(
        "@allow(a])\nfunction void g() { }\n",
        0,
        "@allow(a)\nfunction void g() { }\n",
    )];
    assert_skipped(Entry::File, "]", &brackets);
}

/// What follows it on its line is another statement, which isn't a second error: the line has one
/// mistake. On a line of its own, a closer is that line's error.
#[test]
fn between_statements_it_is_the_one_error_of_its_line() {
    let input = concat!(
        "save())\n",
        "save()) ;\n",
        "save()) log()\n",
        ")\n",
        "]\n",
        "a ) b\n",
        "c()\n"
    );
    assert_parse(
        "extra_closers_between_statements",
        Entry::Body,
        input,
        &[
            closes_nothing(input, ")", 1),
            closes_nothing(input, ")", 3),
            closes_nothing(input, ")", 5),
            closes_nothing(input, ")", 7),
            closes_nothing(input, "]", 0),
            closes_nothing(input, ")", 8),
        ],
    );
}
