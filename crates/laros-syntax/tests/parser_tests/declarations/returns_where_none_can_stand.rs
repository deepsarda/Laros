//! A `return` in the body of a component, a page or a layout, which "has no `return`": "its markup stands in it"
//! (Language specification → Declarations → Components, pages and layouts, rule 8), and one in an
//! `after response` block, which has none either (Statements → after response, on a server, rule 3).
//!
//! The agreed examples, with what their quick fixes write, are in `programs/mistakes/returns.txt`. Here is
//! which sentence a `return` gets where two are near each other, and what's read behind it. Correct ones are
//! in [`correct_returns_in_a_body_of_markup`](super::correct_returns_in_a_body_of_markup).

use laros_diagnostics::{Message, messages::S180};

use crate::around::assert_none;
use crate::markup::borrowed;
use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag};

/// The error of the `return` with the number `nth` in `input`.
fn refused(input: &str, nth: usize, message: impl Into<Message>) -> Diag {
    diag(message, at(input, "return", nth), "return")
}

/// Asserts that each body in the `§` of `file`, with one `return`, has the one error that `says` gives for
/// what stands beside it, with a quick fix or without one.
#[track_caller]
fn assert_says(file: &str, bodies: &[&str], has_fix: bool, says: impl Fn() -> Message) {
    let mut wrong = Vec::new();
    for body in bodies {
        let input = file.replace('§', body);
        let expected = refused(&input, 0, says()).with_its_edit(Entry::File, &input);
        let found = check(Entry::File, &input).diags;
        if expected.written().is_some() != has_fix {
            wrong.push(format!("{input}has a quick fix: {}", !has_fix));
        } else if found != [expected] {
            wrong.push(format!("{input}{found:#?}"));
        }
    }
    assert_none(&wrong, bodies.len());
}

const COMPONENT: &str = "\
component Card(boolean a, boolean b, List<string> l) {
  §
}
number n = 1
";

const AFTER_RESPONSE: &str = "\
function void save(boolean a, List<string> l) {
  after response {
    §
  }
}
number n = 1
";

/// Without the word, the same shows as before.
#[test]
fn a_return_with_nothing_below_it_that_shows_can_go() {
    assert_says(
        COMPONENT,
        &[
            "<p>x</p>\n  if (a) { <p>y</p> } else { return <p>z</p> }",
            // What stands below shows nothing.
            "if (a) { return <p>x</p> }\n  number c = 1",
            "if (a) { return <p>x</p> }\n  function void run() { g() }",
            "if (a) { return <p>x</p> }\n  effect { g() }",
            "if (a) { return <p>x</p> }\n  style { p { color: red } }",
            // The signs of a choice, in what the markup holds.
            "return <p title=\"a && b\">x</p>",
            "return <p>Are you sure ?</p>",
            "return (\n    <p hidden=@{a && b}>a ? b : c</p>\n  )",
            // A block gives its last value to the variable, and what stands below still shows.
            "string s = if (a) { return \"x\" } else { \"y\" }\n  <p>@{s}</p>",
        ],
        true,
        || S180::Last { kind: "component" }.into(),
    );
}

/// The word left the loop, and `laros fix` can't know if that was wanted.
#[test]
fn a_return_in_a_loop_has_no_quick_fix() {
    assert_says(
        COMPONENT,
        &[
            "for (string s of l; key s) {\n    if (a) { return <p>@{s}</p> }\n  }",
            "while (a) { return <p>x</p> }",
        ],
        false,
        || S180::Last { kind: "component" }.into(),
    );
}

/// Without the word, what stands below would show as well.
#[test]
fn a_return_above_something_that_shows_is_told_where_that_goes() {
    assert_says(
        COMPONENT,
        &[
            "if (a) { return <p>x</p> }\n  <p>y</p>",
            "if (a) { return <p>x</p> }\n  \"y\"",
            "if (a) { return <p>x</p> }\n  if (b) { <p>y</p> }",
            "if (a) { return <p>x</p> }\n  for (string s of l; key s) { <p>@{s}</p> }",
            "if (a) { return <p>x</p> }\n  number c = 1\n  <p>@{c}</p>",
            "if (a) {\n    if (b) { return <p>x</p> }\n  }\n  <p>y</p>",
            "if (a) {\n    if (b) { return <p>x</p> }\n    <p>y</p>\n  }",
            "match (a) {\n    true => { return <p>x</p> }\n    _ => <p>y</p>\n  }\n  <p>z</p>",
        ],
        false,
        || S180::Early { kind: "component" }.into(),
    );
}

#[test]
fn a_return_in_an_after_response_says_why_it_cant_give_back_or_leave() {
    let gives = || S180::AfterResponse {}.into();
    let gives_back = ["if (a) { g() } else { return g() }", "g()\n    return g()"];
    assert_says(AFTER_RESPONSE, &gives_back, true, gives);

    let leaves = || S180::AfterResponseEarly {}.into();
    let leaves_early = [
        "if (a) { return }\n    g()",
        "for (string s of l) {\n      if (s == \"\") { return }\n      g(s)\n    }",
    ];
    assert_says(AFTER_RESPONSE, &leaves_early, false, leaves);
}

/// The word stands in an error node, and what's behind it reads as it would without the word.
#[test]
fn the_trees_of_returns_where_none_can_stand() {
    let input = concat!(
        "component Card(boolean a, number b) {\n",
        "  if (a) return <p>x</p>\n",
        "  return (\n",
        "    <p>y</p>\n",
        "  );\n",
        "}\n",
        "page Home(boolean a, number b) {\n",
        "  string s = if (a) { return \"x\" } else {\n",
        "    \"y\"\n",
        "  }\n",
        "  string t = match (b) {\n",
        "    1 => return s\n",
        "    _ => \"z\"\n",
        "  }\n",
        "  if (b > 1) { return null }\n",
        "  return a ? <b>@{t}</b> : <i>@{s}</i>\n",
        "}\n",
        "function void save(boolean a) {\n",
        "  after response {\n",
        "    if (a) { return }\n",
        "    return g()\n",
        "  }\n",
        "}\n",
    );
    let error = |nth: usize, message: Message| {
        refused(input, nth, message).with_its_edit(Entry::File, input)
    };
    let checked = assert_parse(
        "returns_where_none_can_stand",
        Entry::File,
        input,
        &[
            error(0, S180::Early { kind: "component" }.into()),
            error(1, S180::Last { kind: "component" }.into()),
            error(2, S180::Last { kind: "page" }.into()),
            error(3, S180::Last { kind: "page" }.into()),
            error(4, S180::Nothing { kind: "page" }.into()),
            error(5, S180::Choice { kind: "page" }.into()),
            error(6, S180::AfterResponseEarly {}.into()),
            error(7, S180::AfterResponse {}.into()),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}

/// React's own form has two mistakes, and each has its error on its own line: "a bare `{` or `}` in text is an
/// error" (Language specification → Markup → Text, rule 1).
#[test]
fn returned_markup_with_a_test_in_bare_braces_has_an_error_for_each_mistake() {
    let input = "component A(boolean a) {\n  return (\n    <div>{a && <p>x</p>}</div>\n  )\n}\n";
    let braces = at(input, "{a && <p>x</p>}", 0);
    let last = refused(input, 0, S180::Last { kind: "component" });
    assert_errors(
        Entry::File,
        input,
        &[
            last.with_its_edit(Entry::File, input),
            borrowed("{… && …}", input, braces),
        ],
    );
}

/// The body's `}` ends what's returned, though its `(` is still open. So what stands in the next declaration
/// changes nothing about the error.
#[test]
fn a_return_whose_parenthesis_is_never_closed_ends_with_its_body() {
    let above = "component A() {\n  return (\n    <p>x</p>\n}\n";
    let last = refused(above, 0, S180::Last { kind: "component" });
    let alone = check(Entry::File, above).diags;
    assert_eq!(alone[0].clone().without_its_edit(), last);
    for below in [
        "component B(boolean b) {\n  b && <p>y</p>\n}\n",
        "Markup m = b && <p>y</p>\n",
    ] {
        assert_eq!(check(Entry::File, below).diags, []);
        let input = format!("{above}{below}");
        assert_eq!(check(Entry::File, &input).diags, alone, "{input}");
    }
}
