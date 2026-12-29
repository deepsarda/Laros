//! A template as HTML, with a number on everything in it, so that each piece the parser places can
//! be traced back to what was written.

use std::fmt::Write as _;

use laros_base::{ArenaMap, maybe_grow};
use laros_hir::is_void_element;

use crate::misfits::Markup;
use crate::names::NameClass;
use crate::shape::{ShapeId, ShapeKind};

/// The attribute with an element's number. Nobody can write one with this name, since a name
/// holds no `.` (Language specification → Markup → Attributes).
pub(crate) const NUMBER_ATTR: &str = ".pb";

/// The printed text, and what its numbers stand for, in the order they're printed.
#[derive(Debug, Default)]
pub(crate) struct Printed<'a> {
    pub(crate) text: String,
    pub(crate) items: Vec<Item<'a>>,
}

/// A numbered piece of the text.
#[derive(Debug)]
pub(crate) struct Item<'a> {
    pub(crate) kind: ItemKind<'a>,
    /// The number of the element it's printed in.
    pub(crate) parent: Option<usize>,
    /// The nodes it was printed for: one, or each piece of a run of text, since a browser joins
    /// them. An element of the ancestry has none.
    pub(crate) nodes: Vec<ShapeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ItemKind<'a> {
    Element { name: &'a str, class: NameClass },
    Text,
    Placeholder,
}

impl Printed<'_> {
    /// The numbers of the elements around the item, innermost first.
    pub(crate) fn around(&self, item: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(self.items[item].parent, |&parent| self.items[parent].parent)
    }
}

/// Prints the markup inside its ancestry, without the nodes that are `left_out`.
pub(crate) fn print<'a>(markup: &Markup<'a>, left_out: &ArenaMap<ShapeId, ()>) -> Printed<'a> {
    let mut printer = Printer {
        markup: *markup,
        left_out,
        out: Printed::default(),
        run: None,
    };
    let mut parent = None;
    for name in markup.ancestry.names() {
        let kind = ItemKind::Element {
            name,
            class: NameClass::of(name),
        };
        let number = printer.number(kind, parent, Vec::new());
        printer.open(name, number);
        printer.out.text.push('>');
        parent = Some(number);
    }
    printer.nodes(markup.tops, parent);
    for name in markup.ancestry.names().rev() {
        printer.close(name);
    }
    printer.out
}

struct Printer<'a, 's> {
    markup: Markup<'a>,
    left_out: &'s ArenaMap<ShapeId, ()>,
    out: Printed<'a>,
    /// The run of text that the text printed last belongs to.
    run: Option<usize>,
}

impl<'a> Printer<'a, '_> {
    fn number(&mut self, kind: ItemKind<'a>, parent: Option<usize>, nodes: Vec<ShapeId>) -> usize {
        self.out.items.push(Item {
            kind,
            parent,
            nodes,
        });
        self.out.items.len() - 1
    }

    fn write(&mut self, text: std::fmt::Arguments<'_>) {
        self.out
            .text
            .write_fmt(text)
            .expect("writing to a string never fails");
    }

    /// A start tag up to its attributes.
    fn open(&mut self, name: &str, number: usize) {
        self.run = None;
        self.write(format_args!("<{name} {NUMBER_ATTR}=\"{number}\""));
    }

    fn close(&mut self, name: &str) {
        self.run = None;
        self.write(format_args!("</{name}>"));
    }

    fn nodes(&mut self, nodes: &[ShapeId], parent: Option<usize>) {
        maybe_grow(|| {
            for &id in nodes {
                if !self.left_out.contains(id) {
                    self.node(id, parent);
                }
            }
        });
    }

    fn node(&mut self, id: ShapeId, parent: Option<usize>) {
        let node = &self.markup.shape.nodes[id];
        match &node.kind {
            ShapeKind::Element {
                name,
                class,
                parse_attrs,
            } => {
                let kind = ItemKind::Element {
                    name: name.as_str(),
                    class: *class,
                };
                let number = self.number(kind, parent, vec![id]);
                self.open(name.as_str(), number);
                for (attr, value) in parse_attrs {
                    let value = value.replace('&', "&amp;").replace('"', "&quot;");
                    self.write(format_args!(" {attr}=\"{value}\""));
                }
                self.out.text.push('>');
                if !is_void_element(name.as_str()) {
                    self.nodes(&node.children, Some(number));
                    self.close(name.as_str());
                }
            }
            ShapeKind::Text { blank: true } => self.out.text.push(' '),
            // The quotes are in every number, so that one can be found in text too, where a tag
            // ends up in a `<textarea>`.
            ShapeKind::Text { blank: false } | ShapeKind::TextHole => match self.run {
                Some(run) => self.out.items[run].nodes.push(id),
                None => {
                    let number = self.number(ItemKind::Text, parent, vec![id]);
                    self.write(format_args!("\"{number}\""));
                    self.run = Some(number);
                }
            },
            // A comment stays where it's written, except where a tag becomes text too.
            ShapeKind::Use { .. }
            | ShapeKind::Shown(_)
            | ShapeKind::Insert(_)
            | ShapeKind::Unchecked => {
                let number = self.number(ItemKind::Placeholder, parent, vec![id]);
                self.run = None;
                self.write(format_args!("<!--\"{number}\"-->"));
            }
            ShapeKind::Branch(_) => self.nodes(&node.children, parent),
        }
    }
}
