//! What an edit of the design's `todo-item.component.lr` checks again: the part about types of the front end's table
//! (Compiler → 10. The front end → Queries, and what an edit rebuilds), and of Incremental builds → Every kind of edit,
//! and where it stops, on markup, a `style` block, a type and a new file.

use laros_diagnostics::messages::{T015, T023, T028};

use crate::after_an_edit::{CHECKED, Edit, Files, MEMBERS, NEW, Said, assert_edits};
use crate::{DB_TODOS_SRC, TODO_ITEM_SRC};

const DB: &str = "db/todos.lr";
const ITEM: &str = "routes/todos/todo-item.component.lr";
const PAGE: &str = "routes/todos/page.lr";
const SERVER: &str = "routes/todos/todos.server.lr";

const PROJECT: &Files = &[
    (DB, DB_TODOS_SRC),
    (ITEM, TODO_ITEM_SRC),
    (
        PAGE,
        "\
import { Todo } from \"~/db/todos\"
import { TodoItem } from \"./todo-item.component\"

page Todos() {
  mut number tries = 0
  Todo todo = Todo { id: \"1\", title: \"Tea\", done: false }
  <h1>Todos</h1>
  <TodoItem todo=@{todo} status=@{null} on:mark=@{(boolean isDone) => log.info(\"marked\", isDone: isDone)} on:retry=@{() => tries += 1} />
}
",
    ),
    (
        SERVER,
        "\
import { Todo } from \"~/db/todos\"

@public
expose function List<Todo> getTodos() { return db.todos.list() }
",
    ),
];

fn edit(
    path: &'static str,
    from: &'static str,
    to: &'static str,
    runs: &[(&'static str, &'static [&'static str])],
) -> Edit {
    Edit {
        path,
        from,
        to,
        runs: runs.to_vec(),
        equal: &[],
        says: vec![],
    }
}

#[test]
fn a_comment_and_a_style_check_nothing_again() {
    assert_edits(
        PROJECT,
        &[
            edit(
                ITEM,
                "    @match (status) {",
                "    <!-- The latest save. -->\n\n    @match (status) {",
                &[],
            ),
            edit(
                PAGE,
                "page Todos",
                "<!-- All of them. -->\n\npage Todos",
                &[],
            ),
            edit(ITEM, "color: red", "color: darkred", &[]),
            edit(
                ITEM,
                "    .note {",
                "    .late { color: gray; }\n    .note {",
                &[],
            ),
        ],
    );
}

#[test]
fn an_edit_of_markup_checks_its_component_alone() {
    let markup = |from, to, equal| Edit {
        equal,
        ..edit(ITEM, from, to, &[("TodoItem", CHECKED)])
    };
    assert_edits(
        PROJECT,
        &[
            // No text of the page has a type.
            markup(
                "Not saved. Try again",
                "Not saved. Try it once more",
                &["TodoItem"],
            ),
            markup("<label>", "<label class=\"row\">", &["TodoItem"]),
            markup("mark(!todo.done)", "mark(todo.done == false)", &[]),
            // A `<` typed by mistake.
            markup(
                "todo.done}>\n    <label>",
                "todo.done} <>\n    <label>",
                &["TodoItem"],
            ),
        ],
    );
}

#[test]
fn another_name_of_a_prop_checks_the_page_that_gives_it_again() {
    let gone: Said = (
        PAGE,
        "«on:retry»",
        T023::UnknownProp {
            component: "TodoItem",
            prop: "retry",
            left: "`on:again`",
        }
        .into(),
    );
    assert_edits(
        PROJECT,
        &[Edit {
            says: vec![gone],
            ..edit(
                ITEM,
                "void retry()",
                "void again()",
                &[
                    ("TodoItem", &["signature", "decl_checks"]),
                    ("TodoItem", CHECKED),
                    ("Todos", CHECKED),
                ],
            )
        }],
    );
}

/// The import has the one error, which `name_errors_after_an_edit` is about: nothing that the page gives the component
/// has another. Nothing asks for the `type_decl` of a component, but a tag that gives it a `Password`.
#[test]
fn a_renamed_component_checks_the_page_that_imports_it_again() {
    let new = &["signature", "decl_checks", "infer", "match_report"];
    assert_edits(
        PROJECT,
        &[edit(
            ITEM,
            "component TodoItem",
            "component TodoRow",
            &[("TodoRow", new), ("Todos", CHECKED)],
        )],
    );
}

#[test]
fn an_edit_in_a_database_function_checks_that_function_alone() {
    assert_edits(
        PROJECT,
        &[edit(
            DB,
            "return []",
            "return [Todo { id: \"1\", title: \"Tea\", done: false }]",
            &[("list", CHECKED)],
        )],
    );
}

/// What runs for a `Todo` with another field: `list` and `getTodos` only pass one on, so the body of neither is checked
/// again. `getTodos` sends it to the browser, so its declaration is.
const OF_TODO: &[(&str, &[&str])] = &[
    ("Todo", MEMBERS),
    ("type:Todo", &["inhabited"]),
    ("getTodos", &["decl_checks"]),
];

#[test]
fn another_type_of_a_field_checks_what_reads_or_builds_the_record_again() {
    let shown = "todo.title";
    let ty = "string?";
    let instead = "nothing";
    let maybe = T028::MaybeNull { shown, ty, instead };
    let bodies: &[(&str, &[&str])] = &[("TodoItem", CHECKED), ("Todos", &["infer"])];
    assert_edits(
        PROJECT,
        &[Edit {
            equal: &["Todos"],
            says: vec![(ITEM, "@{«todo.title»}", maybe.into())],
            ..edit(
                DB,
                "string title",
                "string? title",
                &[OF_TODO, bodies].concat(),
            )
        }],
    );
}

#[test]
fn another_field_of_a_record_checks_what_reads_or_builds_one_again() {
    let record = "Todo";
    let field = "note";
    let bodies: &[(&str, &[&str])] = &[
        ("TodoItem", &["infer"]),
        ("Todos", CHECKED),
        ("type:Todo", &["impls_of"]),
    ];
    assert_edits(
        PROJECT,
        &[Edit {
            equal: &["TodoItem"],
            says: vec![(
                PAGE,
                "«Todo { id: \"1\", title: \"Tea\", done: false }»",
                T015::MissingField { record, field }.into(),
            )],
            ..edit(
                DB,
                "boolean done",
                "boolean done; string note",
                &[OF_TODO, bodies].concat(),
            )
        }],
    );
}

/// `getTodos` names `db`, whose files are others now. `db.todos` is the same one, so its names come out equal.
#[test]
fn a_new_file_in_the_database_folder_checks_nothing_but_itself() {
    assert_edits(
        PROJECT,
        &[edit(
            "db/notes.lr",
            "",
            "@reads\nfunction number notes() { return 0 }\n",
            &[("notes", NEW)],
        )],
    );
}
