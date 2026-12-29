//! From a body to the shape of its markup: its elements and the tags of components. What a value
//! shows is in [`value`].

mod value;

use laros_base::{ArenaMap, ItemKey, ItemKind, Name, maybe_grow};
use laros_hir::visit::{BodyVisitor, walk_body, walk_element};
use laros_hir::{
    AssetKind, AttrPrefix, AttrValue, BlockRole, Body, BodyResolution, Element, ElementId, ExprId,
    FileBinding, LocalId, MarkupChild, Resolution, Stmt, ValueKind,
};

use crate::names::NameClass;
use crate::shape::{
    BranchKind, Fill, FillTo, MarkupShape, Origin, ShapeId, ShapeKind, ShapeNode, ShapeOrigins,
    TemplateId,
};

/// What the value of an expression shows where markup stands, by its type. A function counts as
/// what it gives: one of the type `(Todo) => Markup` is [`Inserted::Markup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Inserted {
    Text,
    Markup,
    SafeHtml,
}

/// The attributes that change what the parser builds: their element, their name, and the value
/// they're taken to have when code gives it, which is the one that changes the parse.
const PARSE_ATTRS: &[(&str, &str, &str)] = &[
    // A hidden input may stand directly in a table, and any other is moved out of it.
    ("input", "type", ""),
    // The parser makes such a `<template>` the shadow root of the element around it.
    ("template", "shadowrootmode", "open"),
];

/// Reads the markup of `body`. `inserted` says what each expression shows. One that's in it
/// nowhere, because its type is unknown or it shows nothing, isn't in the shape either: an error
/// about it would only follow from another one.
#[must_use]
pub fn markup_shape(
    body: &Body,
    names: &BodyResolution,
    inserted: &ArenaMap<ExprId, Inserted>,
) -> (MarkupShape, ShapeOrigins) {
    let mut builder = Builder {
        body,
        names,
        inserted,
        constants: constants(body),
        shown: ArenaMap::new(),
        shape: MarkupShape::default(),
        origins: ShapeOrigins::new(),
        read: ArenaMap::new(),
    };
    builder.template(|builder, roots| match body.blocks[body.root].role {
        BlockRole::Markup => builder.block(body.root, roots),
        BlockRole::Value if builder.gives_markup(body.root) => builder.given(body.root, roots),
        BlockRole::Value | BlockRole::Lambda | BlockRole::Unused => {}
    });
    // What's left is markup that nothing shows as far as this body tells, like what a record
    // holds. Each piece is a template of its own.
    walk_body(&mut builder, body);
    (builder.shape, builder.origins)
}

/// The value of each constant of the body.
fn constants(body: &Body) -> ArenaMap<LocalId, ExprId> {
    let mut constants = ArenaMap::new();
    for (_, stmt) in body.stmts.iter() {
        if let Stmt::Value {
            kind: ValueKind::Const | ValueKind::Derived,
            local,
            init: Some(value),
            ..
        } = stmt
        {
            constants.insert(*local, *value);
        }
    }
    constants
}

struct Builder<'a> {
    body: &'a Body,
    names: &'a BodyResolution,
    inserted: &'a ArenaMap<ExprId, Inserted>,
    constants: ArenaMap<LocalId, ExprId>,
    /// The template of each constant and local function whose markup was shown so far.
    shown: ArenaMap<LocalId, TemplateId>,
    shape: MarkupShape,
    origins: ShapeOrigins,
    /// The elements that are in a template already.
    read: ArenaMap<ElementId, ()>,
}

impl BodyVisitor for Builder<'_> {
    fn visit_element(&mut self, body: &Body, id: ElementId) {
        if self.read.get(id).is_none() {
            self.template(|builder, roots| builder.element(id, roots));
        }
        walk_element(self, body, id);
    }
}

/// What the tag of a component shows as.
enum ShownAs {
    /// Its content, where the tag stands.
    Branch(BranchKind),
    Element(&'static str),
    Use(ItemKey),
    /// Nobody knows: the name has an error, or the design leaves open what it renders.
    Unchecked,
}

impl Builder<'_> {
    fn add(&mut self, kind: ShapeKind, children: Vec<ShapeId>, origin: Origin) -> ShapeId {
        let id = self.shape.nodes.alloc(ShapeNode { kind, children });
        self.origins.insert(id, origin);
        id
    }

    /// Adds a template with the nodes that `read` gives, before those it adds itself.
    fn template(&mut self, read: impl FnOnce(&mut Self, &mut Vec<ShapeId>)) -> TemplateId {
        let at = self.shape.templates.len();
        self.shape.templates.push(Vec::new());
        let mut roots = Vec::new();
        read(self, &mut roots);
        self.shape.templates[at] = roots;
        at
    }

    fn element(&mut self, id: ElementId, out: &mut Vec<ShapeId>) {
        maybe_grow(|| {
            self.read.insert(id, ());
            let element = &self.body.elements[id];
            let tag = element.tag.as_str();
            if element.is_component {
                self.component(id, element, out);
            } else if element.tag.is_missing() || matches!(tag, "html" | "body") {
                // A tag with no name has its error. The runtime writes the `<html>` and `<body>`
                // of the root layout, and one written anywhere else is an error of its own.
                self.children(id, element, out);
            } else {
                self.element_named(id, element, element.tag.clone(), out);
            }
        });
    }

    fn element_named(
        &mut self,
        id: ElementId,
        element: &Element,
        name: Name,
        out: &mut Vec<ShapeId>,
    ) {
        let kind = ShapeKind::Element {
            class: NameClass::of(name.as_str()),
            name,
            parse_attrs: parse_attrs(element),
        };
        let mut children = Vec::new();
        self.children(id, element, &mut children);
        out.push(self.add(kind, children, Origin::Element(id)));
    }

    fn component(&mut self, id: ElementId, element: &Element, out: &mut Vec<ShapeId>) {
        let kind = match self.shown_as(id) {
            ShownAs::Branch(kind) => {
                let mut children = Vec::new();
                self.children(id, element, &mut children);
                out.push(self.add(ShapeKind::Branch(kind), children, Origin::Element(id)));
                return;
            }
            ShownAs::Element(name) => {
                return self.element_named(id, element, Name::new(name), out);
            }
            ShownAs::Use(item) => {
                let mut fills = self.attribute_fills(element);
                fills.extend(self.content_fills(id, element));
                ShapeKind::Use { item, fills }
            }
            ShownAs::Unchecked => {
                self.content_fills(id, element);
                ShapeKind::Unchecked
            }
        };
        out.push(self.add(kind, Vec::new(), Origin::Element(id)));
    }

    fn shown_as(&self, id: ElementId) -> ShownAs {
        match self.names.element_resolutions.get(id) {
            // A store renders nothing of its own.
            Some(Resolution::Item(item)) if item.kind == ItemKind::Store => {
                ShownAs::Branch(BranchKind::Store)
            }
            Some(Resolution::Item(item)) => ShownAs::Use(item.clone()),
            Some(Resolution::External(FileBinding::Asset {
                kind: AssetKind::Svg,
                ..
            })) => ShownAs::Element("svg"),
            // API reference → 14.3 Built-in components. What the others render is open there.
            Some(Resolution::Std(std)) => match std.name() {
                "Boundary" => ShownAs::Branch(BranchKind::Boundary),
                "Modal" => ShownAs::Element("dialog"),
                "Image" => ShownAs::Element("img"),
                _ => ShownAs::Unchecked,
            },
            _ => ShownAs::Unchecked,
        }
    }

    /// The markup that a component's attributes hand it.
    fn attribute_fills(&mut self, element: &Element) -> Vec<Fill> {
        let mut fills = Vec::new();
        for attr in &element.attrs {
            if let (AttrPrefix::Plain, AttrValue::Value(value)) = (attr.prefix, &attr.value) {
                fills.extend(self.fill(FillTo::Name(attr.name.clone()), *value));
            }
        }
        fills
    }

    /// What stands between a component's tags, and each `<slot>` there. The component shows them
    /// where it inserts them, so each is a template of its own.
    fn content_fills(&mut self, id: ElementId, element: &Element) -> Vec<Fill> {
        let body = self.body;
        let mut fills = Vec::new();
        let children = element.children.iter().enumerate();
        let (slots, content): (Vec<_>, Vec<_>) =
            children.partition(|(_, child)| slot(body, child).is_some());
        if content.iter().any(|(_, child)| !is_blank(child)) {
            let template = self.template(|builder, roots| {
                for (index, child) in content {
                    builder.child(id, index, child, roots);
                }
            });
            let to = FillTo::Name(Name::new("children"));
            fills.push(Fill { to, template });
        }
        for (_, child) in slots {
            if let Some((id, slot)) = slot(body, child) {
                self.read.insert(id, ());
                let template = self.template(|builder, roots| builder.children(id, slot, roots));
                if let Some(prop) = slot.attrs.first() {
                    let to = FillTo::Name(prop.name.clone());
                    fills.push(Fill { to, template });
                }
            }
        }
        fills
    }

    fn children(&mut self, id: ElementId, element: &Element, out: &mut Vec<ShapeId>) {
        for (index, child) in element.children.iter().enumerate() {
            self.child(id, index, child, out);
        }
    }

    fn child(
        &mut self,
        parent: ElementId,
        index: usize,
        child: &MarkupChild,
        out: &mut Vec<ShapeId>,
    ) {
        match child {
            MarkupChild::Element(id) => self.element(*id, out),
            MarkupChild::Text(_) => {
                let blank = is_blank(child);
                let origin = Origin::Text {
                    parent,
                    child: index,
                };
                out.push(self.add(ShapeKind::Text { blank }, Vec::new(), origin));
            }
            MarkupChild::Insertion(value) => self.value(*value, out),
            MarkupChild::Stmt(stmt) => self.stmt(*stmt, out),
        }
    }
}

/// The `<slot>` that stands there, if it's one.
fn slot<'a>(body: &'a Body, child: &MarkupChild) -> Option<(ElementId, &'a Element)> {
    let MarkupChild::Element(id) = child else {
        return None;
    };
    let element = &body.elements[*id];
    (element.tag.as_str() == "slot").then_some((*id, element))
}

/// Whether it's text that the parser takes for white space, which a non-breaking space isn't.
fn is_blank(child: &MarkupChild) -> bool {
    match child {
        MarkupChild::Text(text) => text.bytes().all(|byte| byte.is_ascii_whitespace()),
        MarkupChild::Element(_) | MarkupChild::Insertion(_) | MarkupChild::Stmt(_) => false,
    }
}

fn parse_attrs(element: &Element) -> Vec<(Name, String)> {
    let mut found = Vec::new();
    for &(tag, name, if_code) in PARSE_ATTRS {
        if element.tag.as_str() != tag {
            continue;
        }
        // The parser keeps the first of two attributes with one name.
        if let Some(attr) = element.attrs.iter().find(|attr| attr.name.as_str() == name) {
            let value = match &attr.value {
                AttrValue::Text(text) => text.clone(),
                AttrValue::Value(_) | AttrValue::TextWithHoles(_) => if_code.to_owned(),
                AttrValue::Bare | AttrValue::Missing => String::new(),
            };
            found.push((attr.name.clone(), value));
        }
    }
    found
}
