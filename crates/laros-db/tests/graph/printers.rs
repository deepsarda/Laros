//! What prints the answers of `answers.rs`, each for what a block asks about.

use std::fmt::Write;
use std::sync::Arc;

use laros_base::ItemKind;
use laros_db::graph::body::{body_graph, printed_graph};
use laros_db::graph::facts::{GraphScope, body_facts, graph_errors};
use laros_db::graph::summary::summary;
use laros_db::{Db, ItemId, LarosDb, file_items};
use laros_graph::body_graph::NodeId;
use laros_graph::facts::{Facts, GraphCase, GraphError};
use laros_graph::print::print_summary;
use laros_graph::summary::Summary;

use crate::answers::Block;

/// The declaration `name` of the project.
pub(crate) fn item<'db>(db: &'db LarosDb, name: &str) -> ItemId<'db> {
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
pub(crate) fn graph(db: &LarosDb, of: &Block) -> String {
    printed_graph(db, item(db, &of.asked))
}

/// What the callers of a declaration know of it.
pub(crate) fn summaries(db: &LarosDb, of: &Block) -> String {
    summary_of(db, &of.asked)
}

pub(crate) fn summary_of(db: &LarosDb, name: &str) -> String {
    let item = item(db, name);
    print_summary(item.key(db), &summary(db, item))
}

/// What a declaration does, or one body inside it, like `AddToCart/lambda 1`.
pub(crate) fn what_it_does(db: &LarosDb, of: &Block) -> String {
    let asked = of.asked.as_str();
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
pub(crate) fn graph_with_errors(db: &LarosDb, of: &Block) -> String {
    let asked = of.asked.as_str();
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
    // What a context refuses is something that code does, and so is failing. A place refuses what code needs.
    let (case, fact) = match case {
        GraphCase::Context { .. } => ("Context", "Does"),
        GraphCase::WrongPlace(_) => ("WrongPlace", "RunsOn"),
        GraphCase::Unhandled => ("Question", "Does"),
    };
    let (refused_at, from) = (printed_node(db, refused_at), printed_node(db, from));
    format!("GraphError {{ case: {case}, refused_at: {refused_at}, from: {from}, fact: {fact} }}")
}

/// What each value and part depends on that has a line in the answer, named by its code: `product  direct Url(id)`.
pub(crate) fn keys(db: &LarosDb, of: &Block) -> String {
    keys_of(db, &of.asked, &of.answer)
}

/// The key of each node of `name` that has a line in `wanted`, which begins with the node's code.
pub(crate) fn keys_of(db: &LarosDb, name: &str, wanted: &str) -> String {
    let item = item(db, name);
    let (_, graph) = &printed_bodies(db, item)[0];
    let facts = &body_facts(db, item).bodies[0].nodes;
    let lines = wanted.lines().map(|line| {
        let name = line.split("  ").next().expect("a name");
        let mut nodes = (0..facts.len()).filter(|at| code_of(graph, *at) == Some(name));
        let node = nodes.next().map(|at| &facts[at].key);
        let node = node.unwrap_or_else(|| panic!("no node `{name}` in\n{graph}"));
        let half = |set| {
            let mut facts = Facts::default();
            facts.key.direct = set;
            let whole = Summary {
                own_context: None,
                facts,
                functions: Vec::new(),
            };
            let text = print_summary(item.key(db), &whole);
            let row = text
                .lines()
                .find_map(|line| line.trim().strip_prefix("key "));
            row.expect("the row of the key").trim().to_owned()
        };
        let mut out = format!("{name}  direct {}", half(node.direct.clone()));
        if !node.via_arg.is_empty() {
            write!(out, "; via_arg {}", half(node.via_arg.clone())).expect("a text takes it");
        }
        out
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// `Todos/clear n0 (title = "")`, as the graph of its declaration prints it.
fn printed_node(db: &LarosDb, node: &NodeId) -> String {
    let item = ItemId::new(db, node.body.item.clone());
    let graph = body_graph(db, item);
    let bodies = graph.bodies.iter().zip(printed_bodies(db, item));
    let (_, (name, text)) = { bodies }
        .find(|(body, _)| body.id == node.body)
        .expect("a body of the graph");
    let code = code_of(&text, node.index as usize).expect("a line of the node");
    format!("{name} n{} ({code})", node.index)
}

/// The code of the node `at` in the graph of one body.
fn code_of(graph: &str, at: usize) -> Option<&str> {
    let number = format!("n{at}");
    graph.lines().find_map(|line| {
        let mut words = line.split("  ").map(str::trim).filter(|it| !it.is_empty());
        let is_it = words.next() == Some(number.as_str());
        is_it.then(|| words.nth(1)).flatten()
    })
}
