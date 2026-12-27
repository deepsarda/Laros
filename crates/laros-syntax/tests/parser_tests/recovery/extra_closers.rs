//! "An extra one is skipped, and the text after it is read as if it weren't there: `if (a)) { … }`
//! keeps its body" (Compiler → 10. The front end → The parser → Recovery, rule 2). So the tree is
//! the one of the text with no extra closer, but for the error node that holds it.

use laros_diagnostics::messages::{S021, S022, S148};

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_errors, at, behind, diag};

/// The error at a closer that no bracket is open for.
fn closes_nothing(entry: Entry, input: &str, closer: &str, nth: usize) -> Diag {
    let opener = if closer == ")" { "(" } else { "[" };
    diag(
        S022 {
            close: closer,
            open: opener,
        },
        at(input, closer, nth),
        closer,
    )
    .with_its_edit(entry, input)
}

/// Each `(broken, meant)` differs by one closer, the `nth` of its kind, which is the one error.
fn assert_skipped(entry: Entry, closer: &str, cases: &[(&str, usize, &str)]) {
    for (broken, nth, meant) in cases {
        let expected = closes_nothing(entry, broken, closer, *nth);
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
    for input in ["if (a))\ny = 2\n", "while (a))\ny = 2\n", "if (a))"] {
        let expected = [diag(
            S022 {
                close: ")",
                open: "(",
            },
            at(input, ")", 1),
            ")",
        )
        .not_safe("")];
        assert_errors(Entry::Body, input, &expected);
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
        let expected = diag(S148 { close: ")" }, at(broken, ")", 1), ")").safe("");
        assert_reads_as(Entry::Body, broken, meant, &[")"], &[expected]);
    }
}

/// "And so is one behind other code on its line, when the bracket around it was opened on a line
/// above and still closes below." Each text has the one that's too many in `«…»`.
#[test]
fn in_a_bracket_that_closes_some_lines_below_it_leaves_every_line_in_its_place() {
    for marked in [
        "l.forEach((number n) => {\n  a(\"x\")«)»\n  b()\n})\nc()\n",
        "l.forEach((number n) => {\n  if (n > 1) {\n    a(n)«)»\n  }\n})\nc()\n",
        "l.forEach((number n) => {\n  m.forEach((number o) => {\n    a(o)\n  })\n  b(n)«)»\n})\nc()\n",
        "f({\n  \"a\": g(1, 2)«)»,\n  \"b\": 2,\n})\nc()\n",
        "f(Todo {\n  a: g(1, 2)«)»\n  b: 2\n})\nc()\n",
        "f([\n  1,\n  g(1, 2)«)»\n])\nc()\n",
        "x = [() => {\n  a(b[0]«]»)\n}]\nc()\n",
        "x = [{\n  \"a\": b[0]«]»,\n  \"b\": 2,\n}]\nc()\n",
    ] {
        let (before, rest) = marked.split_once('«').expect("a mark");
        let (close, after) = rest.split_once('»').expect("the mark's end");
        let place = before.len()..before.len() + close.len();
        assert_reads_as(
            Entry::Body,
            &format!("{before}{close}{after}"),
            &format!("{before}{after}"),
            &[close],
            &[diag(S148 { close }, place, close).safe("")],
        );
    }
}

/// The next line that stands as far left as the bracket's own isn't its close, or stands further left. So
/// what's missing is the `}`.
#[test]
fn in_a_bracket_that_is_never_closed_it_closes_the_one_further_out() {
    let callback = "l.forEach((number n) => {\n  a(n))\nb()\n";
    let brace = diag(S021::Brace {}, at(callback, "{", 0), "{");
    assert_errors(Entry::Body, callback, &[brace]);

    let in_a_function = "function void f() {\n  l.forEach((number n) => {\n    a(n))\n}\n";
    let brace = diag(S021::Brace {}, at(in_a_function, "{", 1), "{");
    assert_errors(Entry::File, in_a_function, &[brace]);

    let map = "f({\n  \"a\": 1,\n  \"b\": 2)\nb()\n";
    let bracket = S021::Bracket {
        open: "{",
        close: "}",
    };
    let brace = diag(bracket, at(map, "{", 0), "{").safe_over(behind(map, "2", 0), "}");
    assert_errors(Entry::Body, map, &[brace]);
}

/// Each closes nothing, and the first is the one shown on their line.
#[test]
fn two_in_a_row_show_one_error() {
    let input = "if ((a)))) { b() }\nc()\n";
    assert_reads_as(
        Entry::Body,
        input,
        "if ((a)) { b() }\nc()\n",
        &["))"],
        &[diag(
            S022 {
                close: ")",
                open: "(",
            },
            at(input, ")", 2),
            ")",
        )
        .not_safe("")],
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
            "s = \"a @{f(b))} c\"\nd()\n",
            1,
            "s = \"a @{f(b)} c\"\nd()\n",
        ),
        ("s = \"a @{b)} c\"\nd()\n", 0, "s = \"a @{b} c\"\nd()\n"),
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
    let closers = [(")", 1), (")", 3), (")", 5), (")", 7), ("]", 0), (")", 8)];
    let errors = closers.map(|(closer, nth)| closes_nothing(Entry::Body, input, closer, nth));
    assert_errors(Entry::Body, input, &errors);
}
