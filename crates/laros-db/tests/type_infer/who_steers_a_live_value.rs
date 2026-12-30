//! `todos.refresh()`, `add.run(…)` and the like: "Only the owner may call those: the component, page, layout or store
//! that declares the live value" (Language specification → Types → Live types, rules 1 and 6). A child reads what it's
//! passed, and asks for the rest with an event.

use laros_diagnostics::messages::T016;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const CHILD: InProject<'_> = InProject {
    path: "ui/a.component.lr",
    item: "Rows",
    before: "\
import { Todo, NewTodo, addTodo, getTodo, saveTodo } from \"~/lib/todos.server\"
component Rows(
  Async<List<Todo>> todos, Stream<string> answer, Action<NewTodo, Todo> add, Form<NewTodo, Todo, never> form,
  Draft<Todo> draft, void again(), void send(string title)
) {",
    after: "  <p>a</p>\n}\n",
    beside: &[
        (
            "lib/todos.server.lr",
            "\
record Todo { string id; string title }
record NewTodo { string title }
@public
expose function List<Todo> listTodos() { return [] }
@public
expose function Todo getTodo(string id) { return Todo { id: id, title: \"Tea\" } }
@public
expose function Todo addTodo(NewTodo n) { return Todo { id: \"a\", title: n.title } }
@public
expose function Todo saveTodo(Todo t) { return t }
@public
expose function Stream<string> ask(string question) { send(\"Yes\") }
",
        ),
        (
            "ui/names.store.lr",
            "\
import { Todo, NewTodo, addTodo } from \"~/lib/todos.server\"
store Names {
  Action<NewTodo, Todo> save = action(addTodo)
  function void keep(string title) { save.run(NewTodo { title: title }) }
}
",
        ),
    ],
    without_a_type: &[],
};

fn steered(name: &str, method: &str) -> Says {
    let component = "Rows";
    let message = T016::Steered {
        name,
        method,
        component,
    };
    message.into()
}

#[test]
fn a_child_asks_the_owner_of_a_live_value_with_an_event() {
    CHILD.assert_mistakes(vec![
        (
            "<button on:click=@{() => «todos».refresh()}>Again</button>",
            steered("todos", "refresh"),
            "<button on:click=@{() => again()}>Again</button>",
        ),
        (
            "match (todos) {\n  Pending => nothing\n  Failed => <button on:click=@{() => «todos».retry()}>Again</button>\n  Done(all) => <p>@{all.length}</p>\n}",
            steered("todos", "retry"),
            "match (todos) {\n  Pending => nothing\n  Failed => <button on:click=@{again}>Again</button>\n  Done(all) => <p>@{all.length}</p>\n}",
        ),
        (
            "<button on:click=@{() => «answer».cancel()}>Stop</button>",
            steered("answer", "cancel"),
            "<button on:click=@{again}>Stop</button>",
        ),
        (
            "<button on:click=@{() => «add».run(NewTodo { title: \"Tea\" })}>Add</button>",
            steered("add", "run"),
            "<button on:click=@{() => send(\"Tea\")}>Add</button>",
        ),
        (
            "function void more() {\n  «add».run(NewTodo { title: \"Tea\" })\n}\n<button on:click=@{more}>Add</button>",
            steered("add", "run"),
            "function void more() {\n  send(\"Tea\")\n}\n<button on:click=@{more}>Add</button>",
        ),
        (
            "<button on:click=@{() => «form».submit()}>Send</button>",
            steered("form", "submit"),
            "<button on:click=@{() => send(form.title)}>Send</button>",
        ),
        (
            "<button on:click=@{() => «form».reset()}>Clear</button>",
            steered("form", "reset"),
            "<button on:click=@{again}>Clear</button>",
        ),
        // A draft of its own, under the name that the arm gives it.
        (
            "Action<Todo, Todo> save = action(saveTodo)\n<button on:click=@{() => «draft».submit(save)}>Save</button>",
            steered("draft", "submit"),
            "Action<Todo, Todo> save = action(saveTodo)\nderived Async<Todo> todo = getTodo(\"a\")\nderived Async<Draft<Todo>> own = draftOf(todo)\nmatch (own) {\n  Pending => nothing\n  Failed => raise\n  Done(d) => <button on:click=@{() => d.submit(save)}>Save</button>\n}",
        ),
        (
            "<button on:click=@{() => «draft».discard()}>Forget it</button>",
            steered("draft", "discard"),
            "<button on:click=@{again}>Forget it</button>",
        ),
        (
            "<button on:click=@{() => «draft».keepMine()}>Keep mine</button>",
            steered("draft", "keepMine"),
            "<button on:click=@{again}>Keep mine</button>",
        ),
        (
            "<button on:click=@{() => «draft».takeServer()}>Take theirs</button>",
            steered("draft", "takeServer"),
            "<button on:click=@{again}>Take theirs</button>",
        ),
    ]);
}

/// "`.optimistic` changes a value, so only that value's owner calls it."
#[test]
fn a_change_that_is_shown_at_once_goes_to_a_read_of_the_component() {
    let from_the_parent = T016::Prop {
        name: "todos",
        component: "Rows",
    };
    let child = InProject {
        before: "\
import { Todo, NewTodo, addTodo, listTodos } from \"~/lib/todos.server\"
component Rows(Async<List<Todo>> todos, Todo made) {
  Action<NewTodo, Todo> adding = action(addTodo)",
        ..CHILD
    };
    child.assert_mistakes(vec![(
        "<button on:click=@{() => adding.run(NewTodo { title: \"Tea\" }).optimistic(«todos», Optimistic.create(made))}>Add</button>",
        from_the_parent.into(),
        "derived Async<List<Todo>> own = listTodos()\n<button on:click=@{() => adding.run(NewTodo { title: \"Tea\" }).optimistic(own, Optimistic.create(made))}>Add</button>",
    )]);
}

#[test]
fn a_store_runs_its_own_actions() {
    let uses_a_store = InProject {
        before: "\
import { NewTodo } from \"~/lib/todos.server\"
import { Names } from \"~/ui/names.store\"
component Rows() uses Names {",
        ..CHILD
    };
    uses_a_store.assert_mistakes(vec![(
        "<button on:click=@{() => «Names.save».run(NewTodo { title: \"Tea\" })}>Add</button>",
        T016::Store { name: "Names" }.into(),
        "<button on:click=@{() => Names.keep(\"Tea\")}>Add</button>",
    )]);
}

/// "A live value passed to a child keeps its type, so the child can read it and `match` it."
#[test]
fn a_child_reads_a_live_value_and_binds_its_fields() {
    CHILD.assert_types(&[
        (
            "derived List<Todo> all = await todos",
            &["todos: Async<List<Todo>>", "await todos: List<Todo>"],
        ),
        (
            "<button disabled=@{add.status is Pending}>Add</button>",
            &[
                "add: Action<NewTodo, Todo>",
                "add.status: Async<Todo>?",
                "add.status is Pending: boolean",
            ],
        ),
        (
            "<input field=@{form.title} aria-label=\"Title\" />",
            &["form: Form<NewTodo, Todo>", "form.title: Field<string>"],
        ),
        (
            "<input field=@{draft.title} aria-label=\"Title\" />",
            &["draft: Draft<Todo>", "draft.title: Field<string>"],
        ),
        (
            "<button disabled=@{!draft.edited}>Save</button>",
            &[
                "draft: Draft<Todo>",
                "draft.edited: boolean",
                "!draft.edited: boolean",
            ],
        ),
    ]);
}

/// An entry of the outbox is a plain record, whose `retry` everyone may call who has it.
#[test]
fn a_child_sends_a_waiting_save_again() {
    let waiting = InProject {
        before: "component Rows(OutboxEntry entry) {",
        ..CHILD
    };
    waiting.assert_types(&[(
        "<button on:click=@{() => entry.retry()}>Again</button>",
        &[
            "entry: OutboxEntry",
            "entry.retry(): void",
            "() => entry.retry(): () => void",
        ],
    )]);
}

#[test]
fn a_component_steers_what_it_declares() {
    let owner = InProject {
        before: "\
import { Todo, NewTodo, addTodo, ask, listTodos } from \"~/lib/todos.server\"
component Rows() {",
        without_a_type: &["addTodo"],
        ..CHILD
    };
    owner.assert_types(&[
        (
            "derived Async<List<Todo>> todos = listTodos()\n<button on:click=@{() => todos.refresh()}>Again</button>",
            &[
                "listTodos(): Async<List<Todo>>",
                "todos: Async<List<Todo>>",
                "todos.refresh(): void",
                "() => todos.refresh(): () => void",
            ],
        ),
        (
            "Async<List<Todo>> todos = listTodos()\nfunction void again() { todos.retry() }",
            &[
                "listTodos(): Async<List<Todo>>",
                "todos: Async<List<Todo>>",
                "todos.retry(): void",
            ],
        ),
        (
            "Stream<string> answer = ask(\"Tea?\")\n<button on:click=@{() => answer.cancel()}>Stop</button>",
            &[
                "\"Tea?\": string",
                "ask(\"Tea?\"): Stream<string>",
                "answer: Stream<string>",
                "answer.cancel(): void",
                "() => answer.cancel(): () => void",
            ],
        ),
        (
            "Action<NewTodo, Todo> add = action(addTodo)\n<button on:click=@{() => add.run(NewTodo { title: \"Tea\" })}>Add</button>",
            &[
                "action(addTodo): Action<NewTodo, Todo>",
                "add: Action<NewTodo, Todo>",
                "\"Tea\": string",
                "NewTodo { title: \"Tea\" }: NewTodo",
                "add.run(NewTodo { title: \"Tea\" }): Run",
                "() => add.run(NewTodo { title: \"Tea\" }): () => void",
            ],
        ),
        (
            "Form<NewTodo, Todo, never> form = formFor(addTodo)\n<button on:click=@{() => form.reset()}>Clear</button>",
            &[
                "formFor(addTodo): Form<NewTodo, Todo>",
                "form: Form<NewTodo, Todo>",
                "form.reset(): void",
                "() => form.reset(): () => void",
            ],
        ),
    ]);
}
