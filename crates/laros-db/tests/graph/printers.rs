//! What prints the answers of `answers.rs`, each for what a block asks about.

use std::sync::Arc;

use laros_base::ItemKind;
use laros_db::graph::body::{body_graph, printed_graph};
use laros_db::graph::facts::{GraphScope, body_facts, graph_errors};
use laros_db::graph::summary::summary;
use laros_db::{Db, ItemId, LarosDb, file_items};
use laros_graph::body_graph::NodeId;
use laros_graph::facts::{GraphCase, GraphError};
use laros_graph::print::print_summary;

/// The declaration `name` of the project.
fn item<'db>(db: &'db LarosDb, name: &str) -> ItemId<'db> {
    let files = db.file_list().files(db);
    let mut files = files.iter().filter_map(|file| file.laros(db));
    let key = files.find_map(|file| {
        let items = file_items(db, file);
        // A tag may have the name of a page, and has no body.
        let mut named = items
            .all_items()
            .filter(|item| item.name.as_str() == name && item.key.kind != ItemKind::Tag);
        named.next().map(|item| item.key.clone())
    });
    ItemId::new(db, key.unwrap_or_else(|| panic!("there's no {name}")))
}

/// The graph of a declaration.
pub(crate) fn graph(db: &LarosDb, name: &str) -> String {
    printed_graph(db, item(db, name))
}

/// What the callers of a declaration know of it.
pub(crate) fn summaries(db: &LarosDb, name: &str) -> String {
    let item = item(db, name);
    print_summary(item.key(db), &summary(db, item))
}

/// What a declaration does, or one body inside it, like `AddToCart/lambda 1`.
pub(crate) fn what_it_does(db: &LarosDb, asked: &str) -> String {
    let item = item(db, asked.split('/').next().expect("a name"));
    let facts = if asked.contains('/') {
        let bodies = printed_bodies(db, item);
        let at = bodies.iter().position(|(name, _)| name == asked);
        let at = at.unwrap_or_else(|| panic!("no body {asked}"));
        Arc::new(body_facts(db, item).bodies[at].whole.clone())
    } else {
        summary(db, item)
    };
    let text = print_summary(item.key(db), &facts);
    let rows = ["does.ops", "does.in_request", "does.raises"];
    let is_asked = |line: &&str| {
        line.split_whitespace()
            .next()
            .is_some_and(|it| rows.contains(&it))
    };
    text.lines().filter(is_asked).collect::<Vec<_>>().join("\n")
}

/// The graphs of the bodies in `asked`, like `Todos/clear`, and then what's wrong in their declaration.
pub(crate) fn graph_with_errors(db: &LarosDb, asked: &str) -> String {
    let name = asked.split(['/', ',']).next().expect("a name");
    let item = item(db, name);
    let bodies = printed_bodies(db, item);
    let asked: Vec<&str> = asked
        .split(", ")
        .filter(|name| name.contains('/'))
        .collect();
    let shown = bodies
        .iter()
        .filter(|(name, _)| asked.contains(&name.as_str()));
    let mut lines: Vec<String> = shown.map(|(_, text)| text.clone()).collect();

    let scopes = body_graph(db, item).bodies.clone();
    let scopes = scopes
        .iter()
        .map(|body| GraphScope::new(db, body.id.clone()));
    let errors: Vec<_> = scopes
        .flat_map(|scope| graph_errors(db, scope).to_vec())
        .collect();
    if errors.is_empty() {
        lines.push("no error of the graph".to_owned());
    }
    lines.extend(errors.iter().map(|error| printed_error(db, error)));
    lines.join("\n")
}

/// Each body of `item` with its name and its text, in the order of the graph.
fn printed_bodies(db: &LarosDb, item: ItemId<'_>) -> Vec<(String, String)> {
    let printed = format!("\n{}", printed_graph(db, item));
    let bodies = printed.split("\nbody ").skip(1).map(|body| {
        let (name, _) = body.split_once("  own context").expect("a body");
        (name.to_owned(), format!("body {}", body.trim_end()))
    });
    bodies.collect()
}

fn printed_error(db: &LarosDb, error: &GraphError) -> String {
    let GraphError {
        case,
        refused_at,
        from,
    } = error;
    // What a context refuses is something that code does.
    let (case, fact) = match case {
        GraphCase::Context { .. } => ("Context", "Does"),
    };
    let (refused_at, from) = (printed_node(db, refused_at), printed_node(db, from));
    format!("GraphError {{ case: {case}, refused_at: {refused_at}, from: {from}, fact: {fact} }}")
}

/// `Todos/clear n0 (title = "")`, as the graph of its declaration prints it.
fn printed_node(db: &LarosDb, node: &NodeId) -> String {
    let item = ItemId::new(db, node.body.item.clone());
    let graph = body_graph(db, item);
    let bodies = graph.bodies.iter().zip(printed_bodies(db, item));
    let (_, (name, text)) = { bodies }
        .find(|(body, _)| body.id == node.body)
        .expect("a body of the graph");
    let number = format!("n{}", node.index);
    let mut lines = text
        .lines()
        .map(|line| line.trim().split("  ").filter(|it| !it.is_empty()));
    let code = lines.find_map(|mut words| {
        let is_it = words.next() == Some(number.as_str());
        is_it.then(|| words.nth(1)).flatten()
    });
    format!(
        "{name} {number} ({})",
        code.expect("a line of the node").trim()
    )
}
