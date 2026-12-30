//! A function that may be `null`, like `((number) => void)? save`, is called after a test for `null`, wherever it's kept:
//! "Only a name or a field path narrows, like `nickname` or `d.conflict`" (Language specification → Expressions → is,
//! rule 5), and a test counts for as long as the value can't have changed (How long a narrowing lasts, rules 1 to 3).

use laros_diagnostics::messages::{T010, T015, T016, T017};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// A row is a whole function `go`.
const FILE: InProject<'static> = InProject {
    path: "lib/saving.lr",
    item: "go",
    before: "\
import { Hook } from \"~/bindings/hooks.ts\"
record Row { ((number) => void)? save; ((number) => string)? label; ((number) => void)? drop; string? name }
record Page { Row first; Row? last }
Row empty = Row { save: null, label: null, drop: null, name: null }
((number) => void)? hook = null
function void each(((number) => void) what) { what(1) }",
    after: "",
    beside: &[(
        "bindings/hooks.ts",
        "\
export interface Hook {
  save?: (n: number) => void;
  drop: ((n: number) => string) | null;
}
",
    )],
    without_a_type: &[],
};

/// A row is what the component `Card` shows.
const CARD: InProject<'static> = InProject {
    path: "components/card.component.lr",
    item: "Card",
    before: "\
record Row { ((number) => void)? save; ((number) => string)? label }

component Card(Row r, ((number) => void)? save) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn may_be_null() -> Says {
    let found = "((number) => void)?";
    T010::MaybeNull { found }.into()
}

/// A lambda or a handler may run once the value has changed.
fn may_have_changed(name: &'static str) -> Says {
    T016::NarrowingEndedByHandler { name }.into()
}

#[test]
fn a_function_in_a_field_is_called_after_a_test_for_null() {
    FILE.assert_types(&[
        (
            "function void go(Row r) { if (r.save != null) { r.save(3) } }",
            &[
                "r: Row",
                "r.save: ((number) => void)?",
                "null: ((number) => void)?",
                "r.save != null: boolean",
                "r: Row",
                "3: number",
                "r.save(3): void",
            ],
        ),
        // Used as a value.
        (
            "function string go(Row r) { return if (r.label != null) r.label(3) else \"\" }",
            &[
                "r: Row",
                "r.label: ((number) => string)?",
                "null: ((number) => string)?",
                "r.label != null: boolean",
                "r: Row",
                "3: number",
                "r.label(3): string",
                "\"\": string",
                "if (r.label != null) r.label(3) else \"\": string",
            ],
        ),
    ]);
    FILE.assert_right(&[
        "function void go(Row r) {\n  if (r.save == null) { return }\n  r.save(3)\n}",
        "function void go(Page p) { if (p.first.save != null) { p.first.save(3) } }",
        "function void go(Page p) { if (p.last != null && p.last.save != null) { p.last.save(3) } }",
        "function void go(List<Row> all) { for (Row r of all) { if (r.save != null) { r.save(3) } } }",
        // Given to another function, and one that's a parameter itself.
        "function void go(Row r) { if (r.save != null) { each(r.save) } }",
        "function void go(((number) => void)? save) { if (save != null) { save(3) } }",
    ]);
}

/// "A value that never changes stays narrowed to the end of the code the test covers, lambdas written there included."
#[test]
fn a_test_of_a_parameter_or_a_constant_counts_in_a_lambda_too() {
    FILE.assert_right(&[
        "function void go() { if (hook != null) { hook(3) } }",
        "function void go() { if (empty.save != null) { empty.save(3) } }",
        "function void go(Row r) { if (r.save != null) { each((number n) => r.save(n)) } }",
        "function void go() { if (hook != null) { each((number n) => hook(n)) } }",
    ]);
}

#[test]
fn a_function_that_was_not_tested_may_be_null() {
    FILE.assert_mistakes(vec![
        (
            "function void go(Row r) { «r.save»(3) }",
            may_be_null(),
            "function void go(Row r) { if (r.save != null) { r.save(3) } }",
        ),
        (
            "function void go(((number) => void)? save) { «save»(3) }",
            may_be_null(),
            "function void go(((number) => void)? save) { if (save != null) { save(3) } }",
        ),
        (
            "function void go() { «hook»(3) }",
            may_be_null(),
            "function void go() { if (hook != null) { hook(3) } }",
        ),
        // Another field was tested, or the field of another value.
        (
            "function void go(Row r) { if (r.drop != null) { «r.save»(3) } }",
            may_be_null(),
            "function void go(Row r) { if (r.drop != null) { r.drop(3) } }",
        ),
        (
            "function void go(Row r, Row q) { if (q.save != null) { «r.save»(3) } }",
            may_be_null(),
            "function void go(Row r, Row q) { if (q.save != null) { q.save(3) } }",
        ),
        // The other side of the test, and behind it.
        (
            "function void go(Row r) { if (r.save == null) { «r.save»(3) } }",
            may_be_null(),
            "function void go(Row r) { if (r.save == null) { log.info(\"none\") } else { r.save(3) } }",
        ),
        (
            "function void go(Row r) {\n  if (r.save != null) { log.info(\"one\") }\n  «r.save»(3)\n}",
            may_be_null(),
            "function void go(Row r) {\n  if (r.save == null) { return }\n  r.save(3)\n}",
        ),
    ]);
}

/// "A `mut` variable of the current function stays narrowed until the function assigns it again", and "assigning a part
/// ends only the narrowing of that part, and of what's below it".
#[test]
fn a_test_of_a_mut_counts_until_the_field_is_assigned() {
    let another_field = "\
function void go() {
  mut Row r = empty
  if (r.save != null) {
    r.name = null
    r.save(3)
  }
}";
    let the_field = another_field
        .replace("r.name = null", "r.save = null")
        .replace("r.save(3)", "«r.save»(3)");
    let all_of_it = another_field
        .replace("r.name = null", "r = empty")
        .replace("r.save(3)", "«r.save»(3)");
    // It may be assigned before the lambda runs, and before the loop's next round.
    let in_a_lambda = "\
function void go() {
  mut Row r = empty
  if (r.save != null) { each((number n) => «r.save»(n)) }
}";
    let in_a_loop = "\
function void go(List<number> all) {
  mut Row r = empty
  if (r.save != null) {
    for (number n of all) {
      «r.save»(n)
      r = empty
    }
  }
}";
    let name = "r.save";
    FILE.assert_mistakes(vec![
        (&the_field, may_be_null(), another_field),
        (&all_of_it, may_be_null(), another_field),
        (
            in_a_lambda,
            may_have_changed(name),
            "function void go(Row r) {\n  if (r.save != null) { each((number n) => r.save(n)) }\n}",
        ),
        (
            in_a_loop,
            T016::NarrowingEndedByLoop { name }.into(),
            &in_a_loop
                .replace(['«', '»'], "")
                .replace("r = empty\n    }", "r.name = null\n    }"),
        ),
    ]);
}

/// A prop "is narrowed only in markup and in initializers, which run again when the value changes".
#[test]
fn a_test_of_a_prop_counts_in_markup_and_not_in_a_handler() {
    CARD.assert_right(&[
        "if (r.label != null) { <b>@{r.label(3)}</b> }",
        "<b title=@{if (r.label != null) r.label(3) else \"\"}>a</b>",
    ]);
    let copied = |of: &str| {
        format!(
            "<button on:click=@{{() => {{\n  ((number) => void)? now = {of}\n  if (now != null) {{ now(3) }}\n}}}}>a</button>"
        )
    };
    CARD.assert_mistakes(vec![
        (
            "if (r.save != null) { <button on:click=@{() => «r.save»(3)}>a</button> }",
            may_have_changed("r.save"),
            &copied("r.save"),
        ),
        (
            "<button on:click=@{() => { if (r.save != null) { «r.save»(3) } }}>a</button>",
            may_have_changed("r.save"),
            &copied("r.save"),
        ),
        (
            "if (save != null) { <button on:click=@{() => «save»(3)}>a</button> }",
            may_have_changed("save"),
            &copied("save"),
        ),
        (
            "<button on:click=@{() => { if (save != null) { «save»(3) } }}>a</button>",
            may_have_changed("save"),
            &copied("save"),
        ),
    ]);
}

#[test]
fn after_the_test_a_call_is_checked_like_any_other() {
    let count = T015::WrongArgCount {
        callee: "save",
        expected: "1 argument",
        found: 0,
    };
    let right = "function void go(Row r) { if (r.save != null) { r.save(3) } }";
    FILE.assert_mistakes(vec![
        (
            "function void go(Row r) { if (r.save != null) { r.save(«\"3\"») } }",
            does_not_fit("string", "number").into(),
            right,
        ),
        (
            "function void go(Row r) { if (r.save != null) { «r.save()» } }",
            count.into(),
            right,
        ),
        // A binding file's function may throw.
        (
            "function Result<void, JsError> go(Hook h) {\n  if (h.save != null) { «h.save(3)» }\n  return Ok()\n}",
            T017::DroppedResult {}.into(),
            "function Result<void, JsError> go(Hook h) {\n  if (h.save != null) { h.save(3)? }\n  return Ok()\n}",
        ),
        (
            "function Result<string, JsError> go(Hook h) { return «h.drop»(3) }",
            T010::MaybeNull {
                found: "((number) => string)?",
            }
            .into(),
            "function Result<string, JsError> go(Hook h) { return if (h.drop != null) h.drop(3) else Ok(\"\") }",
        ),
    ]);
}
