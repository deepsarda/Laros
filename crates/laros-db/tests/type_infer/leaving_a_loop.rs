//! `break` and `continue` in a component. A `for` that produces markup shows every item of its list, so neither can leave
//! it, and a lambda or a function in between has the loop outside of its edge (Language specification → Statements →
//! break and continue).

use laros_diagnostics::messages::T018;

use crate::rows_in_a_project::InProject;

const IN_LIST: InProject<'static> = InProject {
    path: "components/todo-list.component.lr",
    item: "TodoList",
    before: "\
record Todo { string id; string title; boolean done }
component TodoList(List<Todo> todos) {
  mut number seen = 0",
    after: "  <p>@{seen}</p>\n}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_for_that_shows_markup_is_neither_left_nor_cut_short() {
    IN_LIST.assert_mistakes(vec![
        (
            "for (Todo t of todos; key t.id) {\n    if (t.done) { «break» }\n    <p>@{t.title}</p>\n  }",
            T018::BreakOutsideLoop {}.into(),
            "for (Todo t of todos.take(3); key t.id) {\n    <p>@{t.title}</p>\n  }",
        ),
        (
            "<ul>@for (Todo t of todos; key t.id) {\n    if (t.done) { «continue» }\n    <li>@{t.title}</li>\n  }</ul>",
            T018::ContinueOutsideLoop {}.into(),
            "<ul>@for (Todo t of todos.filter((Todo t) => !t.done); key t.id) {\n    <li>@{t.title}</li>\n  }</ul>",
        ),
        // The function runs on a click, when the loop is long over.
        (
            "for (Todo t of todos; key t.id) {\n    <p on:click=@{() => { «break» }}>@{t.title}</p>\n  }",
            T018::BreakOutsideLoop {}.into(),
            "for (Todo t of todos; key t.id) {\n    <p on:click=@{() => { seen += 1 }}>@{t.title}</p>\n  }",
        ),
    ]);
}

#[test]
fn a_for_in_the_code_of_a_component_is_left_as_ever() {
    IN_LIST.assert_right(&[
        "function void count() { for (Todo t of todos) { if (t.done) { break }\n seen += 1 } }",
        "effect { for (Todo t of todos) { if (t.done) { continue }\n log.info(\"seen\", title: t.title) } }",
        // In a handler of a tag that such a loop shows.
        "for (Todo t of todos; key t.id) {\n    <p on:click=@{() => { for (Todo other of todos) { if (other.done) { break }\n seen += 1 } }}>@{t.title}</p>\n  }",
    ]);
}
