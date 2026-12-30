//! No element sends `on:done`: the action or the form has an `onDone:` (API reference → 10.1). On a component, `on:done`
//! is a prop of its own, and an element that a script defines, whose name has a `-`, sends what it likes.

use laros_diagnostics::messages::T029;

use crate::{Expected, assert_errors, assert_no_errors, error};

const SERVER: (&str, &str) = (
    "todos.server.lr",
    "\
record NewTodo { string title }

@public
expose function void addTodo(NewTodo todo) { log.info(\"added\", title: todo.title) }
",
);

fn no_event() -> Expected {
    error(T029::DoneIsNoEvent {})
}

fn component(body: &str) -> String {
    format!(
        "\
import {{ addTodo, NewTodo }} from \"~/todos.server\"

component Add(void done()) {{ <button on:click=@{{() => done()}}>Add</button> }}

component Todos() {{
  mut boolean open = true
{body}
  <p>@{{if (open) \"Open\" else \"Shut\"}}</p>
}}
"
    )
}

const FORM: &str = "<label>Title <input field=@{form.title} /></label><button>Add</button></form>";

#[test]
fn a_save_that_succeeds_sends_no_event() {
    for body in [
        format!(
            "  Form<NewTodo, void, never> form = formFor(addTodo)\n  <form action=@{{form}} «on:done»=@{{() => open = false}}>{FORM}"
        ),
        String::from(
            "  Action<NewTodo, void, never> add = action(addTodo)\n  <button on:click=@{() => add.run(NewTodo { title: \"a\" })} «on:done»=@{() => open = false}>Add</button>",
        ),
    ] {
        let file = component(&body);
        println!("{file}");
        assert_errors(&[("ui/todos.component.lr", &file), SERVER], &[no_event()]);
    }
}

#[test]
fn an_option_and_a_prop_of_a_component_are_right() {
    for body in [
        format!(
            "  Form<NewTodo, void, never> form = formFor(addTodo, onDone: () => open = false)\n  <form action=@{{form}}>{FORM}"
        ),
        String::from(
            "  Action<NewTodo, void, never> add = action(addTodo, onDone: () => open = false)\n  <button on:click=@{() => add.run(NewTodo { title: \"a\" })}>Add</button>",
        ),
        String::from("  <Add on:done=@{() => open = false} />"),
        String::from("  <todo-form on:done=@{() => open = false}></todo-form>"),
        String::from("  <dialog on:close=@{() => open = false}>Added</dialog>"),
    ] {
        let file = component(&body);
        println!("{file}");
        assert_no_errors(&[("ui/todos.component.lr", &file), SERVER]);
    }
}

/// Beside the same events on a `<dialog>`, whose own are known.
#[test]
fn an_element_that_a_script_defines_sends_events_of_its_own() {
    let event = "closed";
    let near = "close";
    let on_a_dialog = [
        ("done", no_event()),
        (
            "closed",
            error(T029::NoSuchEvent { event, near }).rewritten_to_do("on:close"),
        ),
    ];
    for (event, wrong) in on_a_dialog {
        let own = component(&format!(
            "  <my-dialog on:{event}=@{{() => {{ open = false }}}}>a</my-dialog>"
        ));
        assert_no_errors(&[("ui/todos.component.lr", &own), SERVER]);
        let known = component(&format!(
            "  <dialog «on:{event}»=@{{() => {{ open = false }}}}>a</dialog>"
        ));
        println!("{known}");
        assert_errors(&[("ui/todos.component.lr", &known), SERVER], &[wrong]);
    }
}
