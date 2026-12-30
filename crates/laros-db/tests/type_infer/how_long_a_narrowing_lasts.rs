//! What a test for `null` still says after a branch with an assignment in it: the branch goes on or returns, or the
//! assignment stands in code that runs later.

use laros_db::{ItemId, body, file_diagnostics};
use laros_diagnostics::messages::{T010, T016};
use laros_hir::{Expr, ExprId, Stmt};
use laros_types::print_ty;

use crate::rows_in_a_project::InProject;
use crate::{RenderedDiag, fp, infer_named, item_key, make_db, render_diags};

/// The body of a declaration, inside `if (s != null) { … }`. What stands below the row reads `s` once more.
struct Tested {
    path: &'static str,
    item: &'static str,
    before: &'static str,
    after: &'static str,
}

const IN_A_FUNCTION: Tested = Tested {
    path: "lib/a.lr",
    item: "show",
    before: "union Mode = Dark | Light
function number show(string? first, boolean b, boolean c, List<number> xs, Mode mode) {
  mut string? s = first
  if (s != null) {
    ",
    after: "
    log.info(\"after\", s: s)
  }
  return 0
}
",
};

const IN_A_COMPONENT: Tested = Tested {
    path: "components/editor.component.lr",
    item: "Editor",
    before: "union Mode = Dark | Light
component Editor(boolean open, boolean late, Mode mode) {
  mut string? s = null
  if (s != null) {
    ",
    after: "
    <p>@{s}</p>
  }
}
",
};

impl Tested {
    fn source(&self, row: &str) -> String {
        format!("{}{row}{}", self.before, self.after)
    }

    /// The type of `s` at each place that reads it, in the order written and without the test above the row, and the
    /// errors of the declaration.
    fn reads_of_s(&self, row: &str) -> (Vec<Box<str>>, Vec<RenderedDiag>) {
        let source = self.source(row);
        let db = make_db(&[(self.path, &source)]);
        let body = body(&db, ItemId::new(&db, item_key(&db, self.path, self.item)));
        let result = infer_named(&db, self.path, self.item);
        let file = db.laros_file(&fp(self.path)).expect("a Laros file");
        let mut others = file_diagnostics(&db, file).to_vec();
        others.retain(|error| !result.diagnostics.contains(error));
        assert_eq!(others, vec![], "{row}");

        let assigned: Vec<ExprId> = body
            .stmts
            .iter()
            .filter_map(|(_, stmt)| {
                if let Stmt::Assign { target, .. } = stmt {
                    Some(*target)
                } else {
                    None
                }
            })
            .collect();
        let mut reads: Vec<Box<str>> = body
            .exprs
            .iter()
            .filter(|(id, _)| !assigned.contains(id))
            .filter(|(_, expr)| {
                matches!(expr, Expr::Path(path) if path.segments.len() == 1 && path.segments[0].as_str() == "s")
            })
            .map(|(id, _)| print_ty(result.block.expr_ty.get(id).expect("a type for `s`")))
            .collect();
        assert_eq!(reads.remove(0).as_ref(), "string?", "the test: {row}");
        (reads, render_diags(&db, &result.diagnostics))
    }

    /// Checks correct programs: each row with the type of `s` at each place that reads it, the one below it included.
    fn assert_rows(&self, rows: &[(&str, &[&str])]) {
        let mut wrong = String::new();
        for (row, types) in rows {
            let (reads, errors) = self.reads_of_s(row);
            if !errors.is_empty() || !reads.iter().map(AsRef::as_ref).eq(types.iter().copied()) {
                wrong +=
                    &format!("{row}\n  has {reads:?}, not {types:?}, and the errors {errors:?}\n");
            }
        }
        assert!(wrong.is_empty(), "{wrong}");
    }
}

/// "Until the function assigns it again": the value is worked out before that.
#[test]
fn an_assigned_value_still_has_what_the_test_said() {
    IN_A_FUNCTION.assert_rows(&[
        ("s = s.trim()", &["string", "string?"]),
        (
            "s = if (b) \"@{s}!\" else s",
            &["string", "string", "string?"],
        ),
    ]);
}

const SUM: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "sum",
    before: "function number sum(List<number> all) {\n  mut number? total = all.first",
    after: "  return total ?? 0\n}\n",
    beside: &[],
    without_a_type: &[],
};

/// `total += 1` reads `total` before it assigns it.
#[test]
fn an_updating_assignment_reads_what_the_test_said() {
    SUM.assert_types(&[(
        "  if (total != null) { total += 1 }",
        &[
            "all: List<number>",
            "all.first: number?",
            "total: number?",
            "null: number?",
            "total != null: boolean",
            "total: number?",
            "1: number",
            // Behind it, its declared type again.
            "total: number?",
            "0: number",
            "total ?? 0: number",
        ],
    )]);
    SUM.assert_mistakes(vec![(
        "  «total» += 1",
        T010::MaybeNull { found: "number?" }.into(),
        "  if (total != null) { total += 1 }",
    )]);
}

#[test]
fn an_assignment_in_a_branch_that_goes_on_ends_a_narrowing() {
    IN_A_FUNCTION.assert_rows(&[
        ("if (b) { s = null }", &["string?"]),
        // Its declared type again, whatever it's given.
        ("if (b) { s = \"a\" }", &["string?"]),
        ("if (b) { log.info(\"b\") } else { s = null }", &["string?"]),
        ("if (b) { log.info(\"b\") } else if (c) { s = null }", &["string?"]),
        ("if (b) { return 1 } else if (c) { s = null } else { return 2 }", &["string?"]),
        ("match (mode) {\n  Dark => { s = null }\n  Light => { log.info(\"light\") }\n}", &["string?"]),
        ("match (mode) {\n  Dark => { return 1 }\n  Light => { s = null }\n}", &["string?"]),
        // Used as a value.
        ("number n = if (b) {\n  s = null\n  1\n} else { 2 }\nlog.info(\"n\", n: n)", &["string?"]),
        ("number n = if (b) { 1 } else if (c) {\n  s = null\n  2\n} else { 3 }\nlog.info(\"n\", n: n)", &["string?"]),
        ("number n = match (mode) {\n  Dark => 1\n  Light => {\n    s = null\n    2\n  }\n}\nlog.info(\"n\", n: n)", &["string?"]),
        // The other branches still have what the test said.
        (
            "if (b) {\n  s = null\n  log.info(\"b\", s: s)\n} else if (c) { log.info(\"c\", s: s) } else { log.info(\"no\", s: s) }",
            &["string?", "string", "string", "string?"],
        ),
        (
            "match (mode) {\n  Dark => {\n    s = null\n    log.info(\"dark\", s: s)\n  }\n  Light => { log.info(\"light\", s: s) }\n}",
            &["string?", "string", "string?"],
        ),
    ]);
}

#[test]
fn an_assignment_in_a_branch_of_a_branch_ends_a_narrowing_after_both() {
    IN_A_FUNCTION.assert_rows(&[
        (
            "if (b) {\n  if (c) { s = null }\n  log.info(\"b\", s: s)\n}",
            &["string?", "string?"],
        ),
        ("if (b) { log.info(\"b\") } else { if (c) { s = null } }", &["string?"]),
        ("if (b) { match (mode) {\n  Dark => { s = null }\n  Light => { return 1 }\n} }", &["string?"]),
        ("match (mode) {\n  Dark => if (b) { s = null }\n  Light => { log.info(\"light\") }\n}", &["string?"]),
        ("if (b) {\n  number n = if (c) {\n    s = null\n    1\n  } else { 2 }\n  log.info(\"n\", n: n)\n}", &["string?"]),
        ("number n = if (b) {\n  if (c) { s = null }\n  1\n} else { 2 }\nlog.info(\"n\", n: n)", &["string?"]),
        ("number n = match (mode) {\n  Dark => {\n    if (c) { s = null }\n    1\n  }\n  Light => 2\n}\nlog.info(\"n\", n: n)", &["string?"]),
        // A loop in the branch. What leaves only the loop still gets to the code after the branch.
        ("if (b) { for (number x of xs) { s = null } }", &["string?"]),
        ("if (b) { for (number x of xs) { if (c) {\n  s = null\n  break\n} } }", &["string?"]),
        ("if (b) { for (number x of xs) { if (c) {\n  s = null\n  continue\n} } }", &["string?"]),
    ]);
}

#[test]
fn an_assignment_in_a_branch_that_returns_ends_no_narrowing_after_it() {
    IN_A_FUNCTION.assert_rows(&[
        ("if (b) {\n  s = null\n  return 1\n}", &["string"]),
        ("if (b) { log.info(\"b\") } else {\n  s = null\n  return 1\n}", &["string"]),
        ("match (mode) {\n  Dark => {\n    s = null\n    return 1\n  }\n  Light => { log.info(\"light\") }\n}", &["string"]),
        ("number n = if (b) {\n  s = null\n  return 1\n} else { 2 }\nlog.info(\"n\", n: n)", &["string"]),
        ("number n = match (mode) {\n  Dark => {\n    s = null\n    return 1\n  }\n  Light => 2\n}\nlog.info(\"n\", n: n)", &["string"]),
        // Only below the assignment, inside the branch.
        (
            "if (b) {\n  log.info(\"above\", s: s)\n  s = null\n  log.info(\"below\", s: s)\n  return 1\n}",
            &["string", "string?", "string"],
        ),
    ]);
}

#[test]
fn an_assignment_in_a_branch_that_returns_ends_no_narrowing_after_the_branch_around_it() {
    IN_A_FUNCTION.assert_rows(&[
        ("if (b) { log.info(\"b\") } else if (c) {\n  s = null\n  return 1\n}", &["string"]),
        (
            "if (b) {\n  if (c) {\n    s = null\n    return 1\n  }\n  log.info(\"b\", s: s)\n}",
            &["string", "string"],
        ),
        (
            "if (b) { match (mode) {\n  Dark => {\n    s = null\n    return 1\n  }\n  Light => { log.info(\"light\", s: s) }\n} }",
            &["string", "string"],
        ),
    ]);
}

#[test]
fn an_assignment_in_a_branch_that_panics_ends_no_narrowing_after_it() {
    IN_A_FUNCTION.assert_rows(&[("if (b) {\n  s = null\n  panic(\"no\")\n}", &["string"])]);
}

/// A round starts behind the one before it, so what a loop assigns further down counts at its top too.
#[test]
fn an_assignment_in_a_loop_ends_a_narrowing_in_the_whole_loop_and_after_it() {
    IN_A_FUNCTION.assert_rows(&[
        ("for (number x of xs) {\n  log.info(\"in\", s: s)\n  s = null\n}", &["string?", "string?"]),
        ("while (b) {\n  log.info(\"in\", s: s)\n  s = null\n}", &["string?", "string?"]),
        ("for (number x of xs) {\n  log.info(\"in\", s: s)\n  if (b) { s = null }\n}", &["string?", "string?"]),
        (
            "for (number x of xs) {\n  log.info(\"in\", s: s)\n  match (mode) {\n    Dark => { s = null }\n    Light => {}\n  }\n}",
            &["string?", "string?"],
        ),
        (
            "for (number x of xs) {\n  log.info(\"in\", s: s)\n  number n = if (b) {\n    s = null\n    1\n  } else { 2 }\n  log.info(\"n\", n: n)\n}",
            &["string?", "string?"],
        ),
        ("while (b) {\n  log.info(\"in\", s: s)\n  for (number x of xs) { s = null }\n}", &["string?", "string?"]),
        // Nothing in these assigns `s`.
        ("for (number x of xs) { log.info(\"in\", s: s) }", &["string", "string"]),
        ("while (s.length > 0 && b) { log.info(\"in\", s: s) }", &["string", "string", "string"]),
    ]);
}

/// The list of a `for` is read once, before the first round, so nothing in the loop has run by then.
#[test]
fn an_assignment_in_a_for_ends_no_narrowing_in_the_list_of_its_header() {
    IN_A_FUNCTION.assert_rows(&[
        (
            "for (string letter of s.characters) { s = null }",
            &["string", "string?"],
        ),
        (
            "for (string letter of s.characters) {\n  log.info(\"in\", s: s)\n  s = null\n}",
            &["string", "string?", "string?"],
        ),
    ]);
    // A loop around it goes through its header again.
    let row = "while (b) {\n  for (string letter of s.characters) { s = null }\n}";
    let (reads, errors) = IN_A_FUNCTION.reads_of_s(row);
    assert_eq!(reads, vec!["string?".into(), "string?".into()]);
    let source = IN_A_FUNCTION.source(row);
    let ended = T016::NarrowingEndedByLoop { name: "s" };
    let path = IN_A_FUNCTION.path;
    assert_eq!(
        errors,
        [RenderedDiag::expected(
            ended,
            path,
            &source,
            "s.characters",
            0
        )]
    );
}

/// A `while` reads its condition again before each round, so that belongs to the loop too.
#[test]
fn an_assignment_in_the_condition_of_a_while_ends_a_narrowing_from_its_start() {
    let row = "while (s.length > 0 && (if (b) {\n  s = null\n  true\n} else { false })) { log.info(\"in\") }";
    let (reads, errors) = IN_A_FUNCTION.reads_of_s(row);
    assert_eq!(reads, vec!["string?".into(), "string?".into()]);
    let source = IN_A_FUNCTION.source(row);
    let ended = T016::NarrowingEndedByLoop { name: "s" };
    assert_eq!(
        errors,
        vec![RenderedDiag::expected(
            ended,
            IN_A_FUNCTION.path,
            &source,
            "s.length",
            0
        )]
    );
}

/// A handler runs later, so it's no part of a round.
#[test]
fn an_assignment_in_a_handler_in_a_loop_ends_no_narrowing() {
    IN_A_COMPONENT.assert_rows(&[(
        "for (number x of [1, 2]; key x) {\n  <p>@{s}</p>\n  <button on:click=@{() => s = null}>Close</button>\n}",
        &["string", "string"],
    )]);
}

#[test]
fn an_assignment_in_a_handler_in_a_branch_ends_no_narrowing_after_it() {
    let button = "<button on:click=@{() => s = null}>Close</button>";
    let rows = [
        format!("if (open) {{ {button} }}"),
        format!("if (open) {{ <p>Open</p> }} else if (late) {{ {button} }}"),
        format!("match (mode) {{\n  Dark => {button}\n  Light => <p>Light</p>\n}}"),
        format!("<div>@if (open) {{ {button} }}</div>"),
        format!("<div>@match (mode) {{\n  Dark => {button}\n  Light => <p>Light</p>\n}}</div>"),
        "if (open) { <button on:click=@{() => {\n  after(3s) { s = null }\n}}>Close</button> }"
            .to_owned(),
        "if (open) { <button on:click=@{() => {\n  if (late) { s = null }\n}}>Close</button> }"
            .to_owned(),
    ];
    let rows: Vec<(&str, &[&str])> = rows
        .iter()
        .map(|row| (row.as_str(), &["string"][..]))
        .collect();
    IN_A_COMPONENT.assert_rows(&rows);
    // The handler itself runs later, so `s` can be `null` in it.
    IN_A_COMPONENT.assert_rows(&[(
        "if (open) { <button on:click=@{() => s = \"@{s ?? \"\"}!\"}>Louder</button> }",
        &["string?", "string"],
    )]);
}

/// Code that runs later can't assign a function's own `mut`. That's one mistake, so the code after it reads `s` as if the
/// assignment weren't there, and there's no error but the one at the assignment.
#[test]
fn an_assignment_that_a_function_does_not_allow_ends_no_narrowing() {
    for row in [
        "if (b) { xs.forEach((number x) => s = null) }",
        "if (b) {\n  function void clear() { s = null }\n  clear()\n}",
        "if (b) { Timer later = after(3s) { s = null } }",
        "if (b) { after response { s = null } }",
        "if (b) { log.info(\"b\") } else if (c) { xs.forEach((number x) => s = null) }",
        "match (mode) {\n  Dark => { xs.forEach((number x) => s = null) }\n  Light => { log.info(\"light\") }\n}",
        "number n = if (b) {\n  xs.forEach((number x) => s = null)\n  1\n} else { 2 }\nlog.info(\"n\", n: n)",
        "for (number y of xs) { xs.forEach((number x) => s = null) }",
        "for (number y of xs) { Timer later = after(3s) { s = null } }",
        "while (b) { after response { s = null } }",
    ] {
        let (reads, errors) = IN_A_FUNCTION.reads_of_s(row);
        assert_eq!(reads, vec!["string".into()], "{row}");
        let source = IN_A_FUNCTION.source(row);
        let place = u32::try_from(source.find("s = null").expect("the assignment")).expect("short");
        for error in errors {
            assert_eq!(error.range, Some(place..place + 1), "{row}: {error:?}");
        }
    }
}
