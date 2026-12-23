//! "A body has no `return`: its markup stands in it. `return <p>…</p>`, `return (<p>…</p>)` and
//! `return null`, directly in the body of a component, a page or a layout, or in an `if`, a `for` or
//! a `match` arm there, are one compile error each, at the `return`. What stands after it is still
//! read, so it adds none. A function, a lambda and a handler inside the body have their `return` as
//! anywhere" (Language specification → Declarations → Components, pages and layouts, rule 8). A
//! `return` with markup below it is in `early_returns_in_a_body_of_markup.rs`.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Whose body it is, and files with `§` for a statement in it. No markup stands below it.
const BODIES: [(&str, &str); 14] = [
    (
        "a component",
        "component Card() {\n  §\n}\nrecord R { string s }\n",
    ),
    ("a component", "component Card() { § }\nnumber n = 1\n"),
    (
        "a component",
        "export component Card(string s) uses Cart {\n  number a = 1\n\n  §\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b) {\n  <p>c</p>\n  if (b) { § }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b) {\n  if (b) {\n    <p>c</p>\n  } else {\n    §\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(boolean b) {\n  if (b) { <p>c</p> } else if (!b) { § } else { <p>d</p> }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(List<string> l) {\n  for (string s of l; key s) {\n    §\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(number a) {\n  match (a) {\n    1 => { § }\n    _ => <p>c</p>\n  }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component Card(number a, boolean b) {\n  match (a) {\n    1 => {\n      if (b) {\n        §\n      }\n    }\n    _ => <p>c</p>\n  }\n}\nnumber n = 1\n",
    ),
    ("a page", "page Home() {\n  §\n}\nnumber n = 1\n"),
    (
        "a page",
        "export page Home(string id) {\n  <p>c</p>\n  if (id == \"\") { § }\n}\nnumber n = 1\n",
    ),
    (
        "a layout",
        "layout Frame(Markup children) {\n  §\n}\nnumber n = 1\n",
    ),
    (
        "a layout",
        "layout Frame(Markup children) {\n  <p>@{children}</p>\n  if (a) { § }\n}\nnumber n = 1\n",
    ),
    (
        "a component",
        "component A() { <p>a</p> }\ncomponent Card() {\n  §\n}\ncomponent B() { <p>b</p> }\n",
    ),
];

const REMOVE: &str = "Remove `return`.";
const NOTHING: &str = "To show nothing in some case, put the markup in an if: if (…) { <p>…</p> }.";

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

const RETURNS_OF_MARKUP: [&str; 6] = [
    "return <p>a</p>",
    "return <p>a</p>;",
    "return (<p>a</p>)",
    "return (\n    <p>a</p>\n  )",
    "return (\n    <div>\n      <p>a</p>\n      <Row />\n    </div>\n  );",
    "return <Row title=@{s} />",
];

/// [`BODIES`] but the one with a `for`, where a `return` of markup has an advice of its own.
fn bodies_without_a_for() -> impl Iterator<Item = (&'static str, &'static str)> {
    BODIES
        .into_iter()
        .filter(|(_, file)| !file.contains("for ("))
}

#[test]
fn a_return_of_markup_is_one_error_at_its_word() {
    let mut wrong = Vec::new();
    for (whose, file) in bodies_without_a_for() {
        for written in RETURNS_OF_MARKUP {
            wrong.extend(differs((Entry::File, file), written, "<p>a</p>", |start| {
                no_return(start, whose, REMOVE).safe("")
            }));
        }
    }
    assert_none(
        &wrong,
        bodies_without_a_for().count() * RETURNS_OF_MARKUP.len(),
    );
}

#[test]
fn a_body_whose_return_the_fix_took_out_has_no_error() {
    for (_, file) in BODIES {
        for written in RETURNS_OF_MARKUP {
            let fixed = file.replace('§', written).replace("return", "");
            assert_eq!(check(Entry::File, &fixed).diags, [], "{fixed}");
        }
    }
}

/// A body shows markup, and text on its own is none, so there's more to do than to take the word
/// out.
#[test]
fn a_return_of_another_value_has_no_fix() {
    let mut wrong = Vec::new();
    let returns = ["return \"a\"", "return children", "return f(1)"];
    for (whose, file) in bodies_without_a_for() {
        for written in returns {
            wrong.extend(differs((Entry::File, file), written, "<p>a</p>", |start| {
                no_return(start, whose, REMOVE)
            }));
        }
    }
    assert_none(&wrong, bodies_without_a_for().count() * returns.len());
}

/// "A branch without braces needs them once the word is gone."
#[test]
fn a_return_in_a_branch_without_braces_is_told_to_write_them() {
    let braces = "Remove `return`, and put the markup in braces, like: { <p>…</p> }.";
    let mut wrong = Vec::new();
    let files = [
        "component Card(boolean b) {\n  §\n}\nnumber n = 1\n",
        "component Card(boolean b) {\n  <h1>a</h1>\n  §\n  number m = 1\n}\nnumber n = 1\n",
    ];
    // The text before the `return`, and the text after its markup.
    let branches = [
        ("if (b) ", ""),
        ("if (b)\n    ", ""),
        ("if (b) { <p>c</p> } else ", ""),
        ("if (b) { <p>c</p> } else if (!b) ", " else { <p>d</p> }"),
    ];
    for file in files {
        for (before, after) in branches {
            for markup in ["<p>a</p>", "(<p>a</p>)"] {
                let written = format!("{before}return {markup}{after}");
                let right = format!("{before}{{ <p>a</p> }}{after}");
                wrong.extend(differs((Entry::File, file), &written, &right, |start| {
                    no_return(start + before.len(), "a component", braces)
                }));
            }
        }
    }
    assert_none(&wrong, files.len() * branches.len() * 2);
}

/// Declarations, `style` and a last `return null` show nothing, so the `return` above them is as one
/// with nothing below it.
#[test]
fn what_shows_nothing_below_a_return_leaves_its_fix() {
    let mut wrong = Vec::new();
    let below = [
        "number n = 1",
        "mut number n = 1",
        "function Markup row(number a) { return <li>@{a}</li> }",
        "effect { g() }",
        "mount number n = 1 cleanup { g() }",
        "ref dom.HTMLElement e",
        "style { p { color: red } }",
    ];
    for below in below {
        let file = format!(
            "component Card(boolean b) {{\n  if (b) {{ § }}\n  {below}\n}}\nnumber n = 1\n"
        );
        let place = (Entry::File, &file[..]);
        wrong.extend(differs(place, "return <p>a</p>", "<p>a</p>", |start| {
            no_return(start, "a component", REMOVE).safe("")
        }));
    }
    assert_none(&wrong, below.len());
}

/// It shows nothing in one case, which an `if` around the markup does in Laros.
#[test]
fn a_return_of_null_is_one_error_that_writes_an_if() {
    let mut wrong = Vec::new();
    let returns = ["return null", "return null;", "return (null)", "return"];
    for (whose, file) in BODIES {
        for written in returns {
            wrong.extend(differs((Entry::File, file), written, "<p>a</p>", |start| {
                no_return(start, whose, NOTHING)
            }));
        }
    }
    assert_none(&wrong, BODIES.len() * returns.len());
}

#[test]
fn a_return_in_a_function_a_lambda_or_a_handler_inside_a_body_is_no_error() {
    let input = concat!(
        "component Card(List<number> l) {\n",
        "  function number twice(number a) { return a * 2 }\n",
        "  function Markup row(number a) {\n",
        "    if (a > 1) { return <li>b</li> }\n",
        "    return <li>@{a}</li>\n",
        "  }\n",
        "  List<number> all = l.map((number a) => { return twice(a) })\n",
        "  <button on:click=@{() => {\n",
        "    if (l.isEmpty) { return }\n",
        "    log.info(all)\n",
        "  }}>a</button>\n",
        "  <ul>@for (number a of l; key a) { <li>@{row(a)}</li> }</ul>\n",
        "}\n",
    );
    assert_parse("returns_inside_a_body_of_markup", Entry::File, input, &[]);
}

#[test]
fn the_trees_of_returns_in_a_body_of_markup() {
    let input = concat!(
        "component Card(string title, boolean open) {\n",
        "  if (!open) { return null }\n",
        "  return (\n",
        "    <p>@{title}</p>\n",
        "  );\n",
        "}\n",
        "page Home() { return <p>a</p> }\n",
        "layout Frame(Markup children) { return <main>@{children}</main> }\n",
    );
    let error =
        |nth: usize, whose: &str, fix: &str| no_return(at(input, "return", nth).start, whose, fix);
    let checked = assert_parse(
        "returns_in_a_body_of_markup",
        Entry::File,
        input,
        &[
            error(0, "a component", NOTHING),
            error(1, "a component", REMOVE).safe(""),
            error(2, "a page", REMOVE).safe(""),
            error(3, "a layout", REMOVE).safe(""),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}

/// "`return done ? <p>…</p> : <b>…</b>` is one error too, with the `if` that says the same."
/// "Anywhere in a `for`" the word stopped the loop at its first item, so it's that advice there
/// (Declarations → Components, pages and layouts → The body, rule 8).
#[test]
fn a_return_of_a_choice_between_two_markups_is_one_error_that_writes_the_if() {
    let mut wrong = Vec::new();
    let returns = [
        "return done ? <p>a</p> : <b>b</b>",
        "return (done ? <p>a</p> : <b>b</b>)",
        "return done ? (\n    <p>a</p>\n  ) : (\n    <b>b</b>\n  );",
        "return done\n    ? <p>a</p>\n    : <b>b</b>",
        "return done ?\n    <p>a</p> :\n    <b>b</b>",
    ];
    for (whose, file) in BODIES {
        let fix = if file.contains("for (") {
            "Remove `return`: without it, every item shows. To show only one, find it first, like \
             l.find(…)."
        } else {
            "Write if (done) { <p>a</p> } else { <b>b</b> }."
        };
        for written in returns {
            wrong.extend(differs(
                (Entry::File, file),
                written,
                "if (done) { <p>a</p> } else { <b>b</b> }",
                |start| no_return(start, whose, fix),
            ));
        }
    }
    assert_none(&wrong, BODIES.len() * returns.len());
}
