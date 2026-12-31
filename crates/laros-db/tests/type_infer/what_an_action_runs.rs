//! `action(f)` and `formFor(f)` (API reference → 10.1, 10.2 and 11.1): their type has what `f` takes and gives, its
//! errors, and the progress that it `reports`.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T011, T012, T014, T015};

use crate::programs::{Around, Says, assert_rows, does_not_fit};
use crate::rows_in_a_project::InProject;

const IN_A_COMPONENT: InProject<'_> = InProject {
    path: "ui/todos.component.lr",
    item: "Todos",
    before: "\
import { Todo, NewTodo, Progress, SaveError, addTodo, listTodos, renameTodo, moveTodo, ask, importTodos } from \"~/todos.server\"
function boolean isShort(string title) { return title.length < 9 }
component Todos() {",
    after: "<p>a</p>\n}",
    beside: &[(
        "todos.server.lr",
        "\
record Todo { string id; string title }
record NewTodo { string id; string title }
record Progress { number done = 0 }
union SaveError = Full | Closed
@public
expose function Result<Todo, SaveError> addTodo(NewTodo n) { return Ok(Todo { id: n.id, title: n.title }) }
@public
expose function List<Todo> listTodos() { return [] }
@public
expose function void renameTodo(NewTodo n) { log.info(\"renamed\") }
@public
expose function void moveTodo(string id, number to) { log.info(\"moved\") }
@public
expose function Stream<string, SaveError> ask(string question) { send(\"Yes\") }
@public
expose function Result<number, SaveError> importTodos(string csv) reports Progress { return Ok(1) }
",
    )],
    // An exposed function is no value: these are the places that may name one without calling it.
    without_a_type: &["addTodo", "listTodos", "renameTodo", "moveTodo", "ask", "importTodos"],
};

/// What has a `status`: its type, and what makes it.
const WITH_A_STATUS: [(&str, &str); 2] = [
    ("Action<NewTodo, Todo, SaveError>", "action(addTodo)"),
    ("Form<NewTodo, Todo, SaveError>", "formFor(addTodo)"),
];

fn mismatch(expected: &str, found: &str) -> Says {
    does_not_fit(found, expected).into()
}

#[test]
fn the_type_has_the_input_the_value_the_errors_and_the_progress_of_the_function() {
    IN_A_COMPONENT.assert_types(&[
        (
            "Action<NewTodo, Todo, SaveError> add = action(addTodo)",
            &["action(addTodo): Action<NewTodo, Todo, SaveError>"],
        ),
        // `void` where the function has no parameter, and no errors of its own.
        (
            "Action<void, List<Todo>> reload = action(listTodos)",
            &["action(listTodos): Action<void, List<Todo>>"],
        ),
        (
            "Action<NewTodo, void> rename = action(renameTodo)",
            &["action(renameTodo): Action<NewTodo, void>"],
        ),
        // "Over a function that returns a stream, `T` is the stream's type."
        (
            "Action<string, Stream<string>, SaveError> asking = action(ask)",
            &["action(ask): Action<string, Stream<string>, SaveError>"],
        ),
        // "`S` the progress record of a function that `reports`."
        (
            "Action<string, number, SaveError, Progress> importing = action(importTodos)",
            &["action(importTodos): Action<string, number, SaveError, Progress>"],
        ),
        (
            "Form<NewTodo, Todo, SaveError> form = formFor(addTodo)",
            &["formFor(addTodo): Form<NewTodo, Todo, SaveError>"],
        ),
    ]);
    IN_A_COMPONENT.assert_mistakes(vec![
        // Its errors may be left off only where it has none.
        (
            "Action<NewTodo, Todo> add = «action(addTodo)»",
            mismatch("Action<NewTodo, Todo>", "Action<NewTodo, Todo, SaveError>"),
            "Action<NewTodo, Todo, SaveError> add = action(addTodo)",
        ),
        (
            "Action<string, number, SaveError> importing = «action(importTodos)»",
            mismatch(
                "Action<string, number, SaveError>",
                "Action<string, number, SaveError, Progress>",
            ),
            "Action<string, number, SaveError, Progress> importing = action(importTodos)",
        ),
        (
            "Action<string, string, SaveError> asking = «action(ask)»",
            mismatch(
                "Action<string, string, SaveError>",
                "Action<string, Stream<string>, SaveError>",
            ),
            "Action<string, Stream<string>, SaveError> asking = action(ask)",
        ),
        (
            "Form<NewTodo, Todo> form = «formFor(addTodo)»",
            mismatch("Form<NewTodo, Todo>", "Form<NewTodo, Todo, SaveError>"),
            "Form<NewTodo, Todo, SaveError> form = formFor(addTodo)",
        ),
    ]);
}

/// Nobody knows which of the two types is meant, so what's done with the action has no error of its own.
#[test]
fn an_action_declared_with_other_types_than_its_function_has_one_error() {
    let shown = "match (importing.status) {
      null | Done    => nothing
      Pending(p)     => <p>@{p.partial.done}</p>
      Failed(GaveUp) => <button on:click=@{() => importing.retry()}>Try again</button>
      Failed         => raise
    }";
    let run = "function void go(string csv) { importing.run(csv) }";
    let right = "Action<string, number, SaveError, Progress>";
    let rows = [
        ("Action<string, number, SaveError>", shown),
        ("Action<string, number, SaveError, Todo>", shown),
        ("Action<NewTodo, number, SaveError, Progress>", run),
    ];
    for (declared, used) in rows {
        let line = |ty, value| format!("{ty} importing = {value}\n{used}");
        IN_A_COMPONENT.assert_mistakes(vec![(
            &line(declared, "«action(importTodos)»"),
            mismatch(declared, right),
            &line(right, "action(importTodos)"),
        )]);
    }
}

/// What a run gets goes to the function on the server, so it's an argument of that one: "a labeled value is never used
/// where its base type is expected" (Language specification → Types → Labels, rule 5).
#[test]
fn a_run_takes_personal_data_only_where_its_function_does() {
    IN_A_COMPONENT.assert_mistakes(vec![(
        "Action<NewTodo, void> rename = action(renameTodo)\nfunction void go(Pii<NewTodo> n) { rename.run(«n») }",
        T010::LabelNeedsReveal { inner: "NewTodo" }.into(),
        "Action<NewTodo, void> rename = action(renameTodo)\nfunction void go(NewTodo n) { rename.run(n) }",
    )]);
}

/// "`null` before the first. Over a function that `reports`, `p.partial` holds the latest progress."
#[test]
fn its_status_is_an_async_or_a_stream_with_the_same_types() {
    IN_A_COMPONENT.assert_types(&[
        (
            "Action<NewTodo, Todo, SaveError> add = action(addTodo)\nderived Async<Todo, SaveError>? now = add.status",
            &[
                "action(addTodo): Action<NewTodo, Todo, SaveError>",
                "add: Action<NewTodo, Todo, SaveError>",
                "add.status: Async<Todo, SaveError>?",
            ],
        ),
        (
            "Action<string, number, SaveError, Progress> importing = action(importTodos)\nderived Async<number, SaveError, Progress>? now = importing.status",
            &[
                "action(importTodos): Action<string, number, SaveError, Progress>",
                "importing: Action<string, number, SaveError, Progress>",
                "importing.status: Async<number, SaveError, Progress>?",
            ],
        ),
        (
            "Action<string, Stream<string>, SaveError> asking = action(ask)\nderived Stream<string, SaveError>? now = asking.status",
            &[
                "action(ask): Action<string, Stream<string>, SaveError>",
                "asking: Action<string, Stream<string>, SaveError>",
                "asking.status: Stream<string, SaveError>?",
            ],
        ),
    ]);
}

/// "It has no `.value`; `is` on it never narrows; only `match` unpacks it" (API reference → 9.1). The status may be `null`
/// too, and with a `?.` there would be no such member either.
#[test]
fn only_a_match_gets_the_value_out_of_a_status() {
    let not_on = |r#type, name| -> Says { T014::FieldNotOnLive { r#type, name }.into() };
    let action = "Action<string, number, SaveError, Progress> save = action(importTodos)\nderived boolean x =";
    let form = "Form<NewTodo, Todo, SaveError> save = formFor(addTodo)\nderived boolean x =";
    let of_the_action = "Async<number, SaveError, Progress>";
    let of_the_form = "Async<Todo, SaveError>";
    let in_a_match =
        "match (save.status) { Done(value) => HERE; null | Pending | Failed => false }";
    for (save, r#type, wrong, name, value) in [
        (
            action,
            of_the_action,
            "save.status is Done && «save.status.value» == 1",
            "value",
            "value == 1",
        ),
        (
            action,
            of_the_action,
            "«save.status?.value» == 1",
            "value",
            "value == 1",
        ),
        (
            action,
            of_the_action,
            "«save.status.valeu» == 1",
            "valeu",
            "value == 1",
        ),
        (
            form,
            of_the_form,
            "save.status is Done && «save.status.value».id == \"a\"",
            "value",
            "value.id == \"a\"",
        ),
        (
            form,
            of_the_form,
            "«save.status?.value».id == \"a\"",
            "value",
            "value.id == \"a\"",
        ),
    ] {
        IN_A_COMPONENT.assert_mistakes(vec![(
            &format!("{save} {wrong}"),
            not_on(r#type, name),
            &format!("{save} {}", in_a_match.replace("HERE", value)),
        )]);
    }
    // What it does have is there behind a `?.`.
    let (inner, name) = ("Draft<Todo>", "edited");
    IN_A_COMPONENT.assert_mistakes(vec![(
        "function boolean isNew(Draft<Todo>? kept) { return «kept.edited» }",
        T014::NullableReceiver { inner, name }.into(),
        "function boolean isNew(Draft<Todo>? kept) { return kept?.edited ?? false }",
    )]);
}

/// What `is` can ask about is the `status`, and not the action or the form that has it.
#[test]
fn a_test_with_is_asks_about_the_status() {
    for (ty, made) in WITH_A_STATUS {
        let line = |test| format!("{ty} save = {made}\nif ({test}) {{ <p>Saved</p> }}");
        let says = T012::NotItsStatus {
            found: ty,
            value: "save",
        };
        IN_A_COMPONENT.assert_mistakes(vec![(
            &line("«save is Done»"),
            says.into(),
            &line("save.status is Done"),
        )]);
    }
}

/// `Done`, `Failed` and `Pending` hold something each, so none of them is a value to compare with.
#[test]
fn a_status_is_compared_with_is_and_not_with_an_equals_sign() {
    for (ty, made) in WITH_A_STATUS {
        let line = |test: &str| format!("{ty} save = {made}\nif ({test}) {{ <p>Saved</p> }}");
        for (op, case, before, after) in [
            ("==", "Done", "", ""),
            ("==", "Failed", "", ""),
            ("==", "Pending", "", ""),
            ("!=", "Done", "!(", ")"),
        ] {
            let value = "save.status";
            let says = T011::EqualsCase {
                op,
                case,
                value,
                before,
                after,
            };
            IN_A_COMPONENT.assert_mistakes(vec![(
                &line(&format!("«{value} {op} {case}»")),
                says.into(),
                &line(&format!("{before}{value} is {case}{after}")),
            )]);
        }
    }
}

/// The function's own error arrives "wrapped in `App(...)`" (Data → Loading data → Handle the function's own errors).
#[test]
fn an_error_of_the_function_stands_in_app_in_the_status() {
    for (ty, made) in WITH_A_STATUS {
        let line = |full| {
            format!(
                "{ty} save = {made}
                match (save.status) {{
                  null | Pending | Done => nothing
                  Failed({full}) => <p>The list is full</p>
                  Failed(App(Closed)) => <p>The list is closed</p>
                  Failed(GaveUp) => <button on:click=@{{() => save.retry()}}>Try again</button>
                  Failed(e) => raise e
                }}"
            )
        };
        let says = T012::CaseOfAMember {
            case: "Full",
            member: "SaveError",
            found: "RequestError",
            right: "App(Full)",
        };
        IN_A_COMPONENT.assert_mistakes(vec![(&line("«Full»"), says.into(), &line("App(Full)"))]);
    }
}

/// "`f` is an exposed function …, taking one parameter at most."
#[test]
fn a_function_with_two_parameters_is_an_error_that_asks_for_a_record() {
    let takes_two = |name, task| -> Says {
        T015::TaskTakesOne {
            name,
            task,
            count: Arg::Count(2),
        }
        .into()
    };
    IN_A_COMPONENT.assert_mistakes(vec![
        (
            "Action<NewTodo, void> move = action(«moveTodo»)",
            takes_two("action", "`moveTodo`"),
            "Action<NewTodo, void> rename = action(renameTodo)",
        ),
        (
            "Form<NewTodo, void> move = formFor(«moveTodo»)",
            takes_two("formFor", "`moveTodo`"),
            "Form<NewTodo, void> rename = formFor(renameTodo)",
        ),
        (
            "Action<string, void> move = action(«(string id, number to) => { log.info(\"moved\", id: id, to: to) }»)",
            takes_two("action", "this lambda"),
            "Action<string, void> move = action((string id) => { log.info(\"moved\", id: id) })",
        ),
    ]);
}

#[test]
fn a_function_of_the_browser_can_be_run_too() {
    IN_A_COMPONENT.assert_types(&[
        (
            "function Result<number, SaveError> count(string title) { return Ok(title.length) }\nAction<string, number, SaveError> counting = action(count)",
            &[
                "title: string",
                "title.length: number",
                "Ok(title.length): Result<number, SaveError>",
                "count: (string) => Result<number, SaveError>",
                "action(count): Action<string, number, SaveError>",
            ],
        ),
        // What the lambda gives is dropped, as in a handler.
        (
            "Action<string, void> look = action((string title) => isShort(title))",
            &[
                "title: string",
                "isShort(title): boolean",
                "(string title) => isShort(title): (string) => boolean",
                "action((string title) => isShort(title)): Action<string, void>",
            ],
        ),
        (
            "Action<string, boolean> look = action((string title) => isShort(title))",
            &[
                "title: string",
                "isShort(title): boolean",
                "(string title) => isShort(title): (string) => boolean",
                "action((string title) => isShort(title)): Action<string, boolean>",
            ],
        ),
    ]);
}

/// A file's constant is called like a function when it holds one.
#[test]
fn a_constant_of_a_file_that_holds_a_function_can_be_called() {
    const IN_SHOW: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
(string) => string shout = (string s) => s.toUpperCase()
string name = \"Asha\"
function void show() {
  ",
        after: "\n}\n",
    };
    assert_rows(
        IN_SHOW,
        &[(
            "string t = shout(name)",
            &["name: string", "shout(name): string"],
        )],
        vec![
            ("string t = shout(«5»)", vec![mismatch("string", "number")]),
            (
                "number n = «shout(name)»",
                vec![mismatch("number", "string")],
            ),
        ],
    );
}
