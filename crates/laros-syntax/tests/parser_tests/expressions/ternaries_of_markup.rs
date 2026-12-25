//! JavaScript's `c ? a : b` with markup in it, as React shows one of two: "`if (c) a else b`, and
//! for markup `if (c) { <p>a</p> } else { <b>b</b> }`, which stands in a body too" (Language
//! specification → Lexical structure → Operators and punctuation). It's one error at the `?`.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// How many of the places are for a statement.
const STATEMENTS: usize = 6;

/// Places for a value, whose text goes on below. The first ones are statements.
const PLACES: [(Entry, &str); 21] = [
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "g();\n§;\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (
        Entry::File,
        "component A(boolean done) {\n  §\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component A(boolean done) {\n  <p>x</p>\n  §\n  <p>y</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "page Home(boolean done) {\n  g()\n  §\n}\n"),
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Body, "Markup m = §\ny = 2\n"),
    (Entry::Body, "x = (§)\ny = 2\n"),
    (Entry::Body, "x = [§, 1]\ny = 2\n"),
    (Entry::Body, "l.map((Todo t) => §)\ny = 2\n"),
    (Entry::File, "Markup m = §\nrecord R { string s }\n"),
    (
        Entry::File,
        "function Markup f(boolean done) {\n  return §\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "f(§)\ny = 2\n"),
    (Entry::Body, "f(a, §, b)\ny = 2\n"),
    (Entry::Body, "f(a, icon: §)\ny = 2\n"),
    (Entry::Content, "<p>@{§}</p>\n<p>y</p>\n"),
    (Entry::Content, "<div>x @{ § } y</div>\n<p>y</p>\n"),
    (Entry::Content, "<Card icon=@{§} />\n<p>y</p>\n"),
    (
        Entry::Content,
        "<Card icon=@{§} title=\"a\">x</Card>\n<p>y</p>\n",
    ),
    (
        Entry::Content,
        "<ul>@if (a) { <li>@{§}</li> }</ul>\n<p>y</p>\n",
    ),
];

/// What's written, up to its `?` and after it, and the two values as they stand in the braces of an `if`.
/// An advice shows no element over several lines.
const TERNARIES: [(&str, &str, [&str; 2]); 28] = [
    ("done ", " <p>a</p> : <b>b</b>", ["<p>a</p>", "<b>b</b>"]),
    (
        "done ",
        " (<p>a</p>) : (<b>b</b>)",
        ["<p>a</p>", "<b>b</b>"],
    ),
    ("done ", " (<p>a</p>) : <b>b</b>", ["<p>a</p>", "<b>b</b>"]),
    (
        "done ",
        " (\n  <p>a</p>\n) : (\n  <b>b</b>\n)",
        ["<p>a</p>", "<b>b</b>"],
    ),
    ("done ", " (\n  <p>\n    a\n  </p>\n) : null", ["…", "null"]),
    (
        "done\n    ",
        " <p>a</p>\n    : <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "done\n    ",
        " (<p>a</p>)\n    : (<b>b</b>)",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "done ",
        " <p>a</p> :\n    <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "done ",
        "\n    <p>a</p> :\n    <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "done ",
        "\n    <p>a</p>\n    : <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "done ",
        "\n    (<p>a</p>) :\n    (<b>b</b>)",
        ["<p>a</p>", "<b>b</b>"],
    ),
    ("done ", "\n    <p>a</p> :\n    null", ["<p>a</p>", "null"]),
    ("done ", "\n    null :\n    <p>a</p>", ["null", "<p>a</p>"]),
    (
        "a is Admin ",
        "\n    <p>a</p> :\n    <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "done ",
        " <Card\n    title=\"a\"\n  /> : <b>b</b>",
        ["…", "<b>b</b>"],
    ),
    (
        "done ",
        " <p>(a)</p> : <b>b</b>",
        ["<p>(a)</p>", "<b>b</b>"],
    ),
    (
        "done ",
        "\n    <div class=\"a > b\" title=\"@{x > 1}\">\n      <br>\n      @if (a < b) { <p>a</p> } else { <i>b</i> }\n      @{todos.map((Todo t) => <li>@{t.name}</li>)}\n    </div> :\n    <b>b</b>",
        ["…", "<b>b</b>"],
    ),
    // One side with markup is enough.
    ("done ", " <p>a</p> : null", ["<p>a</p>", "null"]),
    ("done ", " null : <b>b</b>", ["null", "<b>b</b>"]),
    ("done ", " \"a\" : <b>b</b>", ["\"a\"", "<b>b</b>"]),
    (
        "done ",
        " <Card title=\"a\" /> : <b>b</b>",
        ["<Card title=\"a\" />", "<b>b</b>"],
    ),
    (
        "done ",
        " <img src=\"/a.png\" alt=\"\"> : null",
        ["<img src=\"/a.png\" alt=\"\">", "null"],
    ),
    // The `?` and the `:` of the text are no operators.
    (
        "done ",
        " <p>a ? b : c</p> : <b title=\"a ? b : c\">b</b>",
        ["<p>a ? b : c</p>", "<b title=\"a ? b : c\">b</b>"],
    ),
    (
        "done ",
        " <p>@{a}: @{b}</p> : <b>b</b>",
        ["<p>@{a}: @{b}</p>", "<b>b</b>"],
    ),
    ("!done ", " <p>a</p> : <b>b</b>", ["<p>a</p>", "<b>b</b>"]),
    (
        "n > 1 && done ",
        " <p>a</p> : <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "l.any((Todo t) => t.done) ",
        " <p>a</p> : <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
    (
        "a is Admin ",
        " <p>a</p> : <b>b</b>",
        ["<p>a</p>", "<b>b</b>"],
    ),
];

/// The error at the `?` that starts at `start`, whose advice writes `right`.
fn no_ternary(start: usize, right: &str) -> Diag {
    diag(
        Code::S059,
        start..start + 1,
        "?",
        "`? :` is JavaScript's, and Laros has no such operator",
        &format!("Write {right}."),
    )
}

/// The `if` with braces for a ternary: "`if (c) { <p>a</p> } else { <b>b</b> }`". A `null` is a value like
/// any other, "`else { null }`", but in a statement it does nothing.
fn in_braces(condition: &str, [a, b]: [&str; 2], is_statement: bool) -> String {
    let condition = condition.trim_end();
    match (a, b) {
        (a, "null") if is_statement => format!("if ({condition}) {{ {a} }}"),
        ("null", b) if is_statement => format!("if ({condition}) {{ }} else {{ {b} }}"),
        (a, b) => format!("if ({condition}) {{ {a} }} else {{ {b} }}"),
    }
}

/// The right text in each place is an `if` like the one advised, so it's checked to be valid there too.
#[test]
fn a_ternary_of_markup_is_one_error_whose_advice_is_an_if_with_braces() {
    let mut wrong = Vec::new();
    for (nth, place) in PLACES.into_iter().enumerate() {
        for (condition, both, values) in TERNARIES {
            let written = format!("{condition}?{both}");
            let right = in_braces(condition, values, nth < STATEMENTS);
            // What an advice leaves out is no code.
            let valid = right.replace('…', "<i>c</i>");
            wrong.extend(differs(place, &written, &valid, |start| {
                no_ternary(start + condition.len(), &right)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * TERNARIES.len());
}

/// Markup in the condition is none of the two values.
#[test]
fn a_ternary_of_other_values_keeps_the_advice_with_no_braces() {
    let mut wrong = Vec::new();
    let places = &PLACES[STATEMENTS..];
    let rows = [
        ("done ", " a : b", "if (done) a else b"),
        (
            "done ",
            " \"<p>a</p>\" : \"\"",
            "if (done) \"<p>a</p>\" else \"\"",
        ),
        ("done ", " (a) : (b)", "if (done) a else b"),
        ("done ", " a < b : c > d", "if (done) a < b else c > d"),
        ("f(<p>a</p>) ", " a : b", "if (f(<p>a</p>)) a else b"),
    ];
    for place in places {
        for (condition, both, right) in rows {
            let written = format!("{condition}?{both}");
            wrong.extend(differs(*place, &written, right, |start| {
                no_ternary(start + condition.len(), right)
            }));
        }
    }
    assert_none(&wrong, places.len() * rows.len());
}

/// "As a statement, `if (c) { a } else { b }`": one without braces is no statement of Laros, so the
/// advice for a value would only lead to the next error.
#[test]
fn a_ternary_as_a_statement_is_told_an_if_with_braces() {
    let mut wrong = Vec::new();
    let both = ["save()", "cancel()"];
    let rows = [
        ("done ", " save() : cancel()", both),
        ("done ", " (save()) : (cancel())", both),
        ("done ", " \"a\" : \"b\"", ["\"a\"", "\"b\""]),
        ("!done && n > 1 ", " save() : null", ["save()", "null"]),
        ("done\n    ", " save()\n    : cancel()", both),
        ("done ", "\n    save() :\n    cancel()", both),
    ];
    for place in &PLACES[..STATEMENTS] {
        for (condition, values, both) in rows {
            let written = format!("{condition}?{values}");
            let right = in_braces(condition, both, true);
            wrong.extend(differs(*place, &written, &right, |start| {
                no_ternary(start + condition.len(), &right)
            }));
        }
    }
    assert_none(&wrong, STATEMENTS * rows.len());
}

/// A lambda's value, an arm's and a hole's are values, also where the whole is a statement.
#[test]
fn a_ternary_as_a_value_inside_a_statement_keeps_the_advice_for_a_value() {
    let places = [
        (Entry::Body, "() => §\ny = 2\n"),
        (Entry::Body, "match (x) {\n  1 => §\n  _ => c()\n}\ny = 2\n"),
        (Entry::Body, "g(\"@{§}\")\ny = 2\n"),
        (Entry::Content, "<Button onClick=@{() => §} />\n<p>y</p>\n"),
    ];
    let mut wrong = Vec::new();
    for place in places {
        let right = "if (done) save() else cancel()";
        wrong.extend(differs(place, "done ? save() : cancel()", right, |start| {
            no_ternary(start + "done ".len(), right)
        }));
    }
    assert_none(&wrong, places.len());
}

/// "`a ? 1 : b ? 2 : 3` is one error for the whole chain", and its advice is all of it.
#[test]
fn a_chain_of_ternaries_over_lines_is_one_error_that_writes_the_whole_chain() {
    for (first, second) in [("save()", "cancel()"), ("<p>a</p>", "<i>b</i>")] {
        for (then, other) in [(" ", " "), ("\n    ", "\n      ")] {
            let input = format!(
                "component C(boolean c, boolean d) {{\n  c ?{then}{first} :{then}d ?{other}{second} :{other}{second}\n}}\nrecord R {{ string s }}\n"
            );
            let right =
                format!("if (c) {{ {first} }} else if (d) {{ {second} }} else {{ {second} }}");
            assert_eq!(
                check(Entry::File, &input).diags,
                [no_ternary(at(&input, "?", 0).start, &right)],
                "{input}"
            );
        }
    }
}

/// `load()?` passes its failure up, and the markup below it is the body's next line.
#[test]
fn a_question_mark_after_a_call_above_markup_is_no_ternary() {
    let body = |line: &str| format!("component C() {{\n  {line}\n}}\n");
    for (entry, written, on_its_own) in [
        (
            Entry::File,
            body("load()?\n  <p>a</p>"),
            body("load()?;\n  <p>a</p>"),
        ),
        (
            Entry::File,
            body("load() ?\n  <p>a</p>"),
            body("load()?;\n  <p>a</p>"),
        ),
        (
            Entry::File,
            body("load() ?\n  <p>a</p>\n  <b>b : c</b>"),
            body("load()?;\n  <p>a</p>\n  <b>b : c</b>"),
        ),
        (
            Entry::Body,
            "load() ?\n(<p>a</p>)\n".to_owned(),
            "load()?;\n(<p>a</p>)\n".to_owned(),
        ),
    ] {
        let checked = check(entry, &written);
        assert_eq!(checked.diags, [], "{written:?}");
        let meant = check(entry, &on_its_own);
        assert_eq!(meant.diags, [], "{on_its_own:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&meant.root()),
            "{written:?}"
        );
    }
}

/// The ternary in the last element's hole is none of the chain, so it's an error of its own.
#[test]
fn a_ternary_in_an_element_of_a_chain_is_an_error_beside_the_chains() {
    let input = concat!(
        "component A(number n) {\n",
        "  n == 0 ? <p>none</p> : n == 1 ? <p>one</p> :\n",
        "    <b>@{n > 9 ? \"many\" : \"some\"}</b>\n",
        "  <p>y</p>\n",
        "}\n",
    );
    let question = |nth| at(input, "?", nth).start;
    let inner = "if (n > 9) \"many\" else \"some\"";
    let chain = format!(
        "if (n == 0) {{ <p>none</p> }} else if (n == 1) {{ <p>one</p> }} else {{ <b>@{{{inner}}}</b> }}"
    );
    assert_parse(
        "ternaries_of_markup_in_a_chain",
        Entry::File,
        input,
        &[
            no_ternary(question(0), &chain),
            no_ternary(question(2), inner),
        ],
    );
}
