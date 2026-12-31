//! The graph as text, for `laros inspect` and the tests.

use std::fmt::Write as _;

use laros_base::{Container, ItemKey, ItemName, Name};

use crate::body_graph::{
    BodyGraph, BodyId, Callee, ItemGraph, Link, LinkKind, NodeKind, Origin, PartKind, Region,
    SinkKind, StepKind, ValueNode,
};
use crate::contexts::Context;

/// Writes out the graph of the declaration `item`: a line for each node, with what its links say about it behind the
/// `←`, then one for each link, with the code that made it. `code` gives the code of a node or a link, on one line.
#[must_use]
pub fn print_graph(item: &ItemKey, graph: &ItemGraph, code: impl Fn(Origin) -> String) -> String {
    let mut out = String::new();
    for body in &graph.bodies {
        print_body(&mut out, item, body, &code);
    }
    out
}

fn print_body(
    out: &mut String,
    item: &ItemKey,
    body: &BodyGraph,
    code: &impl Fn(Origin) -> String,
) {
    let name = match body.id {
        BodyId::Root => format!("{} (root)", name_of(item)),
    };
    let own = body.own_context.map_or("none", context);
    let all_fixed = !body.regions.contains(&Region::Callers);
    let fixed = if all_fixed {
        "; every region fixed"
    } else {
        ""
    };
    let _ = writeln!(out, "body {name}  own context: {own}{fixed}");
    let mut links_of = vec![Vec::new(); body.nodes.len()];
    for link in &body.links {
        links_of[link.to as usize].push(link);
        if link.kind != LinkKind::Uses {
            links_of[link.from as usize].push(link);
        }
    }
    let mut regions = (0..).zip(&body.regions).peekable();
    let nodes = (0..).zip(&body.nodes).map(|(at, node)| {
        // A region says its context at its first node.
        let new = regions.next_if(|&(region, _)| region == node.region);
        let region = new.map_or("", |(_, region)| region_name(*region));
        let about = said_of(at, &links_of[at as usize]);
        [
            format!("n{at}"),
            kind(&node.kind),
            code(node.origin),
            format!("region {} {region}", node.region),
            if about.is_empty() {
                about
            } else {
                format!("← {about}")
            },
        ]
    });
    print_rows(out, nodes.collect());
    if !body.links.is_empty() {
        out.push_str("links, in written order:\n");
        let links = body.links.iter().map(|link| {
            let fields = joined(&link.fields);
            let of = if fields.is_empty() {
                fields
            } else {
                format!("({fields})")
            };
            [
                format!("n{}→n{}", link.from, link.to),
                format!("{}{of}", link_name(link.kind)),
                code(link.cause),
            ]
        });
        print_rows(out, links.collect());
    }
}

/// What its `links` say about the node `at`: first those that reach it, then those that go out from it.
fn said_of(at: u32, links: &[&Link]) -> String {
    const IN: [LinkKind; 3] = [LinkKind::Inside, LinkKind::Control, LinkKind::Uses];
    const OUT: [LinkKind; 2] = [LinkKind::Control, LinkKind::Raises];
    let mut said: Vec<String> = Vec::new();
    let sides = IN.map(|kind| (kind, "from"));
    for (kind, side) in sides.into_iter().chain(OUT.map(|kind| (kind, "to"))) {
        let mut nodes: Vec<String> = Vec::new();
        for link in links.iter().filter(|link| link.kind == kind) {
            let (this, other) = match side {
                "from" => (link.to, link.from),
                _ => (link.from, link.to),
            };
            let fields = joined(&link.fields);
            let node = if fields.is_empty() {
                format!("n{other}")
            } else {
                format!("n{other}, field {fields}")
            };
            if this == at && !nodes.contains(&node) {
                nodes.push(node);
            }
        }
        if !nodes.is_empty() {
            let between = if kind == LinkKind::Uses {
                "; Uses from "
            } else {
                ", "
            };
            said.push(format!(
                "{} {side} {}",
                link_name(kind),
                nodes.join(between)
            ));
        }
    }
    said.join("; ")
}

fn joined(fields: &[Name]) -> String {
    let fields: Vec<&str> = fields.iter().map(Name::as_str).collect();
    fields.join(".")
}

/// Writes each row on a line, with its cells below those of the row above.
fn print_rows<const CELLS: usize>(out: &mut String, rows: Vec<[String; CELLS]>) {
    let width = |cell: usize| rows.iter().map(|row| row[cell].chars().count()).max();
    let widths: [usize; CELLS] = std::array::from_fn(|cell| width(cell).unwrap_or_default());
    for row in &rows {
        let mut line = String::new();
        for (cell, width) in row.iter().zip(widths) {
            let _ = write!(line, "  {cell:width$}");
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
}

fn kind(kind: &NodeKind) -> String {
    match kind {
        NodeKind::Value(value) => {
            let value = match value {
                ValueNode::Live => "live",
                ValueNode::Const => "const",
                ValueNode::Mut => "mut",
                ValueNode::Derived => "derived",
                ValueNode::Source => "source",
                ValueNode::UrlMut => "url mut",
                ValueNode::LocalMut => "local mut",
            };
            format!("Value({value})")
        }
        NodeKind::Call(Callee::Item(item)) => format!("Call(Item {})", name_of(item)),
        NodeKind::Call(Callee::Unknown) => "Call(Unknown)".to_owned(),
        NodeKind::Part(part) => {
            let part = match part {
                PartKind::Element => "element",
                PartKind::Match => "match",
                PartKind::Text => "text",
            };
            format!("Part({part})")
        }
        NodeKind::Step(StepKind::Raise) => "Step(raise)".to_owned(),
        NodeKind::Sink(SinkKind::Href) => "Sink(href)".to_owned(),
    }
}

/// The name of a declaration, with that of the type in front for one of an `impl`.
fn name_of(item: &ItemKey) -> String {
    let name = match &item.name {
        ItemName::Ident(name) => name.to_string(),
        ItemName::Impl(of) => format!("impl {}", of.type_name()),
        ItemName::Session(name) | ItemName::Test(name) => format!("\"{name}\""),
        ItemName::Setup(at) => format!("setup {at}"),
        ItemName::Sole | ItemName::Missing => item.kind.word().unwrap_or_default().to_owned(),
    };
    if let Some(Container::Impl(of)) = &item.container {
        return format!("{}.{name}", of.type_name());
    }
    name
}

const fn link_name(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Inside => "Inside",
        LinkKind::Control => "Control",
        LinkKind::Uses => "Uses",
        LinkKind::Raises => "Raises",
    }
}

const fn region_name(region: Region) -> &'static str {
    match region {
        Region::Fixed(fixed) => context(fixed),
        Region::Callers => "callers",
    }
}

const fn context(context: Context) -> &'static str {
    match context {
        Context::Pure => "pure",
        Context::Initializer => "initializer",
        Context::Handler => "handler",
        Context::Effect => "effect",
        Context::Foreign => "foreign",
        Context::Server => "server",
        Context::Test => "test",
        Context::Task => "task",
        Context::Worker => "worker",
    }
}
