//! The first place where the parser puts something else than what's written, and which element
//! made it do that.
//!
//! Everything is compared at the moment it's placed, in written order, since the parser may move
//! what fitted once a later tag doesn't (see [`crate::html`]).

use crate::html::{self, Context, Element, Event, NodeId, NodeKind, Tree};
use crate::names::NameClass;
use crate::print::{ItemKind, Printed};

/// What a browser's parser does with a node that doesn't fit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MisfitKind {
    /// It puts elements of its own around it, outermost first: a `<tbody>` around a `<tr>`.
    Added(Vec<String>),
    /// It closes an element around it before it: a `<p>` before a `<div>`.
    Closed,
    /// It moves it in front of the table it's written in.
    Moved,
    /// It drops the tag.
    Dropped,
    /// It reads it as text, as everything in a `<textarea>`.
    Text,
    /// It makes something else of it: an HTML element of a `<circle>` that no `<svg>` is around,
    /// or a shadow root of a `<template>`.
    Kind,
    /// It puts a copy of the chosen `<option>` in place of what's written in it.
    Filled,
}

/// The first difference of a printed template, by the numbers in it.
#[derive(Debug)]
pub(crate) struct Difference {
    pub(crate) kind: MisfitKind,
    /// The item that doesn't fit. If it's [`MisfitKind::Added`], then everything that stands in
    /// the made-up elements with it.
    pub(crate) items: Vec<usize>,
    /// The element that made the parser do it. `None` if there's none around the item, like for a
    /// tag that's dropped everywhere.
    pub(crate) blamed: Option<usize>,
}

pub(crate) fn first_difference(printed: &Printed<'_>) -> Option<Difference> {
    let mut comparison = Comparison {
        printed,
        placed: Vec::new(),
        found: None,
        made_up: None,
    };
    html::parse(&printed.text, Context::Html("body"), |tree, event| {
        comparison.see(tree, event);
    });
    // Nothing came after the last ones that the parser dropped.
    comparison.reach(printed.items.len());
    comparison.found
}

struct Comparison<'a> {
    printed: &'a Printed<'a>,
    /// The node of each item so far. For text it's the text node.
    placed: Vec<NodeId>,
    found: Option<Difference>,
    /// The outermost of the elements that the parser made up around the item that was found.
    made_up: Option<NodeId>,
}

impl Comparison<'_> {
    fn see(&mut self, tree: &Tree, event: Event<'_>) {
        let (node, before_table) = match event {
            Event::Placed { node, before_table }
            | Event::Text {
                node, before_table, ..
            } => (node, before_table),
            Event::ShadowRoot(node) => return self.turned_into(MisfitKind::Kind, tree, node),
            Event::Filled(node) => {
                // The copy goes into an empty one without a loss, so that one fits.
                if number_of(tree, node).is_some_and(|item| self.holds_something(item)) {
                    self.turned_into(MisfitKind::Filled, tree, node);
                }
                return;
            }
        };
        let items = match (event, tree.kind(node)) {
            (Event::Text { text, .. }, _) => numbers_in(text),
            (_, NodeKind::Comment(text)) => numbers_in(text),
            (_, NodeKind::Element(element)) => Vec::from_iter(element.number),
            (_, NodeKind::Document | NodeKind::Text(_)) => Vec::new(),
        };
        for item in items {
            if self.reach(item) {
                self.arrive(tree, item, node, before_table);
            } else {
                self.join_made_up(tree, item, node);
            }
        }
    }

    fn holds_something(&self, item: usize) -> bool {
        let mut items = self.printed.items.iter();
        items.any(|held| held.parent == Some(item))
    }

    /// The parser made something else of an element, whatever is around it.
    fn turned_into(&mut self, kind: MisfitKind, tree: &Tree, node: NodeId) {
        if let Some(item) = number_of(tree, node).filter(|&item| self.reach(item)) {
            self.found(kind, item, Some(item));
        }
    }

    fn found(&mut self, kind: MisfitKind, item: usize, blamed: Option<usize>) {
        let items = vec![item];
        self.found = Some(Difference {
            kind,
            items,
            blamed,
        });
    }

    /// Notes that the parser has come to `item`. One that should have come before it was dropped.
    /// Gives whether everything fits so far.
    fn reach(&mut self, item: usize) -> bool {
        let next = self.placed.len();
        if self.found.is_none() && next < item {
            // The parser drops a `<form>` because of the one around it, whatever is between them.
            let name = self.name(next);
            let mut around = self.printed.around(next);
            let same = around.find(|&around| self.name(around) == name);
            let blamed = same.or(self.printed.items[next].parent);
            self.found(MisfitKind::Dropped, next, blamed);
        }
        self.found.is_none()
    }

    fn arrive(&mut self, tree: &Tree, item: usize, node: NodeId, before_table: bool) {
        self.placed.push(node);
        let printed = self.printed;
        let written = printed.around(item).map(|around| self.placed[around]);
        let is_text = matches!(tree.kind(node), NodeKind::Text(_));
        if is_text && printed.items[item].kind != ItemKind::Text {
            let reads_text = tree.around(node).find_map(|around| number_of(tree, around));
            self.found(MisfitKind::Text, item, reads_text);
        } else if !tree.around(node).eq(written) {
            self.misplaced(tree, item, node, before_table);
        } else if self.is_other_kind(item, tree.element(node).is_some_and(Element::is_svg)) {
            // An element like `<a>` takes after the one around it, so it isn't the cause.
            let mut around = printed.around(item);
            let sets_it = around.find(|&around| self.class(around) != NameClass::Either);
            self.found(MisfitKind::Kind, item, sets_it);
        }
    }

    /// The item is somewhere else than it's written.
    fn misplaced(&mut self, tree: &Tree, item: usize, node: NodeId, before_table: bool) {
        let around: Vec<NodeId> = tree.around(node).collect();
        // The elements between the outermost one and the item were closed with it.
        let written_around = self.printed.around(item);
        let lost = written_around
            .filter(|&it| !around.contains(&self.placed[it]))
            .last();
        if lost.is_some() {
            let kind = if before_table {
                MisfitKind::Moved
            } else {
                MisfitKind::Closed
            };
            return self.found(kind, item, lost);
        }
        let parent = self.printed.items[item].parent;
        let written = parent.map(|parent| self.placed[parent]);
        let made_up = around.iter().position(|&node| Some(node) == written);
        let made_up = &around[..made_up.unwrap_or(around.len())];
        let elements = made_up.iter().rev().filter_map(|&node| tree.element(node));
        let names = elements.map(|element| element.name().to_owned()).collect();
        self.found(MisfitKind::Added(names), item, parent);
        self.made_up = made_up.last().copied();
    }

    /// Two rows written straight in a table both go into one made-up `<tbody>`. That's one mistake,
    /// so the second is set aside with the first.
    fn join_made_up(&mut self, tree: &Tree, item: usize, node: NodeId) {
        if let Some(made_up) = self.made_up
            && let Some(found) = &mut self.found
            && let Some(joins) = self.printed.items.get(item)
            && joins.parent == self.printed.items[found.items[0]].parent
            && tree.around(node).any(|around| around == made_up)
        {
            found.items.push(item);
        }
    }

    fn name(&self, item: usize) -> Option<&str> {
        match self.printed.items[item].kind {
            ItemKind::Element { name, .. } => Some(name),
            ItemKind::Text | ItemKind::Placeholder => None,
        }
    }

    fn class(&self, item: usize) -> NameClass {
        match self.printed.items[item].kind {
            ItemKind::Element { class, .. } => class,
            ItemKind::Text | ItemKind::Placeholder => NameClass::Either,
        }
    }

    fn is_other_kind(&self, item: usize, is_svg: bool) -> bool {
        match self.class(item) {
            NameClass::Html => is_svg,
            NameClass::Svg => !is_svg,
            NameClass::Either => false,
        }
    }
}

fn number_of(tree: &Tree, node: NodeId) -> Option<usize> {
    tree.element(node)?.number
}

/// The numbers that the check printed into `text`, each between quotes.
fn numbers_in(text: &str) -> Vec<usize> {
    let parts = text.split('"');
    parts.filter_map(|part| part.parse().ok()).collect()
}
