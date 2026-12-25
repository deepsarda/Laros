//! An `after response` block "is a scope of its own", which "has no `return`": it runs once the
//! answer has gone, so there's nothing to give a value to. "A lambda or a function inside it has its
//! own" (Language specification → Statements → after response, on a server, rule 3). That's so
//! wherever the block stands, in a component's body too, and in every branch and loop of it.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S180, S184},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Texts with `§` for the last statement of an `after response` block, in no loop of it.
const BLOCKS: [(Entry, &str); 13] = [
    (
        Entry::File,
        "expose function void save(string a) {\n  after response { § }\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "expose function Result<Viewer, E> save(string a) {\n  mail(a)\n  after response {\n    mail(a)?\n    §\n  }\n  return Ok(a)\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "function void f(boolean b) {\n  if (b) {\n    after response { § }\n  }\n  return\n}\nnumber n = 1\n",
    ),
    (Entry::Body, "after response { § }\ny = 2\n"),
    (
        Entry::Body,
        "g(() => {\n  after response { § }\n  h()\n})\n",
    ),
    // A branch of the block.
    (
        Entry::Body,
        "after response {\n  mail(a)\n  if (b) { § }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  if (b) { mail(a) } else { § }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  if (b) { mail(a) } else if (c) {\n    mail(c)\n    §\n  } else { g() }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  match (a) {\n    1 => { § }\n    _ => mail(a)\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  match (a) {\n    1 => mail(a)\n    _ => {\n      if (b) { § }\n    }\n  }\n}\ny = 2\n",
    ),
    // A body of markup has no `return` either, and the block's own error is the one.
    (
        Entry::File,
        "component Card() {\n  after response { § }\n  <p>a</p>\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "page Home() {\n  after response { § }\n  <p>a</p>\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "layout Frame(Markup children) {\n  after response { § }\n  <p>@{children}</p>\n}\nnumber n = 1\n",
    ),
];

/// The same with `§` in a loop of the block. A `for` there shows no markup, so `break` leaves it as
/// it leaves a `while` (Statements → break and continue, rule 2).
const LOOPS: [(Entry, &str); 14] = [
    (
        Entry::File,
        "expose function void save(string a) {\n  after response {\n    while (b) { § }\n    mail(a)\n  }\n}\nnumber n = 1\n",
    ),
    (
        Entry::Body,
        "after response {\n  while (b) {\n    g()\n    §\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  while (b) {\n    if (c) { § }\n    mail(a)\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  while (b) {\n    if (c) { mail(a) } else { § }\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  while (b) {\n    match (a) {\n      1 => { § }\n      _ => mail(a)\n    }\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  if (b) {\n    while (c) { § }\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  while (b) {\n    while (c) { § }\n  }\n}\ny = 2\n",
    ),
    (
        Entry::File,
        "component Card() {\n  after response {\n    while (b) { § }\n  }\n  <p>a</p>\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "expose function void save(List<string> l) {\n  after response {\n    for (string s of l) { § }\n    mail(a)\n  }\n}\nnumber n = 1\n",
    ),
    (
        Entry::Body,
        "after response {\n  for (string s of l) {\n    mail(s)\n    §\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  for (string s of l) {\n    if (s == \"\") { § }\n    mail(s)\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  for (string s of l) {\n    match (s) {\n      \"\" => { § }\n      _ => mail(s)\n    }\n  }\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "after response {\n  while (b) {\n    for (string s of l) { § }\n  }\n}\ny = 2\n",
    ),
    (
        Entry::File,
        "component Card(List<string> l) {\n  after response {\n    for (string s of l) { § }\n  }\n  <p>a</p>\n}\nnumber n = 1\n",
    ),
];

const RETURNS: [&str; 9] = [
    "return",
    "return;",
    "return null",
    "return null;",
    "return \"b\"",
    "return a",
    "return f(1)",
    "return Ok(a)",
    "return Err(Gone);",
];

/// The one error at the `return` that starts at `start`.
fn no_return(start: usize, fix: impl Into<Arg>) -> Diag {
    diag(S184 { fix }, start..start + "return".len(), "return")
}

/// Asserts that every `return` in each of `places` is the one error with `fix`, and that `right`
/// stands there with no error and with the same tree around it.
#[track_caller]
fn assert_one_error(places: &[(Entry, &str)], fix: impl Into<Arg> + Clone, right: &str) {
    let mut wrong = Vec::new();
    for &place in places {
        for written in RETURNS {
            wrong.extend(differs(place, written, right, |start| {
                no_return(start, fix.clone())
            }));
        }
    }
    assert_none(&wrong, places.len() * RETURNS.len());
}

#[test]
fn a_return_after_the_response_is_one_error_that_removes_it() {
    assert_one_error(&BLOCKS, NoteId::RemoveIt.with(["return"]), "g()");
}

#[test]
fn a_return_in_a_loop_after_the_response_is_one_error_that_writes_break() {
    assert_one_error(&LOOPS, NoteId::LeaveTheLoop.with(["break"]), "break");
}

/// Without the word, the lines below would run too: `if (b) { return }` above `mail(a)` sends the
/// mail that it's there to stop. So its advice says where they go.
#[test]
fn a_return_that_guards_the_lines_below_it_is_told_to_put_them_in_an_else() {
    let places = [
        (
            Entry::File,
            "expose function void save(string a) {\n  after response {\n    if (a == \"\") { § }\n    mail(a)\n  }\n}\nnumber n = 1\n",
        ),
        (
            Entry::Body,
            "after response {\n  if (b) {\n    g()\n    §\n  }\n  mail(a)\n  mail(c)\n}\ny = 2\n",
        ),
        (
            Entry::Body,
            "after response {\n  if (b) {\n    if (c) { § }\n    mail(a)\n  }\n}\ny = 2\n",
        ),
        (
            Entry::File,
            "component Card() {\n  after response {\n    if (b) { § }\n    mail(a)\n  }\n  <p>a</p>\n}\nnumber n = 1\n",
        ),
    ];
    assert_one_error(
        &places,
        NoteId::PutTheLinesBelowInAnElse.with(["Remove `return`"]),
        "g()",
    );
}

/// An arm has no `else`, so they go into the arm that they're for.
#[test]
fn a_return_in_an_arm_above_other_lines_is_told_to_put_them_into_their_branch() {
    let places = [
        (
            Entry::Body,
            "after response {\n  match (a) {\n    1 => { § }\n    _ => g()\n  }\n  mail(a)\n}\ny = 2\n",
        ),
        (
            Entry::File,
            "expose function void save(string a) {\n  after response {\n    match (a) {\n      \"\" => {\n        g()\n        §\n      }\n      _ => h()\n    }\n    mail(a)\n  }\n}\nnumber n = 1\n",
        ),
    ];
    let fix = NoteId::PutTheLinesBelowInTheirBranch.with(["Remove `return`"]);
    assert_one_error(&places, fix, "g()");
}

/// The function's own `return` is as ever around such a block, and so is one of a function or a
/// lambda inside it.
#[test]
fn a_return_outside_of_the_block_or_in_a_function_inside_it_is_no_error() {
    let input = concat!(
        "expose function Result<Viewer, E> save(string a, boolean b) {\n",
        "  if (b) { return Err(Gone) }\n",
        "  after response {\n",
        "    function number twice(number c) { return c * 2 }\n",
        "    List<number> all = l.map((number c) => { return twice(c) })\n",
        "    if (b) { g(() => { return }) }\n",
        "    for (number c of all) { g((number d) => { return c + d }) }\n",
        "    while (b) {\n",
        "      g(() => {\n",
        "        if (b) { return }\n",
        "        h()\n",
        "      })\n",
        "    }\n",
        "    match (a) {\n",
        "      \"\" => { g(() => { return 1 }) }\n",
        "      _ => mail(a)\n",
        "    }\n",
        "  }\n",
        "  while (b) { return Ok(a) }\n",
        "  return Ok(a)\n",
        "}\n",
        "function number f() {\n",
        "  after response { mail(a) }\n",
        "  return 1\n",
        "}\n",
    );
    assert_parse(
        "returns_around_a_block_after_the_response",
        Entry::File,
        input,
        &[],
    );
}

#[test]
fn the_trees_of_returns_after_the_response() {
    let input = concat!(
        "expose function void save(string a, boolean b, List<string> l) {\n",
        "  after response {\n",
        "    for (string s of l) {\n",
        "      if (s == \"\") { return }\n",
        "      mail(s)\n",
        "    }\n",
        "    while (b) {\n",
        "      if (a == \"\") { return }\n",
        "      mail(a)\n",
        "    }\n",
        "    match (a) {\n",
        "      \"\" => { return null }\n",
        "      _ => mail(a)\n",
        "    }\n",
        "  }\n",
        "  after response {\n",
        "    if (b) { return }\n",
        "    mail(a)\n",
        "  }\n",
        "  after response { return f(1) }\n",
        "  return\n",
        "}\n",
        "component Card(boolean b) {\n",
        "  after response { return }\n",
        "  if (b) { return <p>a</p> }\n",
        "}\n",
        "number n = 1\n",
    );
    let error = |nth: usize, fix: Arg| no_return(at(input, "return", nth).start, fix);
    let of_the_body = at(input, "return <p>", 0).start;
    let checked = assert_parse(
        "returns_after_the_response",
        Entry::File,
        input,
        &[
            error(0, NoteId::LeaveTheLoop.with(["break"])),
            error(1, NoteId::LeaveTheLoop.with(["break"])),
            error(2, NoteId::RemoveIt.with(["return"])),
            error(
                3,
                NoteId::PutTheLinesBelowInAnElse.with(["Remove `return`"]),
            ),
            error(4, NoteId::RemoveIt.with(["return"])),
            error(6, NoteId::RemoveIt.with(["return"])),
            diag(
                S180 {
                    whose: NoteId::AComponent,
                    fix: NoteId::RemoveIt.with(["return"]),
                },
                of_the_body..of_the_body + "return".len(),
                "return",
            )
            .safe(""),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
