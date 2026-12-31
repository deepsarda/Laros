//! What a call gives each parameter: "which value it is, as a term, and if it's a function, what a call of it calls"
//! (Compiler → 13. The fact engine → The body graph, as data).

use laros_db::LarosDb;
use laros_db::graph::body::body_graph;
use laros_graph::body_graph::{Callee, Given, NodeKind};
use laros_graph::facts::{ConstValue, Term, TermRoot};

use crate::apps::{app, errors_of};
use crate::printers::item;
use crate::routes::project;

fn term(term: &Term) -> String {
    let root = match term.root() {
        TermRoot::Param(at) => format!("parameter {at}"),
        TermRoot::Provided(of) => of.name().to_owned(),
        TermRoot::Const(ConstValue::Text(text)) => format!("{text:?}"),
        TermRoot::Const(ConstValue::Number(bits)) => f64::from_bits(*bits).to_string(),
        TermRoot::Const(ConstValue::Boolean(value)) => value.to_string(),
        TermRoot::Const(ConstValue::Case(of, case)) => format!("{}.{case}", of.name()),
        TermRoot::Any => "any".to_owned(),
    };
    let path = term.path().iter().map(|field| format!(".{field}"));
    root + &path.collect::<String>()
}

fn callee(callee: &Callee) -> String {
    if let Callee::Item(item) = callee {
        item.name.ident().expect("a name").to_string()
    } else if matches!(callee, Callee::Inner(_)) {
        "a lambda".to_owned()
    } else {
        format!("{callee:?}")
    }
}

fn given(given: &Given) -> String {
    let functions: Vec<String> = given.functions.iter().map(callee).collect();
    if functions.is_empty() {
        term(&given.term)
    } else {
        functions.join(" or ")
    }
}

/// Each call of a function of the project in `name`, with what it gives.
fn calls(db: &LarosDb, name: &str) -> Vec<String> {
    let graph = body_graph(db, item(db, name));
    let nodes = graph.bodies.iter().flat_map(|body| &body.nodes);
    let calls = nodes.filter_map(|node| {
        let NodeKind::Call(Callee::Item(item)) = &node.kind else {
            return None;
        };
        let given: Vec<String> = node.given.iter().map(given).collect();
        let name = item.name.ident().expect("a name");
        Some(format!("{name}: {}", given.join(", ")))
    });
    calls.collect()
}

const TODOS: &str = "\
union Sort = Newest | Oldest
record Todo { string owner }
impl Todo {
  function boolean isOf(string who) {
    log.debug(\"Asked\")
    return self.owner == who
  }
}
function List<Todo> todosOf(string owner, Sort sort = Newest, number up = 3) {
  log.debug(\"Asked\")
  return []
}
function number countOf(List<Todo> all, (Todo) => boolean keep) {
  log.debug(\"Asked\")
  return all.filter(keep).length
}
";

/// Checks the calls of `it`, whose parameters are a todo, the name of its owner and whether something is open.
#[track_caller]
fn check(inside: &str, wanted: &[&str]) {
    let text = format!(
        "\
import {{ countOf, Sort, Todo, todosOf }} from \"~/lib/todos\"
number limit = 7
function void it(Todo t, string owner, boolean open) {{
{inside}
}}
function boolean isDone(Todo t) {{ return true }}
"
    );
    let db = project(&[("lib/todos.lr", TODOS), ("lib/it.lr", &text)]);
    assert_eq!(errors_of(&db), [""; 0], "{text}");
    assert_eq!(calls(&db, "it"), wanted, "{text}");
}

/// The first two rows of the table in The carry rule: a summary across a call, step 2. A parameter that's left out is `any`,
/// and each value stands at the place of its parameter, whatever the order in the call.
#[test]
fn a_parameter_a_field_of_one_and_what_is_written_out_are_known() {
    check(
        "\
  todosOf(owner)
  todosOf(t.owner, up: 5, sort: Oldest)
  todosOf(\"asha\")",
        &[
            "todosOf: parameter 1, any, any",
            "todosOf: parameter 0.owner, Sort.Oldest, 5",
            "todosOf: \"asha\", any, any",
        ],
    );
}

/// "Anything else: a local computed in the body … | `Any`", and "a `mut` is never such a name, since it can change".
#[test]
fn a_name_for_a_parameter_is_that_parameter_and_what_is_worked_out_or_may_change_is_not() {
    check(
        "\
  Todo same = t
  string made = \"@{owner}!\"
  mut string later = owner
  todosOf(same.owner)
  todosOf(made)
  todosOf(later)",
        &[
            "todosOf: parameter 0.owner, any, any",
            "todosOf: any, any, any",
            "todosOf: any, any, any",
        ],
    );
}

/// "The `self` of a method stands behind the parameters, so each of the others keeps the place that its `Param` node has."
#[test]
fn the_self_of_a_method_comes_last() {
    check("  t.isOf(owner)", &["isOf: parameter 1, parameter 0"]);
}

/// "If it's a function, what a call of it calls", and of a choice "each function it may give".
#[test]
fn a_function_that_is_given_is_known_by_what_a_call_of_it_calls() {
    check(
        "\
  countOf([t], (Todo one) => one.owner == owner)
  countOf([t], isDone)
  countOf([t], if (open) isDone else (Todo one) => false)",
        &[
            "countOf: any, a lambda",
            "countOf: any, isDone",
            "countOf: any, isDone or a lambda",
        ],
    );
}

/// "`forUser(Viewer.userId)`: `Provided(Viewer).[userId]`", also by the name that a pattern or a constant gives it.
#[test]
fn a_provided_value_is_known_by_each_name_for_it() {
    let text = "\
import { Todo } from \"~/db/todos\"
import { Viewer } from \"~/identity.server\"
expose function List<Todo> named() requires Viewer {
  Viewer me = Viewer
  return db.todos.forUser(me.userId)?
}
@public expose function List<Todo> matched() uses Viewer? {
  return match (Viewer) {
    null     => []
    Viewer v => db.todos.forUser(v.userId)?
  }
}
";
    let db = app("todos", &[("lib/mine.server.lr".into(), text.into())]);
    assert_eq!(errors_of(&db), [""; 0]);
    for name in ["listTodos", "named", "matched"] {
        assert_eq!(calls(&db, name), ["forUser: Viewer.userId"], "{name}");
    }
}
