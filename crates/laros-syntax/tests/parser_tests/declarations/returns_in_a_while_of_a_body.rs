//! "A body has no `return`: its markup stands in it", in a `while` there too: "in a `while`, the fix
//! line says to leave the loop with `break`" (Language specification → Declarations → Components,
//! pages and layouts, rule 8). It's the same in an `if`, a `for` or a `match` arm inside the loop. A
//! `while` never shows markup, so a tag after the `return` is told where it goes too.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Whose body it is, and files with `§` for a statement in a `while` of it.
const LOOPS: [(&str, &str); 17] = [
    (
        "a component",
        "component Card(boolean b) {\n  while (b) { § }\n  <p>c</p>\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card() {\n  mut number i = 0\n  while (i < 3) {\n    i += 1\n    §\n  }\n}\nnumber n = 1\n",
    ),
    // In a branch, with more of the loop below it or not.
    (
        "a component",
        "component Card(boolean b, boolean c) {\n  while (b) {\n    if (c) { § }\n    g()\n  }\n  <p>d</p>\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b, boolean c) {\n  while (b) {\n    if (c) { g() } else { § }\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b, boolean c) {\n  while (b) {\n    if (c) { g() } else if (!c) { § } else { h() }\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b, number a) {\n  while (b) {\n    match (a) {\n      1 => { § }\n      _ => g()\n    }\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b, number a) {\n  while (b) {\n    match (a) {\n      1 => g()\n      _ => {\n        if (a > 2) {\n          §\n        }\n      }\n    }\n  }\n}\nnumber n = 1\n",
    ),
    // In another loop inside it.
    (
        "a component",
        "component Card(boolean b, List<string> l) {\n  while (b) {\n    for (string s of l) {\n      g(s)\n      §\n    }\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b, boolean c) {\n  while (b) {\n    while (c) { § }\n  }\n}\nnumber n = 1\n",
    ),
    // The loop stands in a branch or in a row of the body.
    (
        "a component",
        "component Card(boolean b, boolean c) {\n  if (b) {\n    while (c) { § }\n    <p>d</p>\n  }\n  <p>e</p>\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b, List<string> l) {\n  for (string s of l; key s) {\n    while (b) { § }\n    <p>@{s}</p>\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b, number a) {\n  match (a) {\n    1 => {\n      while (b) { § }\n    }\n    _ => <p>c</p>\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a page",
        "page Home() {\n  while (b) { § }\n  <p>c</p>\n}\nnumber n = 1\n",
    ),
    (
        "a page",
        "export page Home(string id) {\n  while (b) {\n    if (id == \"\") {\n      §\n    }\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a layout",
        "layout Frame(Markup children) {\n  while (b) { § }\n  <main>@{children}</main>\n}\nnumber n = 1\n",
    ),
    (
        "a layout",
        "layout Frame(Markup children) {\n  while (b) {\n    for (string s of l) {\n      if (s == \"\") { § }\n    }\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component A() { <p>a</p> }\ncomponent Card() {\n  while (b) { § }\n}\ncomponent B() { <p>b</p> }\n",
    ),
];

const BREAK: &str = "To leave the loop, write `break`.";
const BREAK_IN_BRACES: &str = "To leave the loop, write `{ break }`.";
/// What follows either of them for a `return` of markup.
const BELOW: &str =
    " A while shows nothing, so put the markup below it, in an if: if (…) { <p>…</p> }.";

/// The one error at the `return` that starts at `start`, in the body of `whose`.
fn no_return(start: usize, whose: &str, fix: &str) -> Diag {
    diag(
        Code::S180,
        start..start + "return".len(),
        "return",
        &format!("{whose}'s body has no `return`: its markup stands in it"),
        fix,
    )
}

const RETURNS: [&str; 11] = [
    "return",
    "return;",
    "return null",
    "return null;",
    "return (null)",
    "return \"b\"",
    "return \"b\";",
    "return a",
    "return f(1)",
    "return a + 1",
    "return !open",
];

const RETURNS_OF_MARKUP: [&str; 6] = [
    "return <p>a</p>",
    "return <p>a</p>;",
    "return (<p>a</p>)",
    "return (\n        <p>a</p>\n      )",
    "return (\n        <div>\n          <p>a</p>\n          <Row />\n        </div>\n      );",
    "return <Row title=@{s} />",
];

/// The `break` of the advice stands in place of the `return`, with no error and with the same tree
/// around it.
#[test]
fn a_return_in_a_while_is_one_error_that_writes_break() {
    let mut wrong = Vec::new();
    for (whose, file) in LOOPS {
        for written in RETURNS {
            wrong.extend(differs((Entry::File, file), written, "break", |start| {
                no_return(start, whose, BREAK)
            }));
        }
    }
    assert_none(&wrong, LOOPS.len() * RETURNS.len());
}

#[test]
fn a_return_of_markup_in_a_while_is_told_to_put_it_below_the_loop() {
    let fix = format!("{BREAK}{BELOW}");
    let mut wrong = Vec::new();
    for (whose, file) in LOOPS {
        for written in RETURNS_OF_MARKUP {
            wrong.extend(differs((Entry::File, file), written, "break", |start| {
                no_return(start, whose, &fix)
            }));
        }
    }
    assert_none(&wrong, LOOPS.len() * RETURNS_OF_MARKUP.len());
}

/// The braces it lacks are part of the one error, so the advice writes them.
#[test]
fn a_return_without_braces_in_a_while_is_one_error_that_writes_break_in_braces() {
    let files = [
        (
            "a component",
            "component Card(boolean b) {\n  while (b) {\n    §\n  }\n  <p>d</p>\n}\nnumber n = 1\n",
        ),
        (
            "a component",
            "component Card(boolean b) {\n  while (b) {\n    g()\n    §\n    h()\n  }\n}\nnumber n = 1\n",
        ),
        (
            "a page",
            "page Home() {\n  while (b) {\n    §\n  }\n}\nnumber n = 1\n",
        ),
        (
            "a layout",
            "layout Frame(Markup children) {\n  while (b) {\n    §\n  }\n  <main>@{children}</main>\n}\nnumber n = 1\n",
        ),
    ];
    // The text before the `return`, and the text after its value.
    let branches = [
        ("if (c) ", ""),
        ("if (c)\n      ", ""),
        ("if (c) { g() } else ", ""),
        ("if (c) { g() } else if (!c) ", " else { h() }"),
        ("match (a) {\n      1 => ", "\n      _ => g()\n    }"),
        ("match (a) {\n      1 => g()\n      _ => ", "\n    }"),
    ];
    let of_markup = format!("{BREAK_IN_BRACES}{BELOW}");
    let returns = [
        ("return", BREAK_IN_BRACES),
        ("return null", BREAK_IN_BRACES),
        ("return \"b\"", BREAK_IN_BRACES),
        ("return f(1)", BREAK_IN_BRACES),
        ("return <p>a</p>", of_markup.as_str()),
        ("return (<p>a</p>)", of_markup.as_str()),
    ];
    let mut wrong = Vec::new();
    for (whose, file) in files {
        for (before, after) in branches {
            for (written, fix) in returns {
                let right = format!("{before}{{ break }}{after}");
                let written = format!("{before}{written}{after}");
                wrong.extend(differs((Entry::File, file), &written, &right, |start| {
                    no_return(start + before.len(), whose, fix)
                }));
            }
        }
    }
    assert_none(&wrong, files.len() * branches.len() * returns.len());
}

/// "A function, a lambda and a handler inside the body have their `return` as anywhere", with a
/// `while` around them or inside them.
#[test]
fn a_return_in_a_function_or_a_lambda_in_a_while_is_no_error() {
    let input = concat!(
        "component Card(List<number> l, boolean b) {\n",
        "  while (b) {\n",
        "    function number twice(number a) { return a * 2 }\n",
        "    List<number> all = l.map((number a) => { return twice(a) })\n",
        "    g(all, () => {\n",
        "      if (b) { return }\n",
        "      h()\n",
        "    })\n",
        "  }\n",
        "  function number? first(List<number> all) {\n",
        "    while (b) {\n",
        "      if (all.isEmpty) { return null }\n",
        "      return all[0]\n",
        "    }\n",
        "    return null\n",
        "  }\n",
        "  <button on:click=@{() => {\n",
        "    while (b) { return }\n",
        "  }}>@{first(l)}</button>\n",
        "}\n",
        "page Home(boolean b) {\n",
        "  while (b) { g(() => { return }) }\n",
        "}\n",
        "layout Frame(Markup children, boolean b) {\n",
        "  while (b) { g((number a) => { return a }) }\n",
        "  <main>@{children}</main>\n",
        "}\n",
    );
    assert_parse(
        "returns_of_code_in_a_while_of_a_body",
        Entry::File,
        input,
        &[],
    );
}

#[test]
fn the_trees_of_returns_in_a_while_of_a_body() {
    let input = concat!(
        "component Card(boolean b, List<string> l) {\n",
        "  while (b) {\n",
        "    if (l.isEmpty) { return null }\n",
        "    for (string s of l) {\n",
        "      if (s == \"\") return\n",
        "      return <p>@{s}</p>\n",
        "    }\n",
        "  }\n",
        "  return <p>a</p>\n",
        "}\n",
        "page Home() {\n",
        "  while (b) {\n",
        "    match (a) {\n",
        "      1 => return \"b\"\n",
        "      _ => { return f(1) }\n",
        "    }\n",
        "  }\n",
        "}\n",
        "layout Frame(Markup children) { while (b) { return children } }\n",
        "number n = 1\n",
    );
    let error =
        |nth: usize, whose: &str, fix: &str| no_return(at(input, "return", nth).start, whose, fix);
    let checked = assert_parse(
        "returns_in_a_while_of_a_body",
        Entry::File,
        input,
        &[
            error(0, "a component", BREAK),
            error(1, "a component", BREAK_IN_BRACES),
            error(2, "a component", &format!("{BREAK}{BELOW}")),
            // Outside the loop, it's as ever.
            error(3, "a component", "Remove `return`.").safe(""),
            error(4, "a page", BREAK_IN_BRACES),
            error(5, "a page", BREAK),
            error(6, "a layout", BREAK),
        ],
    );
    assert_eq!(checked.root().children().count(), 4);
}
