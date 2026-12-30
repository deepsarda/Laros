//! The options of `action(f, by:, label:, onDone:, waiting:)` and of `formFor(f, start:, afterSubmit:, label:, onDone:)`
//! (API reference → 10.1 and 11.1). What the two give is in `what_an_action_runs`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T012, T015};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

const IN_A_COMPONENT: InProject<'static> = InProject {
    path: "ui/todos.component.lr",
    item: "Todos",
    before: "\
import { Todo, NewTodo, AddError, addTodo, signOut, ask } from \"~/todos.server\"
component Todos(NewTodo begin, boolean isNew) {",
    after: "<p>a</p>\n}",
    beside: &[(
        "todos.server.lr",
        "\
record NewTodo { string id; string title; number stars = 1 }
record Todo { string id; string title }
union AddError = Full | Closed
@public
expose function Result<Todo, AddError> addTodo(NewTodo n) { return Ok(Todo { id: n.id, title: n.title }) }
@public
expose function void signOut() { log.info(\"signed out\") }
@public
expose function Stream<string> ask(string question) { send(\"Yes\") }
",
    )],
    // An exposed function is no value: these are the places that may name one without calling it. And `random` is a
    // module.
    without_a_type: &["addTodo", "signOut", "ask", "random"],
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn near_option(callee: &'static str, name: &'static str, near: &'static str) -> Says {
    T015::NearArgName { callee, name, near }.into()
}

fn near_field() -> Says {
    T015::NearField {
        record: "NewTodo",
        field: "titel",
        near: "title",
    }
    .into()
}

/// The row `option` of a form over `addTodo`, with all types in it before the form's own.
fn assert_a_form_takes(rows: &[(&str, &[&str])]) {
    for (option, types) in rows {
        let call = format!("formFor(addTodo, {option})");
        let row = format!("Form<NewTodo, Todo, AddError> form = {call}");
        let form = format!("{call}: Form<NewTodo, Todo, AddError>");
        IN_A_COMPONENT.assert_types(&[(&row, &[types, &[form.as_str()][..]].concat())]);
    }
}

/// "A value of the input's type, or braces with some of its fields, or a lambda that gives either."
#[test]
fn a_form_starts_as_its_input_or_with_some_of_its_fields_or_as_a_function_gives_it() {
    assert_a_form_takes(&[
        (
            "start: { id: \"x\" }",
            &["\"x\": string", "{ id: \"x\" }: NewTodo"],
        ),
        ("start: {}", &["{}: NewTodo"]),
        ("start: null", &["null: NewTodo?"]),
        ("start: begin", &["begin: NewTodo"]),
        (
            "start: () => { id: random.uuid(), title: \"\" }",
            &[
                "random.uuid(): string",
                "\"\": string",
                "{ id: random.uuid(), title: \"\" }: NewTodo",
                "() => { id: random.uuid(), title: \"\" }: () => NewTodo",
            ],
        ),
        (
            "start: () => begin",
            &["begin: NewTodo", "() => begin: () => NewTodo"],
        ),
        (
            "start: () => if (isNew) { id: \"x\" } else begin",
            &[
                "isNew: boolean",
                "\"x\": string",
                "{ id: \"x\" }: NewTodo",
                "begin: NewTodo",
                "if (isNew) { id: \"x\" } else begin: NewTodo",
                "() => if (isNew) { id: \"x\" } else begin: () => NewTodo",
            ],
        ),
    ]);
    IN_A_COMPONENT.assert_mended(vec![
        (
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: { «titel»: \"\" })",
            near_field(),
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: { title: \"\" })",
        ),
        (
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: () => { «titel»: \"\" })",
            near_field(),
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: () => { title: \"\" })",
        ),
    ]);
    IN_A_COMPONENT.assert_mistakes(vec![
        (
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: { title: «5» })",
            mismatch("number", "string"),
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: { stars: 5 })",
        ),
        (
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: «5»)",
            mismatch("number", "NewTodo?"),
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: begin)",
        ),
        (
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: () => «5»)",
            mismatch("number", "NewTodo"),
            "Form<NewTodo, Todo, AddError> form = formFor(addTodo, start: () => begin)",
        ),
    ]);
}

#[test]
fn a_form_stays_or_goes_back_to_its_start_after_a_submit() {
    assert_a_form_takes(&[
        ("afterSubmit: Reset", &["Reset: AfterSubmit"]),
        (
            "start: begin, afterSubmit: Keep, label: \"Adding a todo\"",
            &[
                "begin: NewTodo",
                "Keep: AfterSubmit",
                "\"Adding a todo\": string",
            ],
        ),
    ]);
    IN_A_COMPONENT.assert_mended(vec![(
        "Form<NewTodo, Todo, AddError> form = formFor(addTodo, «afterSubmt»: Reset)",
        near_option("formFor", "afterSubmt", "afterSubmit"),
        "Form<NewTodo, Todo, AddError> form = formFor(addTodo, afterSubmit: Reset)",
    )]);
}

/// "`KeepAll`: every run is sent, in order. `KeepLatest`: the new run replaces this action's runs of its `by:` group."
#[test]
fn an_action_groups_its_runs_and_says_which_of_those_that_wait_are_sent() {
    IN_A_COMPONENT.assert_types(&[(
        "Action<NewTodo, Todo, AddError> add = action(addTodo, by: (NewTodo n) => n.id, label: \"Adding\", waiting: KeepLatest)",
        &[
            "n: NewTodo",
            "n.id: string",
            "(NewTodo n) => n.id: (NewTodo) => string",
            "\"Adding\": string",
            "KeepLatest: WaitingRuns",
            "action(addTodo, by: (NewTodo n) => n.id, label: \"Adding\", waiting: KeepLatest): Action<NewTodo, Todo, AddError>",
        ],
    )]);
    let right = "Action<NewTodo, Todo, AddError> add = action(addTodo, waiting: KeepLatest)";
    IN_A_COMPONENT.assert_mended(vec![(
        "Action<NewTodo, Todo, AddError> add = action(addTodo, «waitng»: KeepLatest)",
        near_option("action", "waitng", "waiting"),
        right,
    )]);
    IN_A_COMPONENT.assert_mistakes(vec![
        (
            "Action<NewTodo, Todo, AddError> add = action(addTodo, «KeepLatest»)",
            T015::OptionByPosition {
                name: "by",
                callee: "action",
            }
            .into(),
            right,
        ),
        (
            "Action<NewTodo, Todo, AddError> add = action(addTodo, waiting: «KeepLast»)",
            T012::NotMemberNear {
                target: "KeepLast",
                found: "WaitingRuns",
                near: "KeepLatest",
            }
            .into(),
            right,
        ),
        (
            "Action<NewTodo, Todo, AddError> add = action(addTodo, waiting: «\"last\"»)",
            mismatch("string", "WaitingRuns"),
            right,
        ),
    ]);
}

/// "A handler that runs once a run succeeds, with what the run made"; "on an action whose runs stream,
/// `(List<C> chunks) => void`".
#[test]
fn what_runs_when_it_is_done_gets_what_the_run_made() {
    IN_A_COMPONENT.assert_types(&[
        (
            "mut string last = \"\"\nAction<NewTodo, Todo, AddError> add = action(addTodo, onDone: (Todo t) => last = t.id)",
            &[
                "\"\": string",
                "last: string",
                "t: Todo",
                "t.id: string",
                "(Todo t) => last = t.id: (Todo) => void",
                "action(addTodo, onDone: (Todo t) => last = t.id): Action<NewTodo, Todo, AddError>",
            ],
        ),
        (
            "mut string last = \"\"\nForm<NewTodo, Todo, AddError> form = formFor(addTodo, onDone: (Todo t) => last = t.id)",
            &[
                "\"\": string",
                "last: string",
                "t: Todo",
                "t.id: string",
                "(Todo t) => last = t.id: (Todo) => void",
                "formFor(addTodo, onDone: (Todo t) => last = t.id): Form<NewTodo, Todo, AddError>",
            ],
        ),
        // The run gives nothing, so there's nothing to take.
        (
            "Action<void, void> leave = action(signOut, onDone: () => navigate(\"/\"))",
            &[
                "\"/\": Link",
                "navigate(\"/\"): void",
                "() => navigate(\"/\"): () => void",
                "action(signOut, onDone: () => navigate(\"/\")): Action<void, void>",
            ],
        ),
        (
            "mut List<string> all = []\nAction<string, Stream<string>> asking = action(ask, onDone: (List<string> chunks) => all = chunks)",
            &[
                "[]: List<string>",
                "all: List<string>",
                "chunks: List<string>",
                "(List<string> chunks) => all = chunks: (List<string>) => void",
                "action(ask, onDone: (List<string> chunks) => all = chunks): Action<string, Stream<string>>",
            ],
        ),
    ]);
    IN_A_COMPONENT.assert_mistakes(vec![
        // What it was given, in place of what it made.
        (
            "mut string last = \"\"\nAction<NewTodo, Todo, AddError> add = action(addTodo, onDone: (NewTodo «x») => last = x.id)",
            T010::LambdaParam {
                name: "x",
                written: "NewTodo",
                given: "Todo",
            }
            .into(),
            "mut string last = \"\"\nAction<NewTodo, Todo, AddError> add = action(addTodo, onDone: (Todo x) => last = x.id)",
        ),
        (
            "mut string last = \"\"\nAction<void, void> leave = action(signOut, onDone: «(Todo t) => last = t.id»)",
            T010::LambdaParamCount {
                found: "1 argument",
                given: "no arguments",
            }
            .into(),
            "mut string last = \"\"\nAction<void, void> leave = action(signOut, onDone: () => last = \"\")",
        ),
    ]);
}

/// "A parameter with no default … may be passed by position, or by name", and named arguments stand "in any order"
/// (Expressions → Calls, rules 1 and 2). So the task may be `f:`, and it's the same task.
#[test]
fn the_task_may_be_passed_by_its_name() {
    IN_A_COMPONENT.assert_types(&[
        (
            "Action<NewTodo, Todo, AddError> add = action(label: \"Adding\", f: addTodo)",
            &[
                "\"Adding\": string",
                "action(label: \"Adding\", f: addTodo): Action<NewTodo, Todo, AddError>",
            ],
        ),
        (
            "Form<NewTodo, Todo, AddError> form = formFor(start: begin, f: addTodo)",
            &[
                "begin: NewTodo",
                "formFor(start: begin, f: addTodo): Form<NewTodo, Todo, AddError>",
            ],
        ),
        // A task waits for its calls, so this one gives no `Async`.
        (
            "Action<string, void> leave = action(by: (string id) => id, f: (string id) => signOut())",
            &[
                "id: string",
                "(string id) => id: (string) => string",
                "signOut(): void",
                "(string id) => signOut(): (string) => void",
                "action(by: (string id) => id, f: (string id) => signOut()): Action<string, void>",
            ],
        ),
        // So does a function of the component, and its `?` passes a failure up.
        (
            "function Result<Todo, AddError> own(NewTodo n) { return Ok(addTodo(n)?) }\nAction<NewTodo, Todo, AddError> add = action(label: \"Adding\", f: own)",
            &[
                "n: NewTodo",
                "addTodo(n): Result<Todo, AddError>",
                "addTodo(n)?: Todo",
                "Ok(addTodo(n)?): Result<Todo, AddError>",
                "\"Adding\": string",
                "own: (NewTodo) => Result<Todo, AddError>",
                "action(label: \"Adding\", f: own): Action<NewTodo, Todo, AddError>",
            ],
        ),
    ]);
    let add = "Action<NewTodo, Todo, AddError> add =";
    let form = "Form<NewTodo, Todo, AddError> form =";
    let no_task = || Message::from(T015::InvalidTaskArg { name: "action" });
    let unknown = |callee, left| {
        let name = "task";
        Message::from(T015::UnknownArgName { callee, name, left })
    };
    let rows = [
        // The task isn't missing too.
        (
            format!("{add} action(«task»: addTodo, waiting: KeepLatest)"),
            unknown("action", "`f`, `by:`, `label:` and `onDone:`"),
            format!("{add} action(f: addTodo, waiting: KeepLatest)"),
        ),
        (
            format!("{form} formFor(«task»: addTodo)"),
            unknown(
                "formFor",
                "`f`, `start:`, `afterSubmit:`, `label:` and `onDone:`",
            ),
            format!("{form} formFor(f: addTodo)"),
        ),
        (
            format!("{add} action(label: \"Adding\", f: «42»)"),
            no_task(),
            format!("{add} action(label: \"Adding\", f: addTodo)"),
        ),
        (
            format!("{add} «action(label: \"Adding\")»"),
            no_task(),
            format!("{add} action(addTodo, label: \"Adding\")"),
        ),
        // "Positional arguments come first."
        (
            format!("{add} action(label: \"Adding\", «addTodo»)"),
            T015::PositionalBehindNamed {}.into(),
            format!("{add} action(addTodo, label: \"Adding\")"),
        ),
        (
            // It's still the task and no handler, so its `Result` isn't lost.
            format!("{add} action(label: \"Adding\", «(NewTodo n) => addTodo(n)»)"),
            T015::PositionalBehindNamed {}.into(),
            format!("{add} action((NewTodo n) => addTodo(n), label: \"Adding\")"),
        ),
    ];
    let rows = rows.iter();
    let rows =
        rows.map(|(wrong, says, right)| (wrong.as_str(), says.clone().into(), right.as_str()));
    IN_A_COMPONENT.assert_mistakes(rows.collect());
}
