//! What an action and a form are given to run later: the task, "the function an action or a form
//! runs", named or written there (Language specification → Expressions → Calls, rule 7), the
//! `onDone:`, the `by:`, and the change of a form's `.optimistic`, which "each submit applies"
//! (API reference → 10.6 Showing a change before the server confirms). When they run, every value
//! of the body is set, so they may reach one declared below (Declarations → Components, pages and
//! layouts → The body, rule 4). Everything else in the call is worked out where it's written, a
//! form's `start:` too: "made from what the page has when it starts" (11.1 Forms).

use laros_hir::{Body, BodyResolution};

use crate::resolve::initializer_call_order::reads_below;
use crate::resolve::tasks_named_by_their_function::component;
use crate::resolve::{full, uses};

/// A component whose function `f` reaches `below`, a value declared below `row`, through `g`.
fn reaching(row: &str) -> (Body, BodyResolution) {
    component(&format!(
        concat!(
            "component C(Async<List<Draft>> todos) {{\n",
            "  function number f() {{ return g() }}\n",
            "  {}\n",
            "  number below = 1\n",
            "  function number g() {{ return below }}\n",
            "}}\n",
        ),
        row
    ))
}

#[test]
fn what_an_action_or_a_form_runs_later_may_reach_a_value_declared_below() {
    for row in [
        "Action<void, number> a = action(f)",
        "Action<void, number> a = action((f))",
        "Action<void, number> a = action(() => f())",
        "Action<void, number> a = action(f: f)",
        "Action<void, number> a = action(label: \"A\", f: () => f())",
        "Form<Draft, number> a = formFor(f)",
        "Form<Draft, number> a = formFor(() => f())",
        "Action<Draft, void> a = action(save, onDone: f)",
        "Action<Draft, void> a = action(save, onDone: () => f())",
        "Action<Draft, void> a = action(save, onDone: () => { f() })",
        "Form<Draft, void> a = formFor(save, onDone: f)",
        "Form<Draft, void> a = formFor(save, onDone: () => f())",
        "Action<Draft, void> a = action(save, by: f)",
        "Action<Draft, void> a = action(save, by: (Draft d) => f())",
        "Action<void, number> a = action(() => f(), by: () => f(), label: \"A\", onDone: () => f())",
        // Calling `make` makes the action, and still runs nothing of it.
        "function Action<void, number> make() { return action(() => f(), onDone: () => f()) }\n  Action<void, number> a = make()",
    ] {
        let (_, res) = reaching(row);
        assert_eq!(full(&res), [], "{row}");
    }
}

/// "On a form, chained where it's declared: … so each submit applies the change made from that
/// submit's input."
#[test]
fn a_forms_change_shown_before_its_answer_may_reach_a_value_declared_below() {
    for chained in [
        ".optimistic(todos, (Draft d) => f())",
        ".optimistic(todos, (Draft d) => { return Optimistic.update(later, where: () => f()) })",
        ".optimistic(todos, f)",
        ".optimistic(todos, change: (Draft d) => f())",
        ".optimistic(value: todos, change: (Draft d) => f())",
        ".optimistic(change: (Draft d) => f(), value: todos)",
        "\n    .optimistic(todos, (Draft d) => f())\n    .optimistic(todos, (Draft d) => f())",
    ] {
        for form in ["formFor(save)", "formFor((Draft d) => f(), onDone: f)"] {
            let (_, res) = reaching(&format!("Form<Draft, void> a = {form}{chained}"));
            assert_eq!(full(&res), [], "{form}{chained}");
        }
    }
}

/// One that a task reaches is the action itself, whose value is set by then as well.
#[test]
fn what_an_action_runs_later_may_reach_the_action_itself() {
    for row in [
        "Action<void, number> a = action(f)",
        "Form<Draft, number> a = formFor(f)",
        "Action<Draft, void> a = action(save, onDone: () => f())",
        "Action<Draft, void> a = action(save, by: (Draft d) => f())",
    ] {
        let (_, res) = component(&format!(
            concat!(
                "component C() {{\n",
                "  function number f() {{ return g() }}\n",
                "  {}\n",
                "  function number g() {{ log.info(a.status); return 1 }}\n",
                "}}\n",
            ),
            row
        ));
        assert_eq!(full(&res), [], "{row}");
    }
}

/// Asserts that `row`, which sets `value`, has one error, at its `nth` use of `f`.
#[track_caller]
fn assert_reads_below(row: &str, value: &str, nth: usize) {
    let (body, res) = reaching(row);
    let at = uses(&body, "f")[nth];
    let error = reads_below(at, value, "f, which calls g", "below");
    assert_eq!(full(&res), [error], "{row}");
}

/// What a form starts with is worked out when the form is made, and so is every argument that
/// calls the function where it stands.
#[test]
fn what_an_action_or_a_form_is_given_beside_its_task_runs_during_setup() {
    for (made, nth) in [
        ("formFor(save, start: f)", 0),
        ("formFor(save, start: () => f())", 0),
        ("formFor(save, start: () => { title: \"@{f()}\" })", 0),
        ("formFor(save, start: f())", 0),
        ("formFor(save, start: { title: f() })", 0),
        // The task and the handler don't hide what stands beside them.
        ("formFor((Draft d) => f(), start: () => f())", 1),
        ("formFor(save, onDone: () => f(), start: () => f())", 1),
        // Nor does the change, and the read it's given for is named as the form is made.
        (
            "formFor(save, start: () => f()).optimistic(todos, (Draft d) => f())",
            0,
        ),
        ("formFor(save).optimistic(f(), (Draft d) => later(1))", 0),
        ("formFor(save).optimistic(todos, f())", 0),
        ("formFor(save, afterSubmit: f())", 0),
        ("action(save, waiting: f())", 0),
        // The call gives the handler, and runs for that.
        ("action(save, onDone: f())", 0),
        ("action(save, onDone: later(f))", 0),
        ("action(save, by: f())", 0),
        ("action(f())", 0),
        ("action(later(f))", 0),
    ] {
        let ty = if made.starts_with("action") {
            "Action"
        } else {
            "Form"
        };
        assert_reads_below(&format!("{ty}<Draft, void> a = {made}"), "a", nth);
    }
}

/// Being called by an action's task changes nothing for what else calls the function.
#[test]
fn an_initializer_that_calls_a_function_an_action_calls_too_runs_it_then() {
    let action = "Action<void, number> a = action(() => f(), onDone: () => f())";
    for (row, nth) in [
        (format!("{action}\n  number b = f()"), 2),
        (format!("number b = f()\n  {action}"), 0),
        (format!("{action}\n  number b = later(f)"), 2),
        (format!("{action}\n  List<number> b = [1].map(f)"), 2),
        (
            format!("{action}\n  List<number> b = [1].map(() => f())"),
            2,
        ),
    ] {
        assert_reads_below(&row, "b", nth);
    }
}

/// What a prop does with a function is its own business, so it may run it straight away.
#[test]
fn a_prop_named_as_a_built_in_keeps_nothing_for_later() {
    for (prop, made) in [
        ("(() => number) => number action", "action(f)"),
        ("(() => number) => number action", "action(() => f())"),
        ("(() => number) => number formFor", "formFor(f)"),
        (
            "(number) => Draft formFor",
            "formFor(1).optimistic(1, () => f())",
        ),
    ] {
        let (body, res) = component(&format!(
            concat!(
                "component C({}) {{\n",
                "  function number f() {{ return g() }}\n",
                "  number a = {}\n",
                "  number below = 1\n",
                "  function number g() {{ return below }}\n",
                "}}\n",
            ),
            prop, made
        ));
        let at = uses(&body, "f")[0];
        assert_eq!(
            full(&res),
            [reads_below(at, "a", "f, which calls g", "below")],
            "{made}"
        );
    }
}
