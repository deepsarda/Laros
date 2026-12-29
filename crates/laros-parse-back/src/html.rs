//! A browser's HTML parser: html5ever, which nothing else in the compiler names (Technology we
//! reuse → Rules for reused tools, rule 2), and the tree it builds.
//!
//! The parser moves nodes after it has placed them. So the tree at the end doesn't always say
//! which tag made it do that: in `<a><div>text <a>more</a></div></a>` it's the inner `<a>` that
//! ends the outer one, and the `<div>` that moves. [`parse`] tells of each node when it's placed.

use std::borrow::Cow;
use std::cell::{Ref, RefCell};

use html5ever::interface::{ElementFlags, NodeOrText, TreeSink};
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::tree_builder::{QuirksMode, TreeBuilderOpts};
use html5ever::{
    Attribute, LocalName, ParseOpts, QualName, local_name, ns, parse_document, parse_fragment,
};

use crate::print::NUMBER_ATTR;

/// Where the text stands that's parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context<'a> {
    /// It's a whole document.
    Document,
    /// It's in this HTML element.
    Html(&'a str),
    /// It's in this SVG element.
    Svg(&'a str),
    /// It's in this MathML element.
    MathMl(&'a str),
}

/// The place of a node in its [`Tree`].
pub type NodeId = usize;

#[derive(Debug)]
pub struct Tree {
    nodes: Vec<Node>,
}

#[derive(Debug)]
struct Node {
    kind: NodeKind,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    was_placed: bool,
}

#[derive(Debug)]
pub enum NodeKind {
    Document,
    Element(Element),
    Text(String),
    Comment(String),
}

#[derive(Debug)]
pub struct Element {
    name: QualName,
    /// The number that the check printed on it. An element that the parser made up has none, and
    /// neither has a copy that it made of another one.
    pub number: Option<usize>,
}

impl Element {
    /// The name, in the case that the parser gives it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name.local
    }

    #[must_use]
    pub fn namespace(&self) -> &str {
        &self.name.ns
    }

    #[must_use]
    pub fn is_svg(&self) -> bool {
        self.name.ns == ns!(svg)
    }
}

impl Tree {
    /// The document, which every other node of the tree stands in.
    pub const DOCUMENT: NodeId = 0;

    #[must_use]
    pub fn kind(&self, node: NodeId) -> &NodeKind {
        &self.nodes[node].kind
    }

    #[must_use]
    pub fn element(&self, node: NodeId) -> Option<&Element> {
        match self.kind(node) {
            NodeKind::Element(element) => Some(element),
            NodeKind::Document | NodeKind::Text(_) | NodeKind::Comment(_) => None,
        }
    }

    #[must_use]
    pub fn children(&self, node: NodeId) -> &[NodeId] {
        &self.nodes[node].children
    }

    /// The nodes around `node`, innermost first, without the document and its `<html>`.
    pub fn around(&self, node: NodeId) -> impl Iterator<Item = NodeId> {
        std::iter::successors(self.nodes[node].parent, |&parent| self.nodes[parent].parent)
            .take_while(|&around| {
                self.nodes[around]
                    .parent
                    .is_some_and(|p| p != Self::DOCUMENT)
            })
    }

    fn unlink(&mut self, node: NodeId) {
        if let Some(parent) = self.nodes[node].parent.take() {
            self.nodes[parent].children.retain(|&child| child != node);
        }
    }

    /// Puts the node in its place. Gives whether it had one before.
    fn link(&mut self, node: NodeId, parent: NodeId, at: usize) -> bool {
        self.nodes[parent].children.insert(at, node);
        self.nodes[node].parent = Some(parent);
        std::mem::replace(&mut self.nodes[node].was_placed, true)
    }
}

/// What the parser does with a node, told right after it did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event<'t> {
    /// An element or a comment is in the tree for the first time.
    Placed {
        node: NodeId,
        /// Whether it can't stand in the table it's written in, and was put in front of it.
        before_table: bool,
    },
    /// `text` was added to a text node. Text can come in pieces, though none ends in a number that
    /// the check printed: only a white space or a character like `<` parts them.
    Text {
        node: NodeId,
        text: &'t str,
        before_table: bool,
    },
    /// This `<template>` became the shadow root of the element around it, and isn't in the tree.
    ShadowRoot(NodeId),
    /// A copy of the chosen `<option>`'s content replaced what this `<selectedcontent>` holds. The
    /// tree doesn't hold the copy.
    Filled(NodeId),
}

/// Parses `text` as a browser does with scripts on, and hands each event to `watch`, with the
/// tree as it is then. The parser's own errors aren't told: they include a missing doctype, and
/// the trees decide.
pub fn parse(text: &str, context: Context<'_>, watch: impl FnMut(&Tree, Event<'_>)) -> Tree {
    let opts = ParseOpts {
        tree_builder: TreeBuilderOpts {
            scripting_enabled: true,
            // Every page starts with `<!DOCTYPE html>`. Without it, a `<table>` closes no `<p>`.
            quirks_mode: QuirksMode::NoQuirks,
            ..Default::default()
        },
        ..Default::default()
    };
    let sink = PbSink {
        tree: RefCell::new(Tree {
            nodes: vec![Node::new(NodeKind::Document)],
        }),
        state: RefCell::default(),
        watch: RefCell::new(watch),
    };
    let (namespace, name) = match context {
        Context::Document => return parse_document(sink, opts).one(text),
        Context::Html(name) => (ns!(html), name),
        Context::Svg(name) => (ns!(svg), name),
        Context::MathMl(name) => (ns!(mathml), name),
    };
    let name = QualName::new(None, namespace, LocalName::from(name));
    parse_fragment(sink, opts, name, Vec::new(), true).one(text)
}

impl Node {
    fn new(kind: NodeKind) -> Self {
        Self {
            kind,
            parent: None,
            children: Vec::new(),
            was_placed: false,
        }
    }
}

/// The parser's view of a [`Tree`], which it builds through this.
struct PbSink<W> {
    tree: RefCell<Tree>,
    state: RefCell<State>,
    watch: RefCell<W>,
}

#[derive(Default)]
struct State {
    /// One more than the highest number so far. The numbers of the text rise, so an element with
    /// a lower one is a copy.
    next_number: usize,
    selected_contents: Vec<NodeId>,
    /// The MathML elements that hold HTML: each `<annotation-xml>` whose `encoding` says so.
    html_in_math: Vec<NodeId>,
}

impl<W: FnMut(&Tree, Event<'_>)> PbSink<W> {
    fn add(&self, kind: NodeKind) -> NodeId {
        let nodes = &mut self.tree.borrow_mut().nodes;
        nodes.push(Node::new(kind));
        nodes.len() - 1
    }

    fn tell(&self, event: Event<'_>) {
        (self.watch.borrow_mut())(&self.tree.borrow(), event);
    }

    fn put(&self, child: NodeOrText<NodeId>, parent: NodeId, at: usize, before_table: bool) {
        match child {
            NodeOrText::AppendNode(node) => {
                let was_placed = self.tree.borrow_mut().link(node, parent, at);
                if !was_placed {
                    self.tell(Event::Placed { node, before_table });
                }
            }
            NodeOrText::AppendText(text) => {
                let node = self.put_text(&text, parent, at);
                self.tell(Event::Text {
                    node,
                    text: &text,
                    before_table,
                });
            }
        }
    }

    /// Adds text to the text node in front of its place, or puts a new one there.
    fn put_text(&self, text: &str, parent: NodeId, at: usize) -> NodeId {
        let tree = &mut *self.tree.borrow_mut();
        if let Some(&in_front) = tree.nodes[parent].children[..at].last()
            && let NodeKind::Text(known) = &mut tree.nodes[in_front].kind
        {
            known.push_str(text);
            return in_front;
        }
        let node = tree.nodes.len();
        tree.nodes.push(Node::new(NodeKind::Text(text.to_owned())));
        tree.link(node, parent, at);
        node
    }

    fn put_before(&self, sibling: NodeId, child: NodeOrText<NodeId>, before_table: bool) {
        // The parser may move a node that's in the tree already.
        if let NodeOrText::AppendNode(node) = child {
            self.tree.borrow_mut().unlink(node);
        }
        let place = {
            let tree = self.tree.borrow();
            tree.nodes[sibling].parent.and_then(|parent| {
                let siblings = &tree.nodes[parent].children;
                Some((parent, siblings.iter().position(|&node| node == sibling)?))
            })
        };
        if let Some((parent, at)) = place {
            self.put(child, parent, at, before_table);
        }
    }

    fn put_last(&self, parent: NodeId, child: NodeOrText<NodeId>, before_table: bool) {
        let at = self.tree.borrow().nodes[parent].children.len();
        self.put(child, parent, at, before_table);
    }

    fn nearest_select(&self, node: NodeId) -> Option<NodeId> {
        let tree = self.tree.borrow();
        tree.around(node).find(|&around| {
            let element = tree.element(around);
            element.is_some_and(|element| element.name.local == local_name!("select"))
        })
    }
}

impl<W: FnMut(&Tree, Event<'_>)> TreeSink for PbSink<W> {
    type Handle = NodeId;
    type Output = Tree;
    type ElemName<'a>
        = Ref<'a, QualName>
    where
        Self: 'a;

    fn finish(self) -> Tree {
        self.tree.into_inner()
    }

    fn parse_error(&self, _: Cow<'static, str>) {}

    fn get_document(&self) -> NodeId {
        Tree::DOCUMENT
    }

    fn elem_name<'a>(&'a self, node: &'a NodeId) -> Ref<'a, QualName> {
        Ref::map(self.tree.borrow(), |tree| {
            let element = tree.element(*node);
            &element
                .expect("the parser asks only for an element's name")
                .name
        })
    }

    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, flags: ElementFlags) -> NodeId {
        let is_selected_content = name.local == local_name!("selectedcontent");
        let written = attrs.iter().find(|attr| &*attr.name.local == NUMBER_ATTR);
        let written = written.and_then(|attr| attr.value.parse::<usize>().ok());
        let state = &mut *self.state.borrow_mut();
        let number = written.filter(|&number| number >= state.next_number);
        if let Some(number) = number {
            state.next_number = number + 1;
        }
        let node = self.add(NodeKind::Element(Element { name, number }));
        if is_selected_content {
            state.selected_contents.push(node);
        }
        if flags.mathml_annotation_xml_integration_point {
            state.html_in_math.push(node);
        }
        node
    }

    fn create_comment(&self, text: StrTendril) -> NodeId {
        self.add(NodeKind::Comment(text.to_string()))
    }

    /// HTML has none: the parser makes a comment of `<?…>`.
    fn create_pi(&self, target: StrTendril, data: StrTendril) -> NodeId {
        self.add(NodeKind::Comment(format!("?{target} {data}")))
    }

    fn append(&self, parent: &NodeId, child: NodeOrText<NodeId>) {
        self.put_last(*parent, child, false);
    }

    fn append_before_sibling(&self, sibling: &NodeId, child: NodeOrText<NodeId>) {
        self.put_before(*sibling, child, false);
    }

    /// How the parser puts what can't stand in a table in front of it.
    fn append_based_on_parent_node(
        &self,
        table: &NodeId,
        before_it: &NodeId,
        child: NodeOrText<NodeId>,
    ) {
        if self.tree.borrow().nodes[*table].parent.is_some() {
            self.put_before(*table, child, true);
        } else {
            self.put_last(*before_it, child, true);
        }
    }

    fn append_doctype_to_document(&self, _: StrTendril, _: StrTendril, _: StrTendril) {}

    /// The content of a `<template>` is compared as its children.
    fn get_template_contents(&self, template: &NodeId) -> NodeId {
        *template
    }

    fn same_node(&self, a: &NodeId, b: &NodeId) -> bool {
        a == b
    }

    fn set_quirks_mode(&self, _: QuirksMode) {}

    fn add_attrs_if_missing(&self, _: &NodeId, _: Vec<Attribute>) {}

    fn remove_from_parent(&self, node: &NodeId) {
        self.tree.borrow_mut().unlink(*node);
    }

    fn reparent_children(&self, from: &NodeId, to: &NodeId) {
        let mut tree = self.tree.borrow_mut();
        let moved = std::mem::take(&mut tree.nodes[*from].children);
        for &child in &moved {
            tree.nodes[child].parent = Some(*to);
        }
        tree.nodes[*to].children.extend(moved);
    }

    fn is_mathml_annotation_xml_integration_point(&self, node: &NodeId) -> bool {
        self.state.borrow().html_in_math.contains(node)
    }

    fn attach_declarative_shadow(&self, _: &NodeId, template: &NodeId, _: &[Attribute]) -> bool {
        self.tell(Event::ShadowRoot(*template));
        true
    }

    /// A browser does this for the chosen option only. Which one that is can change while the page
    /// is open, so the check takes each for the chosen one.
    fn maybe_clone_an_option_into_selectedcontent(&self, option: &NodeId) {
        let select = self.nearest_select(*option);
        let filled = self.state.borrow().selected_contents.clone();
        for node in filled {
            if select.is_some() && self.nearest_select(node) == select {
                self.tell(Event::Filled(node));
            }
        }
    }
}
