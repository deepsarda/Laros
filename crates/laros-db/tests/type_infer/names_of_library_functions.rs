//! `todo.id` where nothing is called `todo` means Laros's own function, and a function has no members. A parameter, a
//! variable, a loop's variable and a field may still be called like one (Language specification → Declarations →
//! Scope, rule 3).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F007, F055, T014};

use crate::lost_parts::{errors_of_all_stages, unmarked};

const COMPONENT: &str = "ui/a.component.lr";
const LR: &str = "lib/a.lr";

const IN_A_COMPONENT: [&str; 2] = [
    "\
record Todo { string id; string title; Todo? link = null }
component A(List<Todo> todos) {
  mut string open = \"\"
  ",
    "\n  <p>@{open}</p>\n}\n",
];
const IN_A_FUNCTION: [&str; 2] = [
    "\
record Todo { string id; string title; Todo? link = null }
function void show(List<Todo> todos, Todo first) {
  ",
    "\n}\n",
];

fn on_function(function: &'static str, name: &str) -> Vec<Message> {
    vec![T014::OnFunction { function, name }.into()]
}

/// Fails with each row that has other errors than those at its `«…»`, in all stages together.
#[track_caller]
fn assert_errors(path: &str, [before, after]: [&str; 2], rows: Vec<(&str, Vec<Message>)>) {
    let mut wrong = Vec::new();
    for (row, messages) in rows {
        let (text, expected) = unmarked(path, &format!("{before}{row}{after}"), &messages);
        let found = errors_of_all_stages(path, &text);
        if found != expected {
            wrong.push(format!("{row}\n  has {found:#?}\n  and not {expected:#?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

#[test]
fn a_function_of_the_library_has_no_members() {
    let id = || on_function("todo", "id");
    assert_errors(
        COMPONENT,
        IN_A_COMPONENT,
        vec![
            // The loop's own name is `t`.
            (
                "<ul>@for (Todo t of todos; key «todo.id») { <li>@{t.title}</li> }</ul>",
                id(),
            ),
            (
                "<ul>@for (Todo t of todos; key t.id) { <li>@{«todo.title»}</li> }</ul>",
                on_function("todo", "title"),
            ),
            (
                "<button on:click=@{() => open = «todo.id»}>Open</button>",
                id(),
            ),
        ],
    );
    assert_errors(
        LR,
        IN_A_FUNCTION,
        vec![
            ("log.info(\"v\", v: «todo.id»)", id()),
            ("log.info(\"v\", v: «todo?.id»)", id()),
            ("log.info(\"v\", v: «todo.id»())", id()),
            (
                "log.info(\"v\", v: «link.href»)",
                on_function("link", "href"),
            ),
            (
                "log.info(\"v\", v: «action.status»)",
                on_function("action", "status"),
            ),
            // What stands behind the first member is said nothing about.
            (
                "log.info(\"v\", v: «report.title».length)",
                on_function("report", "title"),
            ),
            // A name that Laros doesn't have either is a name that's missing.
            (
                "log.info(\"v\", v: «item».id)",
                vec![F007::Unknown { name: "item" }.into()],
            ),
        ],
    );
}

#[test]
fn a_value_or_a_field_may_be_called_like_a_function_of_the_library() {
    assert_errors(
        COMPONENT,
        IN_A_COMPONENT,
        vec![
            (
                "<ul>@for (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }</ul>",
                vec![],
            ),
            (
                "<ul>@for (Todo t of todos; key t.id) { <li>@{t.link?.title ?? \"\"}</li> }</ul>",
                vec![],
            ),
        ],
    );
    assert_errors(
        LR,
        IN_A_FUNCTION,
        vec![
            (
                "for (Todo todo of todos) { log.info(\"v\", v: todo.id) }",
                vec![],
            ),
            ("Todo todo = first\n  log.info(\"v\", v: todo.id)", vec![]),
            ("log.info(\"v\", v: first.link?.id)", vec![]),
            (
                "log.info(\"v\", v: todos.map((Todo todo) => todo.id))",
                vec![],
            ),
            ("todo()", vec![]),
        ],
    );
}

/// The name means the variable that has no value yet, and that's all there is to say: not what an `Instant`, a
/// `number` or a function doesn't have.
#[test]
fn a_variable_made_with_the_name_it_takes_has_one_error() {
    let itself = |name: &str| vec![F055::StandardName { name }.into()];
    assert_errors(
        LR,
        IN_A_FUNCTION,
        vec![
            (
                "Instant time = «time».now()\n  log.info(\"v\", v: time)",
                itself("time"),
            ),
            (
                "number random = «random».number()\n  log.info(\"v\", v: random)",
                itself("random"),
            ),
            (
                "Todo? todo = «todo».link\n  log.info(\"v\", v: todo?.id)",
                itself("todo"),
            ),
            (
                "Instant now = time.now()\n  log.info(\"v\", v: now)",
                vec![],
            ),
        ],
    );
    assert_errors(
        LR,
        ["", "\n"],
        vec![
            (
                "record Message { string title; Instant time = «time».now() }",
                itself("time"),
            ),
            (
                "function void send(string title, Instant time = «time».now()) { log.info(\"v\", v: time, title: title) }",
                itself("time"),
            ),
            (
                "record Message { string title; Instant sent = time.now() }",
                vec![],
            ),
        ],
    );
}
