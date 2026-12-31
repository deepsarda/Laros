//! What each node of a body adds to the facts by itself (Compiler → 13. The fact engine → Seeds, op by op). Nothing
//! travels along the links yet.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_hir::{
    ContextOp, FileBinding, FileKind, LibraryFile, LibraryOwner, Place, PlaceSet, Runs,
    classify_file_kind,
};
use laros_types::{DeclDb, ItemSignatureKind, Ty, as_async_ty, decl, package_of, saved_file_of};

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, Link, LinkEnd, LinkKind, Named, Node, NodeId,
    NodeKind, Region, StepKind, ValueNode,
};
use crate::contexts::Context;

use super::effects::{Effects, cookies_of};
use super::fails::{self, fails_by_itself};
use super::inputs::{Inputs, reads_of_the_hash};
use super::site::Site;
use super::{Elem, ElemSet, Exclusion, Facts, Op, RunsOnSeed, Written, is_of_db};

/// The facts of each node, in the order of the bodies and the nodes of its [`ItemGraph`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemFacts {
    pub bodies: Vec<Vec<Facts>>,
    /// What's written in front of the item.
    pub written: Written,
    /// Where its code runs, by which a call in it knows whose clock a function reads.
    pub site: Site,
}

/// Works out the facts of every node of `graph`, which is that of `item`. `reads_a_cookie` says it of the block of a provider.
#[must_use]
pub fn facts_of(
    db: &dyn DeclDb,
    item: &ItemKey,
    graph: &ItemGraph,
    reads_a_cookie: &dyn Fn(&ItemKey) -> bool,
) -> ItemFacts {
    let site = Site::of(db, item, graph);
    let effects = Effects::new(db, item);
    let inputs = Inputs::new(db, item, graph, site);
    let bodies = graph.bodies.iter().map(|body| {
        let special = Special::of(graph, body, site);
        let of_the_hash = reads_of_the_hash(body);
        let cookies = cookies_of(body);
        let nodes = (0..).zip(&body.nodes);
        let nodes = nodes.map(|(index, node)| {
            let mut facts = seeds(db, (graph, body), &special, (index, node));
            facts.key.direct = inputs.of((graph, body), &of_the_hash, (index, node));
            if let NodeKind::Call(callee) = &node.kind {
                let does = effects.of_a_call(callee, cookies.get(&index).copied());
                let is_unknown = node.ty == Some(Ty::Unknown);
                let does = does.into_iter().map(|op| (Elem::Own(op), is_unknown));
                let does: ElemSet<Op> = does.collect();
                facts.does.ops.join(&does);
                facts.does.in_request.join(&does);
            }
            facts
        });
        nodes.collect()
    });
    let mut written = Written::of(db, item, reads_a_cookie);
    if graph.is_unfinished {
        written.fails.join(&fails::unknown());
    }
    ItemFacts {
        bodies: bodies.collect(),
        written,
        site,
    }
}

/// What the links of a body say about its nodes. They're read once, since a body has as many links as nodes, or more.
struct Special {
    /// Those that [change state](changing_state).
    changing: BTreeSet<u32>,
    /// Those that are [the value of a `mount`](values_of_a_mount).
    mounted: BTreeSet<u32>,
    /// Those that [use the page](using_the_page).
    using_the_page: BTreeSet<u32>,
}

impl Special {
    fn of(graph: &ItemGraph, body: &BodyGraph, site: Site) -> Self {
        // A client file may use the page anywhere. What counts there is who calls it.
        let using_the_page = if site == Site::Client {
            BTreeSet::new()
        } else {
            using_the_page(body)
        };
        Self {
            changing: changing_state(graph, body),
            mounted: values_of_a_mount(body),
            using_the_page,
        }
    }
}

fn seeds(
    db: &dyn DeclDb,
    (graph, body): (&ItemGraph, &BodyGraph),
    special: &Special,
    (index, node): (u32, &Node),
) -> Facts {
    let is_mounted = special.mounted.contains(&index);
    // What steering a live value takes stands in the library's table: `add.run(id)` starts a run.
    let steers = matches!(node.kind, NodeKind::Step(StepKind::Steer(_)));
    let changes = !steers && special.changing.contains(&index);
    let changes = changes.then_some(ContextOp::State);
    let callee = node.kind.callee();
    let does = callee.and_then(|callee| op_of_a_call(db, (graph, body), callee, node, is_mounted));
    let is_unknown = node.ty == Some(Ty::Unknown);
    let asks = asks_the_visitor(&node.kind).then_some(ContextOp::Asks);
    let uses_the_page = special.using_the_page.contains(&index);
    let uses = uses_the_page.then_some(ContextOp::Dom);
    let ops = changes.into_iter().chain(uses).chain(does).chain(asks);
    let ops: ElemSet<Op> = ops
        .map(|op| (Elem::Own(Op::InContext(op)), is_unknown))
        .collect();
    let mut facts = Facts::default();
    facts.does.ask(&ops);
    if let NodeKind::Call(callee) = &node.kind {
        let fails = || fails_by_itself(db, callee, node, graph.context_of(body, node));
        facts.does.fails = match &node.ty {
            // The value holds its failure.
            Some(ty) if as_async_ty(ty).is_some() => ElemSet::default(),
            Some(ty) if ty.is_live() || is_unknown => fails().through_unknown(),
            Some(_) | None => fails(),
        };
    }
    if let Some((places, because)) = tied_to(db, &node.kind) {
        let excluded = Place::ALL.into_iter().filter(|it| !places.has(*it));
        let excluded = excluded.map(|place| Exclusion {
            place,
            because: because.clone(),
        });
        let excluded = excluded.map(|it| (Elem::Own(it), is_unknown));
        facts.runs_on = excluded.collect();
    }
    facts
}

/// Whether each call of `item` from another file goes to a worker, which only a page can start.
fn runs_in_a_worker(db: &dyn DeclDb, item: &ItemKey) -> bool {
    let signature = db.signature(item);
    matches!(&signature.kind, ItemSignatureKind::Function(sig) if sig.runs == decl::Runs::Worker)
}

/// Whether `function` is one of the module `http`, which has a sibling for the browser, `http.browser`.
fn is_of_http(function: &ItemKey) -> bool {
    let owner = LibraryFile::at(&function.file).map(LibraryFile::owner);
    matches!(owner, Some(LibraryOwner::Std(module)) if module.name() == "http")
}

/// The places that a node of the kind `kind` can run in by itself, if it can't run everywhere, and what ties it to them.
pub(crate) fn tied_to(db: &dyn DeclDb, kind: &NodeKind) -> Option<(PlaceSet, RunsOnSeed)> {
    let on_a_server = |because| (PlaceSet::SERVER, because);
    let callee = match kind {
        NodeKind::Value(ValueNode::Named(Named::Env { config, name })) => {
            let is_public = db.item(config)?.signature.variable(name)?.is_public;
            return (!is_public).then(|| on_a_server(RunsOnSeed::SecretEnv(name.clone())));
        }
        NodeKind::Value(ValueNode::Named(Named::StoreField(..)))
        | NodeKind::Call(Callee::OfStore(..)) => {
            return Some((PlaceSet::PAGE, RunsOnSeed::Store));
        }
        NodeKind::Call(callee) => callee,
        NodeKind::Value(_) | NodeKind::Part(_) | NodeKind::Step(_) | NodeKind::Sink(_) => {
            return None;
        }
    };
    let of_a_package = |function: ItemKey| {
        let places = db.package_places(&function.file);
        let because = RunsOnSeed::Package(function);
        places.is_server_only().then(|| on_a_server(because))
    };
    // What only a test has is an error everywhere else already.
    let of_the_library = |runs: Runs, because| {
        let is_tied = runs.places != PlaceSet::ALL && runs.places != PlaceSet::NONE;
        is_tied.then_some((runs.places, because))
    };
    match callee {
        Callee::Item(item) => {
            let file = classify_file_kind(&item.file).kind;
            let in_a_browser = PlaceSet::PAGE.or(PlaceSet::WORKER);
            // Whether a worker can run it goes by what it uses.
            if file == FileKind::Client {
                return Some((in_a_browser, RunsOnSeed::ClientFile));
            }
            if runs_in_a_worker(db, item) {
                return Some((in_a_browser, RunsOnSeed::WorkerFile));
            }
            // A call of an exposed function only asks a server for its answer.
            let because = if is_of_db(item) {
                RunsOnSeed::DbCall
            } else {
                RunsOnSeed::ServerFile
            };
            (file.is_server_file() && !is_exposed(db, item)).then(|| on_a_server(because))
        }
        Callee::Package(function) => of_a_package(function.clone()),
        Callee::Imported(FileBinding::PackageImport {
            package,
            export_name,
        }) => {
            let name = export_name.clone();
            let name = name.unwrap_or_else(|| Name::new(package_of(package)));
            of_a_package(ItemKey {
                file: saved_file_of(package)?,
                kind: ItemKind::Function,
                name: ItemName::Ident(name),
                nth: 0,
                container: None,
            })
        }
        Callee::Api(key) if is_of_http(key) => of_the_library(Runs::of(key)?, RunsOnSeed::Http),
        Callee::Api(key) => {
            let because = RunsOnSeed::Api(key.name.ident()?.clone());
            of_the_library(Runs::of(key)?, because)
        }
        Callee::BuiltIn(name) => {
            let because = RunsOnSeed::Api(Name::new(name.name()));
            of_the_library(Runs::of_name(*name)?, because)
        }
        Callee::Imported(_)
        | Callee::Inner(_)
        | Callee::OfStore(..)
        | Callee::Param(_)
        | Callee::Method { .. }
        | Callee::Held
        | Callee::Unknown => None,
    }
}

/// The nodes of `body` that name `dom` or an element to read the page. It isn't read where nothing takes the value, as in
/// `on:click=@{dom.window.print}`, or where a function of the library is told which element is meant:
/// `sources.inView(box)`.
fn using_the_page(body: &BodyGraph) -> BTreeSet<u32> {
    let is_dom =
        |link: &&Link| body.nodes[link.from as usize].kind == NodeKind::Value(ValueNode::Dom);
    let reads = body.links.iter().filter(is_dom).filter(|link| {
        let is_told = matches!(
            link.to,
            LinkEnd::Node(to) if matches!(body.nodes[to as usize].kind, NodeKind::Call(Callee::Api(_)))
        );
        !(is_told && link.fields.is_empty())
    });
    reads.map(|link| link.from).collect()
}

/// The nodes of `body` that change state: a variable of the component itself, or a field of a form there.
fn changing_state(graph: &ItemGraph, body: &BodyGraph) -> BTreeSet<u32> {
    let writes = body.links.iter().filter(|it| it.kind == LinkKind::Writes);
    let changes = writes.filter(|link| {
        let changed = match &link.to {
            LinkEnd::Node(there) => NodeId {
                body: body.id.clone(),
                index: *there,
            },
            LinkEnd::Outer(there) => there.clone(),
            LinkEnd::Inner(_) | LinkEnd::Body(_) => return false,
        };
        is_of_a_component(&changed)
            && matches!(
                node_of(graph, &changed).map(|node| &node.kind),
                Some(NodeKind::Value(
                    ValueNode::Mut | ValueNode::UrlMut | ValueNode::LocalMut | ValueNode::Live
                ))
            )
    });
    changes.map(|link| link.from).collect()
}

fn asks_the_visitor(kind: &NodeKind) -> bool {
    let runs = match kind {
        NodeKind::Call(Callee::Api(key)) => Runs::of(key),
        &NodeKind::Call(Callee::BuiltIn(name)) => Runs::of_name(name),
        NodeKind::Call(_)
        | NodeKind::Value(_)
        | NodeKind::Part(_)
        | NodeKind::Step(_)
        | NodeKind::Sink(_) => None,
    };
    runs.is_some_and(|it| it.asks)
}

fn node_of<'a>(graph: &'a ItemGraph, node: &NodeId) -> Option<&'a Node> {
    let mut bodies = graph.bodies.iter();
    let body = bodies.find(|body| body.id == node.body)?;
    body.nodes.get(node.index as usize)
}

/// Whether `node` stands straight in the body of a component, a page, a layout or a store.
pub(super) fn is_of_a_component(node: &NodeId) -> bool {
    node.body.place == BodyPlace::Root && node.body.item.kind.has_component_body()
}

/// What a call of `callee` does that not every context allows. What the project's own functions do comes with their
/// summaries, so here an exposed one is only something that a server answers.
fn op_of_a_call(
    db: &dyn DeclDb,
    (graph, body): (&ItemGraph, &BodyGraph),
    callee: &Callee,
    node: &Node,
    is_mounted: bool,
) -> Option<ContextOp> {
    let region = body.regions[node.region as usize];
    let of_the_library = |runs: Runs| {
        let op = runs.op?;
        // A `mount` may start one that takes time, and its value is there later.
        let is_right = op.takes_time() && is_mounted;
        let is_kept = region == Region::Fixed(Context::Initializer);
        (!is_right).then(|| op.in_a_call(is_kept))
    };
    match callee {
        Callee::Item(item)
            if is_exposed(db, item) || runs_elsewhere(db, item, graph.context_of(body, node)) =>
        {
            Some(if node.ty.as_ref()?.is_live() {
                ContextOp::StartRead
            } else {
                ContextOp::Waits
            })
        }
        Callee::Api(key) => of_the_library(Runs::of(key)?),
        Callee::BuiltIn(name) => of_the_library(Runs::of_name(*name)?),
        // A prop that gives nothing back is there to change something of whoever gave it.
        Callee::Param(prop) if is_of_a_component(prop) => {
            (node.ty == Some(Ty::Void)).then_some(ContextOp::State)
        }
        Callee::Param(_)
        | Callee::Item(_)
        | Callee::Inner(_)
        | Callee::Imported(_)
        | Callee::Package(_)
        | Callee::OfStore(..)
        | Callee::Method { .. }
        | Callee::Held
        | Callee::Unknown => None,
    }
}

/// The nodes that give a live value which is the one of the `mount` that `body` makes, also behind an `if` or a `match`,
/// or which goes into it: `Async.all(a.text(), b.text())`.
fn values_of_a_mount(body: &BodyGraph) -> BTreeSet<u32> {
    let mut found = BTreeSet::new();
    let Some(result) = body.result else {
        return found;
    };
    if !matches!(body.id.place, BodyPlace::Mount(_)) {
        return found;
    }
    let mut made_from: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for link in &body.links {
        let is_whole = link.fields.is_empty() && !link.is_condition;
        let ty = body.nodes[link.from as usize].ty.as_ref();
        if let LinkEnd::Node(to) = link.to
            && link.kind == LinkKind::Uses
            && is_whole
            && ty.is_some_and(Ty::is_live)
        {
            made_from.entry(to).or_default().push(link.from);
        }
    }
    let mut next = vec![result];
    while let Some(made) = next.pop() {
        let parts = made_from.remove(&made).unwrap_or_default();
        next.extend(parts.into_iter().filter(|&part| found.insert(part)));
    }
    found
}

/// Whether `item` is a function that a server runs and the browser may call.
pub(crate) fn is_exposed(db: &dyn DeclDb, item: &ItemKey) -> bool {
    let signature = db.signature(item);
    matches!(&signature.kind, ItemSignatureKind::Function(sig) if sig.runs == decl::Runs::Exposed)
}

/// Whether a call of `item` from code in the context `from` runs in another place: on the server, or in a worker. Its
/// answer comes from there, and what it does there is no business of the code around the call.
pub(crate) fn runs_elsewhere(db: &dyn DeclDb, item: &ItemKey, from: Option<Context>) -> bool {
    let signature = db.signature(item);
    let ItemSignatureKind::Function(sig) = &signature.kind else {
        return false;
    };
    match sig.runs {
        decl::Runs::Exposed => !matches!(from, Some(Context::Server | Context::Test)),
        decl::Runs::Worker => !matches!(from, Some(Context::Worker | Context::Test)),
        decl::Runs::Server
        | decl::Runs::Caller
        | decl::Runs::Library
        | decl::Runs::Foreign { .. } => false,
    }
}
