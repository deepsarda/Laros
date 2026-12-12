//! Salsa incremental firewall tests (`docs/design.md:28980-29005`).
//!
//! Every test records real `salsa::EventKind::WillExecute` events via
//! [`LarosDb::with_event_logging`] and asserts the exact executed query counts —
//! proving which queries ran and which downstream queries were **backdated and did NOT execute**.

mod diagnostics;
mod edits;
mod isolation;

use std::collections::BTreeMap;

use laros_base::FilePath;
use laros_db::LarosDb;

pub fn fp(s: &str) -> FilePath {
    FilePath::new(s).expect("valid test path")
}

/// Drains all executed Salsa query events and aggregates counts by bare query name
/// (stripping Salsa's `(Id(...))` suffix).
pub fn executed_query_counts(db: &LarosDb) -> BTreeMap<String, usize> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for ev in db.take_executed_queries() {
        let name = ev
            .query
            .split('(')
            .next()
            .unwrap_or(ev.query.as_str())
            .to_owned();
        *counts.entry(name).or_insert(0) += 1;
    }
    counts
}

/// Builds an expected query-count map from `(&str, usize)` pairs.
pub fn query_counts(entries: &[(&str, usize)]) -> BTreeMap<String, usize> {
    entries
        .iter()
        .map(|&(name, count)| (String::from(name), count))
        .collect()
}

pub const DB_TODOS_SRC: &str = concat!(
    "record Todo { string id; string title; boolean done }\n",
    "@reads\n",
    "function List<Todo> list() { return [] }\n",
);

pub const TODO_ITEM_SRC: &str = concat!(
    "import { Todo } from \"~/db/todos\"\n\n",
    "<!-- Renders one todo row. -->\n",
    "component TodoItem(Todo todo, Async<void>? status, void mark(boolean done), void retry()) {\n",
    "  <li class:done=@{todo.done}>\n",
    "    <label>\n",
    "      <input type=\"checkbox\" checked=@{todo.done} on:change=@{() => mark(!todo.done)} /> @{todo.title}\n",
    "    </label>\n",
    "    @match (status) {\n",
    "      null | Pending | Done => nothing\n",
    "      Failed(GaveUp(_))     => <button class=\"note\" on:click=@{() => retry()}>Not saved. Try again</button>\n",
    "      Failed                => raise\n",
    "    }\n",
    "  </li>\n",
    "  style {\n",
    "    <!-- button style -->\n",
    "    .note { color: red; }\n",
    "  }\n",
    "}\n",
);

pub const PAGE_SRC: &str = concat!(
    "import { TodoItem } from \"./todo-item.component\"\n\n",
    "page Todos() {\n",
    "  <h1>Todos</h1>\n",
    "}\n",
);
