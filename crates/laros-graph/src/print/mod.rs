//! The graph as text, for `laros inspect` and the tests.

mod summary;

use std::collections::BTreeMap;
use std::fmt::Write as _;

use laros_base::{Container, ItemKey, ItemName, Name};
use laros_hir::{FileBinding, InnerBodyId};

use crate::body_graph::{
    BodyGraph, BodyId, BodyPlace, Branch, Callee, ItemGraph, Link, LinkEnd, LinkKind, Named,
    NodeKind, Origin, PartKind, Region, SinkKind, StepKind, ValueNode,
};
use crate::contexts::Context;

pub use summary::print_summary;
pub(crate) use summary::{input, term, texts};

/// Writes out the graph of the declaration `item`: a line for each node, with what its links say about it behind the
/// `←`, then one for each link, with the code that made it. `code` gives the code of a node or a link, on one line.
#[must_use]
pub fn print_graph(item: &ItemKey, graph: &ItemGraph, code: impl Fn(Origin) -> String) -> String {
    let names = Names::new(item, graph, &code);
    let mut out = String::new();
    for body in &graph.bodies {
        print_body(&mut out, &names, body, &code);
    }
    out
}

/// What the bodies of an item are called.
struct Names<'a> {
    item: &'a ItemKey,
    /// Those of the bodies inside its block: a function's own name, and for any other one the word that it stands behind,
    /// with its number among them, like `effect 0`.
    inner: Vec<(BodyPlace, String)>,
}

impl<'a> Names<'a> {
    fn new(item: &'a ItemKey, graph: &ItemGraph, code: impl Fn(Origin) -> String) -> Self {
        let nodes = graph.bodies.iter().flat_map(|body| &body.nodes);
        let value_of = |function: InnerBodyId| {
            let value = NodeKind::Value(ValueNode::Function(function));
            nodes.clone().find(|node| node.kind == value)
        };
        // The word that its code begins with.
        let word = |origin: Origin| {
            let code = code(origin);
            let end = code.find(|it: char| !it.is_alphanumeric() && it != ':');
            code[..end.unwrap_or(code.len())].to_owned()
        };
        let mut inner: Vec<(BodyPlace, String)> = Vec::new();
        let mut numbers: BTreeMap<String, u32> = BTreeMap::new();
        for body in &graph.bodies {
            let place = body.id.place;
            let word = match place {
                BodyPlace::Root => continue,
                BodyPlace::Function(function) => match value_of(function).map(|node| node.origin) {
                    Some(origin @ Origin::Local(_)) => {
                        inner.push((place, code(origin)));
                        continue;
                    }
                    _ => "lambda".to_owned(),
                },
                BodyPlace::Effect(stmt) | BodyPlace::Mount(stmt) => word(Origin::Stmt(stmt)),
                BodyPlace::Cleanup(_) => "cleanup".to_owned(),
                BodyPlace::Timer(timer) => word(Origin::Expr(timer)),
                BodyPlace::Event(element, at) => word(Origin::Attr(element, at)),
                BodyPlace::Handed(_) => "handed".to_owned(),
                BodyPlace::AfterResponse(_) => "after response".to_owned(),
            };
            let number = numbers.entry(word.clone()).or_default();
            inner.push((place, format!("{word} {number}")));
            *number += 1;
        }
        Self { item, inner }
    }

    /// The name of the body `place` in its item.
    fn inner(&self, place: BodyPlace) -> &str {
        let known = self.inner.iter().find(|(it, _)| *it == place);
        known.map_or("", |(_, name)| name)
    }

    fn body(&self, id: &BodyId) -> String {
        let item = name_of(&id.item);
        if id.place == BodyPlace::Root || id.item != *self.item {
            item
        } else {
            format!("{item}/{}", self.inner(id.place))
        }
    }

    fn end(&self, end: &LinkEnd) -> String {
        match end {
            LinkEnd::Node(node) => format!("n{node}"),
            LinkEnd::Outer(node) | LinkEnd::Inner(node) => {
                format!("{} n{}", self.body(&node.body), node.index)
            }
            LinkEnd::Body(body) => self.body(body),
        }
    }
}

fn print_body(
    out: &mut String,
    names: &Names<'_>,
    body: &BodyGraph,
    code: &impl Fn(Origin) -> String,
) {
    let mut name = names.body(&body.id);
    if body.id.place == BodyPlace::Root {
        name.push_str(" (root)");
    }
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
        if let LinkEnd::Node(to) = link.to {
            links_of[to as usize].push(link);
        }
        links_of[link.from as usize].push(link);
    }
    let mut regions = (0..).zip(&body.regions).peekable();
    let nodes = (0..).zip(&body.nodes).map(|(at, node)| {
        // A region says its context at its first node.
        let new = regions.next_if(|&(region, _)| region == node.region);
        let region = new.map_or("", |(_, region)| region_name(*region));
        let about = said_of(at, &links_of[at as usize], names);
        [
            format!("n{at}"),
            kind(&node.kind, names, body),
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
            let mut name = link_name(link.kind).to_owned();
            if !link.fields.is_empty() {
                let _ = write!(name, "({})", joined(&link.fields));
            }
            if let LinkKind::Control(branch) = link.kind {
                let _ = match branch {
                    Branch::Then => write!(name, "(then)"),
                    Branch::Else => write!(name, "(else)"),
                    Branch::Row => write!(name, "(row)"),
                    Branch::Arm(at) => write!(name, "(arm {at})"),
                    Branch::Catch => write!(name, "(catch)"),
                };
            }
            name.push_str(marks_of(link));
            [
                format!("n{}→{}", link.from, names.end(&link.to)),
                name,
                code(link.cause),
            ]
        });
        print_rows(out, links.collect());
    }
}

/// What its `links` say about the node `at`: first those that reach it, then those that go out from it.
fn said_of(at: u32, links: &[&Link], names: &Names<'_>) -> String {
    const IN: [&str; 4] = ["Inside", "Control", "Uses", "Argument"];
    const OUT: [&str; 4] = ["Control", "Calls", "Raises", "Writes"];
    let mut said: Vec<String> = Vec::new();
    let sides = IN.map(|name| (name, "from"));
    for (name, side) in sides.into_iter().chain(OUT.map(|name| (name, "to"))) {
        let mut nodes: Vec<String> = Vec::new();
        for link in links.iter().filter(|link| link_name(link.kind) == name) {
            let (is_said, mut node) = match side {
                "from" => (link.to == LinkEnd::Node(at), format!("n{}", link.from)),
                _ => (link.from == at, names.end(&link.to)),
            };
            if !link.fields.is_empty() {
                let _ = write!(node, ", field {}", joined(&link.fields));
            }
            node.push_str(marks_of(link));
            if is_said && !nodes.contains(&node) {
                nodes.push(node);
            }
        }
        if !nodes.is_empty() {
            let reads_fields = matches!(name, "Uses" | "Argument");
            let between = if reads_fields {
                format!("; {name} from ")
            } else {
                ", ".to_owned()
            };
            said.push(format!("{name} {side} {}", nodes.join(&between)));
        }
    }
    said.join("; ")
}

const fn marks_of(link: &Link) -> &'static str {
    match (link.is_awaited, link.is_condition) {
        (false, false) => "",
        (true, false) => ", awaited",
        (false, true) => ", condition",
        (true, true) => ", awaited, condition",
    }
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

fn kind(kind: &NodeKind, names: &Names<'_>, body: &BodyGraph) -> String {
    match kind {
        NodeKind::Value(value) => {
            let value = match value {
                ValueNode::Named(value) => {
                    let named = match value {
                        Named::Item(item) => name_of(item),
                        Named::StoreField(store, name) => format!("{}.{name}", name_of(store)),
                        Named::Env { name, .. } => format!("env.{name}"),
                        Named::Std(value) => value.name().to_owned(),
                        Named::Imported(binding) => import_name(binding).to_owned(),
                    };
                    return format!("Value(named {named})");
                }
                ValueNode::Dom => "dom",
                ValueNode::Param => "param",
                ValueNode::Caught => "caught",
                ValueNode::Live => "live",
                ValueNode::Const => "const",
                ValueNode::Mut => "mut",
                ValueNode::Derived => "derived",
                ValueNode::Source => "source",
                ValueNode::UrlMut => "url mut",
                ValueNode::LocalMut => "local mut",
                ValueNode::Ref => "ref",
                ValueNode::Mount => "mount",
                ValueNode::Captured => "captured",
                ValueNode::Function(_) => "function",
                ValueNode::Result => "result",
            };
            format!("Value({value})")
        }
        NodeKind::Call(callee) => format!("Call({})", callee_name(callee, names, body)),
        NodeKind::Part(part) => {
            let part = match part {
                PartKind::Element => "element",
                PartKind::If => "if",
                PartKind::For => "for",
                PartKind::Match => "match",
                PartKind::Text => "text",
                PartKind::Insertion => "insertion",
                PartKind::Use => "use",
                PartKind::Boundary => "boundary",
            };
            format!("Part({part})")
        }
        NodeKind::Step(StepKind::Assign) => "Step(assign)".to_owned(),
        NodeKind::Step(StepKind::Steer(callee)) => {
            format!("Step({})", callee_name(callee, names, body))
        }
        NodeKind::Step(StepKind::Raise) => "Step(raise)".to_owned(),
        NodeKind::Step(StepKind::NotFound) => "Step(notFound)".to_owned(),
        NodeKind::Sink(SinkKind::Href) => "Sink(href)".to_owned(),
        NodeKind::Sink(SinkKind::Head) => "Sink(head)".to_owned(),
    }
}

fn callee_name(callee: &Callee, names: &Names<'_>, body: &BodyGraph) -> String {
    match callee {
        Callee::Item(item) => format!("Item {}", name_of(item)),
        Callee::Api(function) => format!("Api {}", name_of(function)),
        Callee::BuiltIn(function) => format!("Api {}", function.name()),
        Callee::Imported(binding) => format!("Package {}", import_name(binding)),
        Callee::Package(function) => format!("Package {}", name_of(function)),
        Callee::Inner(function) => format!("Inner {}", names.inner(BodyPlace::Function(*function))),
        Callee::Param(node) if node.body == body.id => format!("Param {}", node.index),
        Callee::Param(node) => format!("Param {} of {}", node.index, names.body(&node.body)),
        Callee::Method { method, .. } => format!("Method {}", name_of(method)),
        Callee::OfStore(store, name) => format!("Store {}.{name}", name_of(store)),
        Callee::Held => "Held".to_owned(),
        Callee::Unknown => "Unknown".to_owned(),
    }
}

/// The name of what an import brings: the one it's shared by, and for a package's default the package's.
fn import_name(binding: &FileBinding) -> &str {
    match binding {
        FileBinding::BindingFileExport { export_name, .. } => export_name.as_str(),
        FileBinding::PackageImport {
            package,
            export_name,
        } => export_name.as_ref().map_or(package, Name::as_str),
        FileBinding::LocalItem(_)
        | FileBinding::ImportedItem(_)
        | FileBinding::ImportedNamespace { .. }
        | FileBinding::Asset { .. }
        | FileBinding::ImportError => "",
    }
}

/// The name of a declaration, with that of the type in front for one of an `impl`.
pub(crate) fn name_of(item: &ItemKey) -> String {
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
        LinkKind::Control(_) => "Control",
        LinkKind::Uses => "Uses",
        LinkKind::Argument => "Argument",
        LinkKind::Calls => "Calls",
        LinkKind::Raises => "Raises",
        LinkKind::Writes => "Writes",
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
