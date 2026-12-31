//! Where state, a `derived`, a `ref`, a `mount` and an `effect` may stand: directly in the body of a component, a page or
//! a layout, never in a function, a branch or a row (Language specification → Declarations → Values, and Components,
//! pages and layouts → The body, rule 7).

use laros_diagnostics::messages::S208;

use crate::{Expected, compare, error};

/// The file that each row of a table stands in.
struct In {
    path: &'static str,
    before: &'static str,
    after: &'static str,
}

const COMPONENT: In = In {
    path: "ui/a.component.lr",
    before: "\
union Plan = Free | Pro
component Card(Markup children) { <div>@{children}</div> }
component Row(string name) {
  mut boolean editing = false
  <button on:click=@{() => editing = true}>@{name} @{if (editing) \"now\" else \"\"}</button>
}
component A(boolean open, Plan plan, List<string> names) {
",
    after: "\n}\n",
};

const FUNCTION: In = In {
    path: "lib/a.lr",
    before: "function void work(boolean open) {\n",
    after: "\n}\n",
};

const TEST: In = In {
    path: "lib/a.test.lr",
    before: "test \"adds\" {\n",
    after: "\n}\n",
};

impl In {
    /// Each row has its one error, and the correct code beside it, which looks most like it, has none.
    #[track_caller]
    fn assert_rows(&self, rows: &[(&str, Expected, &str)]) {
        let mut wrong = Vec::new();
        for (mistake, expected, right) in rows {
            for (row, expected) in [
                (mistake, std::slice::from_ref(expected)),
                (right, &[] as &[Expected]),
            ] {
                let file = format!("{}{row}{}", self.before, self.after);
                let (found, expected) = compare(&[(self.path, &file)], expected);
                if found != expected {
                    wrong.push(format!("{row}\n  has {found:#?}\n  and not {expected:#?}"));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} are wrong:\n\n{}",
            wrong.len(),
            wrong.join("\n\n")
        );
    }

    #[track_caller]
    fn assert_no_errors(&self, rows: &[&str]) {
        for row in rows {
            println!("{row}");
            let file = format!("{}{row}{}", self.before, self.after);
            let (found, none) = compare(&[(self.path, &file)], &[]);
            assert_eq!(found, none);
        }
    }
}

fn not_in_a_function(word: &str) -> Expected {
    error(S208::NotInAFunction { word })
}

fn not_in(word: &str, branch: &str) -> Expected {
    error(S208::NotInABranch { word, branch })
}

fn effect_in(branch: &str) -> Expected {
    error(S208::EffectInABranch { branch })
}

fn in_a_row(name: &str) -> Expected {
    error(S208::StateInARow { name })
}

fn not_needed_in(word: &str) -> Expected {
    error(S208::DerivedNotNeeded { word })
}

#[test]
fn a_function_has_variables_and_no_state() {
    FUNCTION.assert_rows(&[
        (
            "«effect» { log.info(\"x\") }",
            not_in_a_function("effect"),
            "log.info(\"x\")",
        ),
        (
            "«derived» number a = 1\nlog.info(\"a\", a: a)",
            not_in_a_function("derived"),
            "number a = 1\nlog.info(\"a\", a: a)",
        ),
        (
            "«url mut» string a = \"\"\nlog.info(a)",
            not_in_a_function("url mut"),
            "mut string a = \"\"\nlog.info(a)",
        ),
        (
            "«local mut» string a = \"\"\nlog.info(a)",
            not_in_a_function("local mut"),
            "mut string a = \"\"\nlog.info(a)",
        ),
        (
            "«ref» dom.HTMLElement box\nlog.info(\"x\")",
            not_in_a_function("ref"),
            "log.info(\"x\")",
        ),
        (
            "«source» boolean online = sources.online()\nlog.info(\"x\")",
            not_in_a_function("source"),
            "log.info(\"x\")",
        ),
        (
            "«mount» number width = dom.window.innerWidth\nlog.info(\"x\")",
            not_in_a_function("mount"),
            "number width = 3\nlog.info(\"x\", width: width)",
        ),
        // The function around it counts, and not the branch.
        (
            "if (open) { «effect» { log.info(\"x\") } }",
            not_in_a_function("effect"),
            "if (open) { log.info(\"x\") }",
        ),
    ]);
}

#[test]
fn a_function_or_a_handler_inside_a_component_is_a_function_too() {
    COMPONENT.assert_rows(&[
        (
            "function void start() {\n  «effect» { log.debug(\"x\") }\n}\n<button on:click=@{start}>Start</button>",
            not_in_a_function("effect"),
            "effect { log.debug(\"x\") }\n<button>Start</button>",
        ),
        (
            "function number count() {\n  «derived» number n = names.length\n  return n\n}\n<p>@{count()}</p>",
            not_in_a_function("derived"),
            "derived number n = names.length\n<p>@{n}</p>",
        ),
        (
            "<button on:click=@{() => { «effect» { log.debug(\"x\") } }}>Start</button>",
            not_in_a_function("effect"),
            "<button on:click=@{() => { log.debug(\"x\") }}>Start</button>",
        ),
        (
            "<button on:click=@{() => {\n  «local mut» number n = 0\n  n += 1\n}}>Add</button>",
            not_in_a_function("local mut"),
            "<button on:click=@{() => {\n  mut number n = 0\n  n += 1\n}}>Add</button>",
        ),
        (
            "effect {\n  «derived» number n = names.length\n  log.debug(\"n\", n: n)\n}",
            not_in_a_function("derived"),
            "effect {\n  number n = names.length\n  log.debug(\"n\", n: n)\n}",
        ),
        (
            "after(3s) { «effect» { log.debug(\"x\") } }",
            not_in_a_function("effect"),
            "after(3s) { log.debug(\"x\") }",
        ),
    ]);
    TEST.assert_rows(&[(
        "«derived» number n = 1\nassert n == 1",
        not_in_a_function("derived"),
        "number n = 1\nassert n == 1",
    )]);
}

#[test]
fn state_in_a_branch_belongs_to_the_top_of_the_component() {
    COMPONENT.assert_rows(&[
        (
            "if (open) {\n  «mut» number n = 0\n  <button on:click=@{() => n += 1}>@{n}</button>\n}",
            not_in("mut", "an `if`"),
            "mut number n = 0\nif (open) { <button on:click=@{() => n += 1}>@{n}</button> }",
        ),
        (
            "if (open) { <p>a</p> } else {\n  «mut» number n = 0\n  <p>@{n}</p>\n}",
            not_in("mut", "an `if`"),
            "if (open) { <p>a</p> } else {\n  number n = 0\n  <p>@{n}</p>\n}",
        ),
        (
            "<div>@if (open) {\n  «mut» number n = 0\n  <p>@{n}</p>\n}</div>",
            not_in("mut", "an `@if`"),
            "<div>@if (open) {\n  number n = 0\n  <p>@{n}</p>\n}</div>",
        ),
        (
            "match (plan) {\n  Free => {\n    «mut» number n = 0\n    <p>@{n}</p>\n  }\n  Pro => nothing\n}",
            not_in("mut", "a `match`"),
            "match (plan) {\n  Free => {\n    number n = 0\n    <p>@{n}</p>\n  }\n  Pro => nothing\n}",
        ),
        (
            "<div>@match (plan) {\n  Free => {\n    «mut» number n = 0\n    <p>@{n}</p>\n  }\n  Pro => nothing\n}</div>",
            not_in("mut", "a `@match`"),
            "<div>@match (plan) {\n  Free => {\n    number n = 0\n    <p>@{n}</p>\n  }\n  Pro => nothing\n}</div>",
        ),
        (
            "if (open) {\n  «url mut» string q = \"\"\n  <input field=@{q} aria-label=\"q\" />\n}",
            not_in("url mut", "an `if`"),
            "url mut string q = \"\"\nif (open) { <input field=@{q} aria-label=\"q\" /> }",
        ),
        (
            "if (open) {\n  «local mut» string q = \"\"\n  <input field=@{q} aria-label=\"q\" />\n}",
            not_in("local mut", "an `if`"),
            "local mut string q = \"\"\nif (open) { <input field=@{q} aria-label=\"q\" /> }",
        ),
        (
            "if (open) {\n  «source» boolean online = sources.online()\n  <p>@{if (online) \"on\" else \"off\"}</p>\n}",
            not_in("source", "an `if`"),
            "source boolean online = sources.online()\nif (open) { <p>@{if (online) \"on\" else \"off\"}</p> }",
        ),
        (
            "if (open) {\n  «mount» number width = dom.window.innerWidth\n  <p>a</p>\n}",
            not_in("mount", "an `if`"),
            "mount number width = dom.window.innerWidth\nif (open) { <p>a</p> }",
        ),
        // One error, and none about the tag that it names.
        (
            "if (open) {\n  «ref» dom.HTMLInputElement box\n  <input ref=@{box} aria-label=\"q\" />\n}",
            not_in("ref", "an `if`"),
            "ref dom.HTMLInputElement? box\nif (open) { <input ref=@{box} aria-label=\"q\" /> }",
        ),
    ]);
}

#[test]
fn an_effect_has_its_branch_or_its_loop_inside() {
    COMPONENT.assert_rows(&[
        (
            "if (open) { «effect» { log.debug(\"x\") } }",
            effect_in("an `if`"),
            "effect { if (open) { log.debug(\"x\") } }",
        ),
        (
            "<div>@if (open) { «effect» { log.debug(\"x\") } }</div>",
            effect_in("an `@if`"),
            "<div>@if (open) { <p>x</p> }</div>\neffect { if (open) { log.debug(\"x\") } }",
        ),
        (
            "match (plan) {\n  Free => { «effect» { log.debug(\"x\") } }\n  Pro => nothing\n}",
            effect_in("a `match`"),
            "effect {\n  match (plan) {\n    Free => { log.debug(\"x\") }\n    Pro => { log.debug(\"y\") }\n  }\n}",
        ),
        (
            "for (string name of names; key name) {\n  «effect» { log.debug(name) }\n  <p>@{name}</p>\n}",
            effect_in("a `for`"),
            "effect { for (string name of names) { log.debug(name) } }",
        ),
    ]);
}

/// "A row that needs state of its own becomes a component", like `Row`.
#[test]
fn a_row_with_state_becomes_a_component() {
    let right = "for (string name of names; key name) { <Row name=@{name} /> }";
    COMPONENT.assert_rows(&[
        (
            "for (string name of names; key name) {\n  mut boolean «editing» = false\n  <button on:click=@{() => editing = true}>@{name}</button>\n}",
            in_a_row("editing"),
            right,
        ),
        (
            "<ul>@for (string name of names; key name) {\n  mut boolean «editing» = false\n  <li on:click=@{() => editing = true}>@{name}</li>\n}</ul>",
            in_a_row("editing"),
            "<ul>@for (string name of names; key name) { <li><Row name=@{name} /></li> }</ul>",
        ),
        // At the top of the component there would be one for all rows.
        (
            "for (string name of names; key name) {\n  if (open) {\n    mut boolean «editing» = false\n    <button on:click=@{() => editing = true}>@{name}</button>\n  }\n}",
            in_a_row("editing"),
            "for (string name of names; key name) { if (open) { <Row name=@{name} /> } }",
        ),
        (
            "for (string name of names; key name) {\n  local mut string «note» = \"\"\n  <input field=@{note} aria-label=\"note\" />\n}",
            in_a_row("note"),
            right,
        ),
        (
            "for (string name of names; key name) {\n  ref dom.HTMLDivElement «box»\n  <div ref=@{box}>@{name}</div>\n}",
            in_a_row("box"),
            right,
        ),
        (
            "for (string name of names; key name) {\n  mount number «width» = dom.window.innerWidth\n  <p>@{name}</p>\n}",
            in_a_row("width"),
            right,
        ),
    ]);
}

/// "In a branch that produces markup" a plain declaration runs "when the branch is shown, and again whenever a value it
/// reads changes" (Declarations → Constants, rule 2).
#[test]
fn a_value_worked_out_in_a_branch_or_a_row_needs_no_derived() {
    COMPONENT.assert_rows(&[
        (
            "for (string name of names; key name) {\n  «derived» number n = name.length\n  <p>@{n}</p>\n}",
            not_needed_in("a `for`"),
            "for (string name of names; key name) {\n  number n = name.length\n  <p>@{n}</p>\n}",
        ),
        (
            "if (open) {\n  «derived» number n = names.length\n  <p>@{n}</p>\n}",
            not_needed_in("an `if`"),
            "if (open) {\n  number n = names.length\n  <p>@{n}</p>\n}",
        ),
        (
            "<div>@if (open) {\n  «derived» number n = names.length\n  <p>@{n}</p>\n}</div>",
            not_needed_in("an `@if`"),
            "<div>@if (open) {\n  number n = names.length\n  <p>@{n}</p>\n}</div>",
        ),
        (
            "match (plan) {\n  Free => {\n    «derived» number n = names.length\n    <p>@{n}</p>\n  }\n  Pro => nothing\n}",
            not_needed_in("a `match`"),
            "match (plan) {\n  Free => {\n    number n = names.length\n    <p>@{n}</p>\n  }\n  Pro => nothing\n}",
        ),
    ]);
}

/// Without the `derived`, the `await` would be the next error, so it isn't what's too much.
#[test]
fn a_derived_that_waits_moves_out_of_the_branch_or_the_row() {
    const POSTS: (&str, &str) = (
        "lib/posts.server.lr",
        "@public\nexpose function string getTitle(string slug) { return slug }\n",
    );
    let import = "import { getTitle } from \"~/lib/posts.server\"\n";
    let around = "component A(boolean open, List<string> slugs) {\n";
    for (row, expected) in [
        (
            "derived string title = await getTitle(\"tea\")\nif (open) { <p>@{title}</p> }",
            vec![],
        ),
        (
            "if (open) {\n  «derived» string title = await getTitle(\"tea\")\n  <p>@{title}</p>\n}",
            vec![not_in("derived", "an `if`")],
        ),
        (
            "for (string slug of slugs; key slug) {\n  derived string «title» = await getTitle(slug)\n  <p>@{title}</p>\n}",
            vec![in_a_row("title")],
        ),
    ] {
        println!("{row}");
        let file = format!("{import}{around}{row}\n}}\n");
        let (found, expected) = compare(&[(COMPONENT.path, &file), POSTS], &expected);
        assert_eq!(found, expected);
    }
}

/// As in React, where an `effect` returns what cleans up after it.
#[test]
fn an_effect_has_a_cleanup_and_gives_nothing_back() {
    let gives_nothing = || error(S208::EffectGivesNothing {});
    COMPONENT.assert_rows(&[
        (
            "effect {\n  log.debug(\"joined\")\n  «return () => log.debug(\"left\")»\n}",
            gives_nothing(),
            "effect {\n  log.debug(\"joined\")\n} cleanup {\n  log.debug(\"left\")\n}",
        ),
        (
            "effect {\n  log.debug(\"joined\")\n  «return () => {\n    log.debug(\"left\")\n  }»\n}",
            gives_nothing(),
            "effect {\n  () => void leave = () => {\n    log.debug(\"left\")\n  }\n  leave()\n}",
        ),
        (
            "effect {\n  if (!open) { «return null» }\n  log.debug(\"open\")\n}",
            gives_nothing(),
            "effect {\n  if (!open) { return }\n  log.debug(\"open\")\n}",
        ),
        // A function inside of it gives what it likes.
        (
            "effect { «return 5» }",
            gives_nothing(),
            "effect {\n  List<number> sizes = names.map((string name) => { return name.length })\n  log.debug(\"sizes\", sizes: sizes)\n}",
        ),
    ]);
}

/// "The `?` is there exactly when the element can be missing" (ref, mount and effect, rule 2).
#[test]
fn a_ref_to_a_tag_in_a_branch_may_be_missing() {
    let may_be_missing = |ty| error(S208::RefMayBeMissing { name: "box", ty });
    let (div, input) = ("dom.HTMLDivElement", "dom.HTMLInputElement");
    COMPONENT.assert_rows(&[
        (
            "ref dom.HTMLDivElement «box»\nif (open) { <div ref=@{box}>x</div> }",
            may_be_missing(div),
            "ref dom.HTMLDivElement? box\nif (open) { <div ref=@{box}>x</div> }",
        ),
        (
            "ref dom.HTMLDivElement «box»\nif (open) { <p>a</p> } else { <div ref=@{box}>x</div> }",
            may_be_missing(div),
            "ref dom.HTMLDivElement? box\nif (open) { <p>a</p> } else { <div ref=@{box}>x</div> }",
        ),
        (
            "ref dom.HTMLInputElement «box»\n<form>@if (open) { <p><input ref=@{box} aria-label=\"q\" /></p> }</form>",
            may_be_missing(input),
            "ref dom.HTMLInputElement? box\n<form>@if (open) { <p><input ref=@{box} aria-label=\"q\" /></p> }</form>",
        ),
        (
            "ref dom.HTMLDivElement «box»\nmatch (plan) {\n  Free => <div ref=@{box}>x</div>\n  Pro => nothing\n}",
            may_be_missing(div),
            "ref dom.HTMLDivElement? box\nmatch (plan) {\n  Free => <div ref=@{box}>x</div>\n  Pro => nothing\n}",
        ),
        // The tag around the branch is always there.
        (
            "ref dom.HTMLDivElement «box»\n<div>@if (open) { <div ref=@{box}>x</div> }</div>",
            may_be_missing(div),
            "ref dom.HTMLDivElement box\n<div ref=@{box}>@if (open) { <div>x</div> }</div>",
        ),
    ]);
}

#[test]
fn a_ref_to_a_tag_in_a_row_makes_the_row_a_component() {
    let in_a_row = || error(S208::RefInARow { name: "box" });
    COMPONENT.assert_rows(&[
        (
            "ref dom.HTMLDivElement «box»\nfor (string name of names; key name) { <div ref=@{box}>@{name}</div> }",
            in_a_row(),
            "ref dom.HTMLDivElement box\n<div ref=@{box}>@for (string name of names; key name) { <p>@{name}</p> }</div>",
        ),
        // A `?` doesn't help, since there's more than one.
        (
            "ref dom.HTMLLIElement? «box»\n<ul>@for (string name of names; key name) { <li ref=@{box}>@{name}</li> }</ul>",
            in_a_row(),
            "ref dom.HTMLUListElement box\n<ul ref=@{box}>@for (string name of names; key name) { <li>@{name}</li> }</ul>",
        ),
    ]);
}

#[test]
fn every_declaration_stands_directly_in_a_body() {
    let all = "\
  mut number n = 0
  derived number twice = n * 2
  source boolean online = sources.online()
  url mut string q = \"\"
  local mut string? theme = null
  ref dom.HTMLDivElement box
  mount number width = dom.window.innerWidth
  effect { log.debug(\"width\", width: width) }
  <div ref=@{box}><Shown /></div>
  <!-- Between two tags, too. -->
  mut boolean open = false
  <button on:click=@{() => open = !open}>@{n} @{twice}</button>";
    let shown = ("ui/shown.component.lr", "component Shown() { <p>a</p> }\n");
    for (path, header) in [
        ("ui/a.component.lr", "component A()"),
        ("routes/page.lr", "page Home()"),
        ("routes/layout.lr", "layout Root(Markup children)"),
    ] {
        println!("{header}");
        let children = if path.ends_with("layout.lr") {
            "\n  <main>@{children}</main>"
        } else {
            ""
        };
        let import = "import { Shown } from \"~/ui/shown.component\"\n";
        let file = format!("{import}{header} {{\n{all}{children}\n}}\n");
        let (found, none) = compare(&[(path, &file), shown], &[]);
        assert_eq!(found, none);
    }
}

#[test]
fn a_mut_stands_in_every_block_of_a_function() {
    FUNCTION.assert_no_errors(&[
        "if (open) {\n  mut number n = 0\n  n += 1\n}",
        "for (number one of [1, 2]) {\n  mut number n = one\n  n += 1\n}",
        "while (open) {\n  mut number n = 0\n  n += 1\n}",
        "List<number> more = [1, 2].map((number one) => {\n  mut number n = one\n  n += 1\n  return n\n})",
    ]);
    COMPONENT.assert_no_errors(&[
        "effect {\n  mut number n = 0\n  if (open) { n += 1 }\n  log.debug(\"n\", n: n)\n}",
        "function number count() {\n  mut number n = 0\n  for (string name of names) {\n    mut number length = name.length\n    length += 1\n    n += length\n  }\n  return n\n}\n<p>@{count()}</p>",
        "<button on:click=@{() => {\n  if (open) {\n    mut number n = 0\n    n += 1\n  }\n}}>Add</button>",
        // A row whose handler has a variable of its own.
        "for (string name of names; key name) {\n  <button on:click=@{() => {\n    mut number n = 0\n    n += 1\n  }}>@{name}</button>\n}",
    ]);
}
