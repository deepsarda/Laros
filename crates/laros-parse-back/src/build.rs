//! From a body to the shape of its markup.

use laros_base::{ArenaMap, Name, maybe_grow};
use laros_hir::visit::{BodyVisitor, walk_body, walk_element};
use laros_hir::{
    AttrValue, BlockId, BlockRole, Body, BodyResolution, Element, ElementId, ElseBranch, Expr,
    ExprId, MarkupChild, MatchArmBody, Resolution, Stmt, StmtId,
};

use crate::names::NameClass;
use crate::shape::{
    BranchKind, MarkupShape, Origin, Placeholder, ShapeId, ShapeKind, ShapeNode, ShapeOrigins,
};

/// What an expression inserts where markup stands, by its type.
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

/// Reads the markup of `body`. `inserted` says what each expression inserts. One that's in it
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
        shape: MarkupShape::default(),
        origins: ShapeOrigins::new(),
        read: ArenaMap::new(),
    };
    builder.shape.templates.push(Vec::new());
    if body.blocks[body.root].role == BlockRole::Markup {
        builder.shape.templates[0] = builder.block(body.root);
    }
    // What's left is markup that isn't shown where it's written: what a function returns, a
    // constant's, a prop's. Each piece is a template of its own.
    walk_body(&mut builder, body);
    (builder.shape, builder.origins)
}

struct Builder<'a> {
    body: &'a Body,
    names: &'a BodyResolution,
    inserted: &'a ArenaMap<ExprId, Inserted>,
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

impl Builder<'_> {
    fn add(&mut self, kind: ShapeKind, children: Vec<ShapeId>, origin: Origin) -> ShapeId {
        let id = self.shape.nodes.alloc(ShapeNode { kind, children });
        self.origins.insert(id, origin);
        id
    }

    /// Adds a template with the nodes that `read` gives, before those it adds itself.
    fn template(&mut self, read: impl FnOnce(&mut Self, &mut Vec<ShapeId>)) {
        let at = self.shape.templates.len();
        self.shape.templates.push(Vec::new());
        let mut roots = Vec::new();
        read(self, &mut roots);
        self.shape.templates[at] = roots;
    }

    fn element(&mut self, id: ElementId, out: &mut Vec<ShapeId>) {
        maybe_grow(|| {
            self.read.insert(id, ());
            let body = self.body;
            let element = &body.elements[id];
            let tag = element.tag.as_str();
            let origin = Origin::Element(id);
            if element.is_component {
                let node = self.component(id, element);
                out.push(node);
            } else if element.tag.is_missing() || matches!(tag, "html" | "body") {
                // A tag with no name has its error. The runtime writes the `<html>` and `<body>`
                // of the root layout, and one written anywhere else is an error of its own.
                self.children(id, element, out);
            } else {
                let kind = ShapeKind::Element {
                    name: element.tag.clone(),
                    class: NameClass::of(tag),
                    parse_attrs: parse_attrs(element),
                };
                let mut children = Vec::new();
                self.children(id, element, &mut children);
                let node = self.add(kind, children, origin);
                out.push(node);
            }
        });
    }

    /// A component's tag. What stands between its tags is shown where the component inserts it,
    /// so it's a template of its own, and so is each `<slot>`. A `<Boundary>` shows its content
    /// where it stands itself.
    fn component(&mut self, id: ElementId, element: &Element) -> ShapeId {
        let resolved = self.names.element_resolutions.get(id);
        if matches!(resolved, Some(Resolution::Std(std)) if std.name() == "Boundary") {
            let mut children = Vec::new();
            self.children(id, element, &mut children);
            let kind = ShapeKind::Branch(BranchKind::Boundary);
            return self.add(kind, children, Origin::Element(id));
        }
        let is_slot = |child: &MarkupChild| match child {
            MarkupChild::Element(slot) => self.body.elements[*slot].tag.as_str() == "slot",
            MarkupChild::Text(_) | MarkupChild::Insertion(_) | MarkupChild::Stmt(_) => false,
        };
        let (slots, content): (Vec<_>, Vec<_>) = element
            .children
            .iter()
            .enumerate()
            .partition(|(_, child)| is_slot(child));
        if !content.is_empty() {
            self.template(|builder, roots| {
                for (index, child) in content {
                    builder.child(id, index, child, roots);
                }
            });
        }
        for (_, child) in slots {
            if let MarkupChild::Element(slot) = *child {
                self.read.insert(slot, ());
                let element = &self.body.elements[slot];
                self.template(|builder, roots| builder.children(slot, element, roots));
            }
        }
        let kind = ShapeKind::Placeholder(Placeholder::Use);
        self.add(kind, Vec::new(), Origin::Element(id))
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
            MarkupChild::Text(text) => {
                // The parser's white space, which a non-breaking space isn't.
                let blank = text.bytes().all(|byte| byte.is_ascii_whitespace());
                let origin = Origin::Text {
                    parent,
                    child: index,
                };
                let node = self.add(ShapeKind::Text { blank }, Vec::new(), origin);
                out.push(node);
            }
            MarkupChild::Insertion(value) => self.insertion(*value, out),
            MarkupChild::Stmt(stmt) => self.stmt(*stmt, out),
        }
    }

    /// What a block shows: every statement of one that holds markup, and the last one of a block
    /// that gives a value.
    fn block(&mut self, id: BlockId) -> Vec<ShapeId> {
        let block = &self.body.blocks[id];
        let shown = match block.role {
            BlockRole::Markup => 0,
            BlockRole::Value | BlockRole::Lambda | BlockRole::Unused => {
                block.stmts.len().saturating_sub(1)
            }
        };
        let mut out = Vec::new();
        for &stmt in &block.stmts[shown..] {
            self.stmt(stmt, &mut out);
        }
        out
    }

    fn stmt(&mut self, id: StmtId, out: &mut Vec<ShapeId>) {
        let body = self.body;
        maybe_grow(|| match &body.stmts[id] {
            Stmt::Markup(element) => self.element(*element, out),
            Stmt::Expr(value) => self.insertion(*value, out),
            Stmt::If { .. } => {
                let children = self.if_chain(id);
                self.branch(BranchKind::If, children, Origin::Stmt(id), out);
            }
            Stmt::For { body: row, .. } => {
                let children = self.block(*row);
                self.branch(BranchKind::For, children, Origin::Stmt(id), out);
            }
            Stmt::Catch { block, .. } => out.extend(self.block(*block)),
            Stmt::Value { .. }
            | Stmt::Ref { .. }
            | Stmt::Mount { .. }
            | Stmt::Effect { .. }
            | Stmt::Function(_)
            | Stmt::Assign { .. }
            | Stmt::While { .. }
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::AfterResponse(_)
            | Stmt::Head(_)
            | Stmt::Style(_)
            | Stmt::Assert(_)
            | Stmt::Mock { .. }
            | Stmt::Provide(_)
            | Stmt::Setting { .. }
            | Stmt::EnvDefault { .. }
            | Stmt::Refused(_)
            | Stmt::Missing => {}
        });
    }

    /// The content of an `if`, of each `else if` after it and of its `else`.
    fn if_chain(&mut self, first: StmtId) -> Vec<ShapeId> {
        let mut children = Vec::new();
        let mut next = Some(first);
        while let Some(link) = next.take() {
            if let Stmt::If {
                then_block,
                else_branch,
                ..
            } = &self.body.stmts[link]
            {
                children.extend(self.block(*then_block));
                match else_branch {
                    Some(ElseBranch::Block(block)) => children.extend(self.block(*block)),
                    Some(ElseBranch::ElseIf(stmt)) => next = Some(*stmt),
                    None => {}
                }
            }
        }
        children
    }

    fn branch(
        &mut self,
        kind: BranchKind,
        children: Vec<ShapeId>,
        origin: Origin,
        out: &mut Vec<ShapeId>,
    ) {
        let node = self.add(ShapeKind::Branch(kind), children, origin);
        out.push(node);
    }

    /// A value where markup stands: in `@{ }`, or on a line of its own.
    fn insertion(&mut self, id: ExprId, out: &mut Vec<ShapeId>) {
        let body = self.body;
        let origin = Origin::Expr(id);
        maybe_grow(|| match &body.exprs[id] {
            Expr::Element(element) => self.element(*element, out),
            Expr::If {
                then_expr,
                else_expr,
                ..
            } => {
                let mut children = Vec::new();
                self.insertion(*then_expr, &mut children);
                self.insertion(*else_expr, &mut children);
                self.branch(BranchKind::If, children, origin, out);
            }
            Expr::Match { arms, .. } => {
                let mut children = Vec::new();
                for arm in arms {
                    match arm.body {
                        MatchArmBody::Expr(value) => self.insertion(value, &mut children),
                        MatchArmBody::Block(block) => children.extend(self.block(block)),
                    }
                }
                self.branch(BranchKind::Match, children, origin, out);
            }
            Expr::Block(block) => out.extend(self.block(*block)),
            Expr::Lit(_) | Expr::Str { tag: None, .. } => {
                let node = self.add(ShapeKind::TextHole, Vec::new(), origin);
                out.push(node);
            }
            Expr::Missing
            | Expr::Refused { .. }
            | Expr::Path(_)
            | Expr::Call { .. }
            | Expr::Field { .. }
            | Expr::Index { .. }
            | Expr::ChainEnd(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::Lambda(_)
            | Expr::List(_)
            | Expr::Map(_)
            | Expr::EmptyBraces
            | Expr::Record { .. }
            | Expr::Braces(_)
            | Expr::Str { tag: Some(_), .. }
            | Expr::Timer { .. }
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::SelfValue => {
                let kind = match self.inserted.get(id) {
                    Some(Inserted::Text) => ShapeKind::TextHole,
                    Some(Inserted::Markup) => ShapeKind::Placeholder(Placeholder::Value),
                    Some(Inserted::SafeHtml) => ShapeKind::Placeholder(Placeholder::SafeHtml),
                    None => return,
                };
                let node = self.add(kind, Vec::new(), origin);
                out.push(node);
            }
        });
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
