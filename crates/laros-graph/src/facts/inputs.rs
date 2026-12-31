//! Which inputs a node reads by itself (Compiler → 13. The fact engine → Key, Seeds). Each sits on the one node that
//! reads it, and goes on from there along the links.

use std::collections::{BTreeSet, HashMap};

use laros_base::{ItemKey, ItemKind, Name};
use laros_hir::{ContextOp, RouteSegment, Runs, StdId, ValueKind};
use laros_types::{DeclDb, ItemSignatureKind, Ty, TypeDeclKind, TypeDefId};

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, Named, Node, NodeId, NodeKind, Origin, Region,
    ValueNode,
};

use crate::contexts::Context;

use super::seeds::{is_exposed, is_of_a_component, runs_elsewhere};
use super::site::Site;
use super::{BrowserInput, Elem, ElemSet, Input, StateRef};

/// What the inputs of a declaration's nodes are read off.
pub(super) struct Inputs<'a> {
    db: &'a dyn DeclDb,
    item: &'a ItemKey,
    site: Site,
    /// The name of each value that the block keeps, by its node there. Only those that somebody asks for.
    names: HashMap<u32, Name>,
}

impl<'a> Inputs<'a> {
    pub(super) fn new(
        db: &'a dyn DeclDb,
        item: &'a ItemKey,
        graph: &ItemGraph,
        site: Site,
    ) -> Self {
        Self {
            db,
            item,
            site,
            names: names_of_state(db, item, graph).unwrap_or_default(),
        }
    }

    /// What the node `index` of `body` reads, whose [reads of the hash](reads_of_the_hash) are `of_the_hash`.
    pub(super) fn of(
        &self,
        (graph, body): (&ItemGraph, &BodyGraph),
        of_the_hash: &BTreeSet<u32>,
        (index, node): (u32, &Node),
    ) -> ElemSet<Input> {
        let region = body.regions[node.region as usize];
        let inputs = match &node.kind {
            NodeKind::Value(ValueNode::Named(named)) => {
                self.of_a_name(named, of_the_hash.contains(&index))
            }
            NodeKind::Value(value) => self.of_a_value(value, body, (index, node)),
            NodeKind::Call(callee) => {
                let from = graph.context_of(body, node);
                let input = self.of_a_call(callee, &node.ty, (region, from));
                input.into_iter().collect()
            }
            NodeKind::Part(_) | NodeKind::Step(_) | NodeKind::Sink(_) => Vec::new(),
        };
        let inputs = inputs.into_iter();
        inputs.map(|input| (Elem::Own(input), false)).collect()
    }

    /// What a value of the block itself is, before what it's made from.
    fn of_a_value(
        &self,
        value: &ValueNode,
        body: &BodyGraph,
        (index, node): (u32, &Node),
    ) -> Vec<Input> {
        let at = NodeId {
            body: body.id.clone(),
            index,
        };
        // A `mut` that a function has for itself is a step on the way to what it gives.
        let kept = is_of_a_component(&at)
            .then(|| self.kept(&at, node))
            .flatten();
        match value {
            ValueNode::Param => self.of_a_param(body, (index, node)).into_iter().collect(),
            ValueNode::Mut => kept.map(Input::State).into_iter().collect(),
            ValueNode::LocalMut => kept.map(Input::Saved).into_iter().collect(),
            ValueNode::UrlMut => {
                let name = self.names.get(&index).cloned();
                let later = kept.map(Input::State);
                name.map(Input::Url).into_iter().chain(later).collect()
            }
            ValueNode::Source | ValueNode::Mount => {
                let of_the_browser = kept.map(BrowserInput::Value);
                of_the_browser.map(Input::Browser).into_iter().collect()
            }
            ValueNode::Live
            | ValueNode::Const
            | ValueNode::Derived
            | ValueNode::Ref
            | ValueNode::Caught
            | ValueNode::Captured
            | ValueNode::Function(_)
            | ValueNode::Result
            | ValueNode::Named(_)
            | ValueNode::Dom => Vec::new(),
        }
    }

    /// How other code calls the value that the block keeps in `node`.
    fn kept(&self, at: &NodeId, node: &Node) -> Option<StateRef> {
        if self.item.kind == ItemKind::Store {
            let name = self.names.get(&at.index)?.clone();
            return Some(StateRef::StoreField(self.item.clone(), name));
        }
        if let Origin::Local(local) = node.origin {
            Some(StateRef::Local(local))
        } else {
            None
        }
    }

    /// A piece of the address, for the parameter of a page or a layout that a folder like `[id]` fills, and the request
    /// itself for the function of a raw route.
    fn of_a_param(&self, body: &BodyGraph, (index, node): (u32, &Node)) -> Option<Input> {
        if body.id.place != BodyPlace::Root {
            return None;
        }
        if matches!(&node.ty, Some(Ty::Adt(ty)) if ty.def == TypeDefId::Std(StdId::REQUEST)) {
            return Some(Input::Request);
        }
        let signature = self.db.signature(self.item);
        let (ItemSignatureKind::Page(sig) | ItemSignatureKind::Layout(sig)) = &signature.kind
        else {
            return None;
        };
        let name = &sig.params.get(index as usize)?.name;
        let folders = RouteSegment::of_file(&self.item.file);
        let mut folders = folders.iter();
        let is_filled = folders.any(|folder| folder.param() == Some(name));
        is_filled.then(|| Input::Url(name.clone()))
    }

    /// What the name `named` from outside of the declaration stands for.
    fn of_a_name(&self, named: &Named, reads_the_hash: bool) -> Vec<Input> {
        let input = match named {
            Named::Item(item) => self.of_an_item(item),
            Named::StoreField(store, name) => return self.of_a_store(store, name),
            Named::Env { config, name } => {
                let config = self.db.item(config);
                let variable = config.as_ref().and_then(|it| it.signature.variable(name));
                let is_public = variable.is_some_and(|it| it.is_public);
                (!is_public).then_some(Input::Environment)
            }
            // It's what a cookie of the request says.
            Named::Std(StdId::SESSION) => Some(Input::Request),
            Named::Std(StdId::LOCATION) => {
                let hash = reads_the_hash.then_some(Input::Browser(BrowserInput::Hash));
                return [Input::Path].into_iter().chain(hash).collect();
            }
            Named::Std(_) | Named::Imported(_) => None,
        };
        input.into_iter().collect()
    }

    /// A provided value goes by its type. A cookie is a piece of the request, and content is a piece of the build.
    fn of_an_item(&self, item: &ItemKey) -> Option<Input> {
        match item.kind {
            ItemKind::Record | ItemKind::Union | ItemKind::Newtype | ItemKind::Interface => {
                let of = TypeDefId::Item(item.clone());
                let who = self.db.signed_in().for_a_guest(&Ty::adt(of.clone(), []));
                Some(if who.is_some() {
                    Input::Identity(of)
                } else {
                    Input::Provided(of)
                })
            }
            ItemKind::Cookie | ItemKind::Session => Some(Input::Request),
            ItemKind::Function
            | ItemKind::Component
            | ItemKind::Page
            | ItemKind::Layout
            | ItemKind::Store
            | ItemKind::Impl
            | ItemKind::Collection
            | ItemKind::Tag
            | ItemKind::Metric
            | ItemKind::Config
            | ItemKind::Tokens
            | ItemKind::Theme
            | ItemKind::Test
            | ItemKind::Constant
            | ItemKind::Setup => None,
        }
    }

    /// What the value `name` of `store` is for other code.
    fn of_a_store(&self, store: &ItemKey, name: &Name) -> Vec<Input> {
        let decl = self.db.type_decl(store);
        let Some(TypeDeclKind::Store { values, .. }) = decl.as_ref().map(|decl| &decl.kind) else {
            return Vec::new();
        };
        let Some(value) = values.iter().find(|value| value.name == *name) else {
            return Vec::new();
        };
        let kept = StateRef::StoreField(store.clone(), name.clone());
        match value.kind {
            ValueKind::Const if !value.ty.is_live() => Vec::new(),
            // The store knows what these are made from. Here it counts that they change.
            ValueKind::Const | ValueKind::Mut | ValueKind::Derived => vec![Input::State(kept)],
            ValueKind::UrlMut => vec![Input::Url(name.clone()), Input::State(kept)],
            ValueKind::LocalMut => vec![Input::Saved(kept)],
            ValueKind::Source => vec![Input::Browser(BrowserInput::Value(kept))],
        }
    }

    /// What a call of `callee` in `region`, whose context is `from`, gives that only its place knows. What a function of
    /// the project reads comes with its summary.
    fn of_a_call(
        &self,
        callee: &Callee,
        ty: &Option<Ty>,
        (region, from): (Region, Option<Context>),
    ) -> Option<Input> {
        let answer = Input::Browser(BrowserInput::Answer);
        let of_the_library = |runs: Runs| {
            let ambient = runs.reads.and_then(|it| self.site.input(it, region));
            // One that takes time gets its value from the browser, unless a server calls it. `sleep(1s)` gives none.
            let gives = *ty != Some(Ty::Void) && !self.site.is_server();
            let waits = runs.op.is_some_and(ContextOp::takes_time);
            ambient.or((waits && gives).then_some(answer.clone()))
        };
        match callee {
            Callee::Api(key) => of_the_library(Runs::of(key)?),
            Callee::BuiltIn(name) => of_the_library(Runs::of_name(*name)?),
            Callee::Item(item) => {
                let is_of_a_worker =
                    runs_elsewhere(self.db, item, from) && !is_exposed(self.db, item);
                is_of_a_worker.then_some(answer)
            }
            Callee::Imported(_)
            | Callee::Package(_)
            | Callee::Inner(_)
            | Callee::OfStore(..)
            | Callee::Param(_)
            | Callee::Method { .. }
            | Callee::Held
            | Callee::Unknown => None,
        }
    }
}

/// The nodes of `body` that read more of the address than its path, which a server doesn't know: `Location.hash`.
pub(super) fn reads_of_the_hash(body: &BodyGraph) -> BTreeSet<u32> {
    let location = NodeKind::Value(ValueNode::Named(Named::Std(StdId::LOCATION)));
    let reads = body.links.iter().filter(|link| {
        let field = link.fields.first().map(Name::as_str);
        body.nodes[link.from as usize].kind == location && field != Some("path")
    });
    reads.map(|link| link.from).collect()
}

/// The names of the values that change in the block of `item`, each by its node: all of a store, since other code reads
/// them by it, and the `url` fields of anything else. A block has them straight in it, so the nodes of one kind stand in
/// the order of the declared values.
fn names_of_state(
    db: &dyn DeclDb,
    item: &ItemKey,
    graph: &ItemGraph,
) -> Option<HashMap<u32, Name>> {
    let block = graph.bodies.first()?;
    let kinds: &[(ValueNode, ValueKind)] = if item.kind == ItemKind::Store {
        &[
            (ValueNode::Mut, ValueKind::Mut),
            (ValueNode::LocalMut, ValueKind::LocalMut),
            (ValueNode::UrlMut, ValueKind::UrlMut),
            (ValueNode::Source, ValueKind::Source),
        ]
    } else {
        &[(ValueNode::UrlMut, ValueKind::UrlMut)]
    };
    let nodes_of = |kind: &ValueNode| {
        let kind = NodeKind::Value(kind.clone());
        let nodes = (0..).zip(&block.nodes);
        let nodes = nodes.filter(move |(_, node)| node.kind == kind);
        nodes.map(|(index, _)| index)
    };
    // Only what has such a value asks for its declaration.
    if kinds
        .iter()
        .all(|(node, _)| nodes_of(node).next().is_none())
    {
        return None;
    }
    let decl = db.type_decl(item)?;
    let TypeDeclKind::Store { values, .. } = &decl.kind else {
        return None;
    };
    let names = kinds.iter().flat_map(|(node, kind)| {
        let values = values
            .iter()
            .filter(|it| it.kind == *kind && !it.ty.is_live());
        nodes_of(node).zip(values.map(|value| value.name.clone()))
    });
    Some(names.collect())
}
