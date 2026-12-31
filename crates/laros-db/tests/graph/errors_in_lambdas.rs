//! What a lambda does that a function of the library calls right away, like that of `names.forEach(…)`, happens where the
//! call stands: "every call is checked against the context it's made from" (Language specification → Effects and contexts
//! → Functions that take their caller's context). The error stands at the line in the lambda.

use crate::errors_through_functions::check;

const SHOWN: &str = "ui/it.component.lr";

/// A component that counts names in the code `inside`.
fn counts(inside: &str) -> String {
    format!(
        "\
component It(List<string> names) {{
  mut number count = 0
  function void note(string name) {{ count += name.length }}
  function void many() {{
    names.forEach((string n) => {{ count += 1 }})
  }}
{inside}
  <p>@{{count}}</p>
}}
"
    )
}

#[track_caller]
fn check_inside(inside: &str, wanted: &str) {
    check(&[(SHOWN, &counts(inside))], wanted);
}

#[test]
fn a_lambda_in_an_effect_can_not_change_state() {
    check_inside(
        "  effect { names.forEach((string n) => { count += 1 }) }",
        "E001 ui/it.component.lr:7 An `effect` can't change state, but this one assigns `count`\n",
    );
}

/// The function is handed over by its name, so the error is there, and the way goes on into it.
#[test]
fn a_function_that_is_handed_over_by_its_name_counts_like_a_lambda() {
    check_inside(
        "  effect { names.forEach(note) }",
        "\
E001 ui/it.component.lr:7 An `effect` can't change state, but this one calls `note`, which assigns `count`
  count += name.length in `note` ui/it.component.lr:3
  note in `It` ui/it.component.lr:7
",
    );
}

/// The way goes from the call straight to the line in the lambda, which is in `many`.
#[test]
fn a_function_around_the_lambda_stands_in_the_way_and_the_for_each_does_not() {
    check_inside(
        "  effect { many() }",
        "\
E001 ui/it.component.lr:7 An `effect` can't change state, but this one calls `many`, which assigns `count`
  count += 1 in `many` ui/it.component.lr:5
  many() in `It` ui/it.component.lr:7
",
    );
}

/// "A handler may do both", and so may what it calls right away.
#[test]
fn in_a_handler_the_same_lambdas_have_no_error() {
    for handler in [
        "() => names.forEach((string n) => { count += 1 })",
        "() => names.forEach(note)",
        "() => many()",
        "many",
    ] {
        check_inside(
            &format!("  <button on:click=@{{{handler}}}>Go</button>"),
            "",
        );
    }
}

/// `names.map(…)` calls its lambda while the value is worked out.
#[test]
fn the_error_names_the_code_around_the_lambda() {
    check_inside(
        "  derived List<number> all = names.map((string n) => { count += 1; return n.length })\n  <p>@{all.length}</p>",
        "E001 ui/it.component.lr:7 A `derived` can't change state, but this one assigns `count`\n",
    );
}

/// The function around the `map` promises only to read, and "`rows.map((Row r) => save(r)?)`" saves one after the other.
#[test]
fn a_function_that_only_reads_can_not_save_in_a_lambda() {
    let with = |mark: &str, wanted: &str| {
        let text = format!(
            "\
@writes() function void save(string name) {{ return }}
@reads() function List<string> all() {{ return [] }}
{mark}
function number many() {{
  List<string> names = all()?
  names.map((string n) => save(n)?)?
  return names.length
}}
"
        );
        check(&[("db/rows.lr", &text)], wanted);
    };
    with(
        "@reads()",
        "E006 db/rows.lr:6 `many` is marked `@reads`, but it calls `save`, which changes data\n",
    );
    with("@writes()", "");
}

/// "Every write is an error" in a timer's block, unless somebody did something to start it.
#[test]
fn a_timer_can_not_save_in_a_lambda() {
    let shown = "\
import { save } from \"~/lib/save.server\"
component It(List<string> names) {
  every(1m) { names.forEach((string n) => save(n)) }
  <p>@{names.length}</p>
}
";
    check(
        &[
            (
                "db/names.lr",
                "@writes() function void add(string name) { return }\n",
            ),
            (
                "lib/save.server.lr",
                "@public expose function void save(string name) { db.names.add(name)? }\n",
            ),
            (SHOWN, shown),
        ],
        "E002 ui/it.component.lr:3 A timer can't change data by itself, but this one calls `save`, which is a server function\n",
    );
}

/// The function of an action runs later, in a context of its own.
#[test]
fn the_function_of_an_action_can_not_change_state() {
    check_inside(
        "\
  Action<string, void> add = action((string n) => { count += 1 })
  <button on:click=@{() => add.run(\"a\")}>Go</button>",
        "E001 ui/it.component.lr:7 The function of an action can't change state, but this one assigns `count`\n",
    );
}
