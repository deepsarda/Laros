//! Markup in a [`super::Body`]: elements, their attributes and their content.

use laros_base::Name;

use super::{ElementId, ExprId, StmtId};

/// Prefix category of a markup attribute (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrPrefix {
    Plain,
    On,
    Class,
    Style,
}

/// One piece of an attribute string value with `@{ }` holes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttrPart {
    Text(String),
    Hole(ExprId),
}

/// Value form of a markup attribute.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttrValue {
    Bare,
    Text(String),
    TextWithHoles(Vec<AttrPart>),
    Value(ExprId),
    Missing,
}

/// One sorted markup attribute (`on:`, `class:`, `style:`, or plain).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attr {
    pub prefix: AttrPrefix,
    pub name: Name,
    pub value: AttrValue,
}

/// One child inside an HTML/component element's content.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MarkupChild {
    Element(ElementId),
    Text(String),
    Insertion(ExprId),
    Stmt(StmtId),
}

/// One markup element in the `elements` arena (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Element {
    pub tag: Name,
    pub is_component: bool,
    /// Whether a closing tag has its name, `</p>`. An element without one closes itself, or the tag is
    /// missing.
    pub has_closing_tag: bool,
    pub attrs: Vec<Attr>,
    pub children: Vec<MarkupChild>,
}
