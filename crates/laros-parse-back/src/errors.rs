//! What the errors say of a misfit, by what stands in what. What the parser does with it only fills in the
//! sentence.

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{H003, H004, H005, H006};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, BodyRef, Change, Diagnostic, Edit, Message, NoteId, Place,
};
use laros_hir::Body;

use crate::ancestry::{Around, natural_of};
use crate::compare::MisfitKind;
use crate::fits::{FitMisfit, Unfit};
use crate::misfits::Misfit;
use crate::names::NameClass;
use crate::shape::{BranchKind, MarkupShape, Origin, ShapeId, ShapeKind, ShapeOrigins};

/// The markup of a body beside what it was written as.
#[derive(Debug, Clone, Copy)]
pub struct WrittenMarkup<'a> {
    pub at: &'a BodyRef,
    pub body: &'a Body,
    pub shape: &'a MarkupShape,
    pub origins: &'a ShapeOrigins,
}

/// Something that doesn't fit, and the element that can't hold it.
struct Clash<'a> {
    kind: &'a MisfitKind,
    /// Where the error goes, first of all.
    nodes: &'a [ShapeId],
    /// The element or the text itself, which can be in the component that the first node uses.
    thing: &'a ShapeKind,
    unfit: Option<&'a Unfit>,
    /// `None` if nothing around it matters.
    blamed: Option<&'a Around>,
    around: NoteId,
}

impl WrittenMarkup<'_> {
    /// The error for a misfit inside one piece of markup.
    #[must_use]
    pub fn error_inside(&self, misfit: &Misfit) -> Diagnostic {
        let first = misfit.nodes[0];
        let blamed = (misfit.blamed != first).then(|| Around {
            name: self.name_of(misfit.blamed),
            written_in: None,
        });
        self.error(&Clash {
            kind: &misfit.kind,
            nodes: &misfit.nodes,
            thing: &self.shape.nodes[first].kind,
            unfit: None,
            blamed: blamed.as_ref(),
            around: NoteId::AroundIt,
        })
    }

    /// The error for a misfit where two pieces of markup meet.
    #[must_use]
    pub fn error_between(&self, misfit: &FitMisfit) -> Diagnostic {
        let unfit = misfit.unfit.as_ref();
        let around = if misfit.blamed.written_in.is_some() {
            NoteId::PutsItIn
        } else if unfit.is_some() {
            NoteId::AroundIt
        } else {
            NoteId::ThatShowsIt
        };
        let written = &self.shape.nodes[misfit.nodes[0]].kind;
        self.error(&Clash {
            kind: &misfit.kind,
            nodes: &misfit.nodes,
            thing: unfit.map_or(written, |unfit| &unfit.node),
            unfit,
            blamed: Some(&misfit.blamed),
            around,
        })
    }

    fn error(&self, clash: &Clash<'_>) -> Diagnostic {
        let message = self.message(clash);
        let node = match self.origins.get(clash.nodes[0]) {
            // The error is about what the tag names, and not about all that's in it.
            Some(&Origin::Element(id)) => BodyNode::ElementName(id.into_raw()),
            Some(&Origin::Text { parent, child }) => BodyNode::Text {
                element: parent.into_raw(),
                child: u32::try_from(child).unwrap_or(u32::MAX),
            },
            Some(&Origin::Expr(id)) => BodyNode::Expr(id.into_raw()),
            Some(&Origin::Stmt(id)) => BodyNode::Stmt(id.into_raw()),
            None => unreachable!("every node of a shape has an origin"),
        };
        let mut error = Diagnostic::new(message, self.anchor(node));
        if matches!(clash.kind, MisfitKind::Added(made_up) if made_up == &["tbody"]) {
            error.edit = self.tbody_around(clash.nodes);
        }
        error
    }

    fn message(&self, clash: &Clash<'_>) -> Message {
        let (what, it) = (self.what(clash), self.it(clash.nodes[0]));
        let (name, class) = if let ShapeKind::Element { name, class, .. } = clash.thing {
            (name.as_str(), Some(*class))
        } else {
            ("", None)
        };
        let blamed = clash.blamed.map_or("", |blamed| blamed.name.as_str());
        let tag = blamed.to_owned();
        let around = clash.blamed.map_or(it.clone(), |blamed| {
            let written_in = blamed.written_in.as_ref().map(declared);
            clash
                .around
                .with([blamed.name.clone()].into_iter().chain(written_in))
        });
        let does = match clash.kind {
            MisfitKind::Added(made_up) => {
                return if made_up.iter().any(|made_up| made_up == "tr") {
                    H005::Cells { what }.into()
                } else if !made_up.iter().any(|made_up| made_up == "tbody") {
                    H005::Columns { what }.into()
                } else if self.is_in_a_loop(clash.nodes[0]) {
                    H005::RowsOfALoop { what }.into()
                } else {
                    H005::Rows { what }.into()
                };
            }
            MisfitKind::Moved => return H003::Table { what, around, it }.into(),
            MisfitKind::Text => {
                return H003::OnlyText {
                    what,
                    around,
                    it,
                    tag,
                }
                .into();
            }
            MisfitKind::Filled => return H006::SelectedContent { it }.into(),
            MisfitKind::Closed => NoteId::EndsTheOuterOne,
            MisfitKind::Dropped => NoteId::LeavesOutItsTag,
            MisfitKind::Kind => NoteId::HidesIt,
        };
        if is_one_kind(name, blamed) {
            H003::OneInAnother { what, around, does }.into()
        } else if blamed == "p" {
            self.in_a_paragraph(clash, what, around, it)
        } else if name == "image" {
            H006::Image { what }.into()
        } else if name == "template" && *clash.kind == MisfitKind::Kind {
            H006::ShadowRoot { what }.into()
        } else if class == Some(NameClass::Svg) {
            H004::DrawingPart { what }.into()
        } else if blamed == "svg" || *clash.kind == MisfitKind::Kind {
            H003::Drawing {
                what,
                around,
                does,
                it,
            }
            .into()
        } else if *clash.kind == MisfitKind::Closed {
            H003::AnythingElse {
                what,
                around,
                does,
                it,
                tag,
            }
            .into()
        } else if !natural_of(name).is_empty() {
            H004::TablePart { what }.into()
        } else {
            H006::AnythingElse { what }.into()
        }
    }

    fn in_a_paragraph(&self, clash: &Clash<'_>, what: Arg, around: Arg, it: Arg) -> Message {
        let written_in = clash.blamed.and_then(|blamed| blamed.written_in.as_ref());
        let paragraph = match written_in {
            Some(item) => NoteId::TheElementIn.with([Name::new("p"), declared(item)]),
            None => NoteId::TheElement.with(["p"]),
        };
        if clash.unfit.is_some_and(|unfit| unfit.at_top) {
            H003::ParagraphAroundAUse {
                what,
                around,
                paragraph,
                component: self.name_of(clash.nodes[0]),
            }
            .into()
        } else {
            H003::Paragraph {
                what,
                around,
                it,
                paragraph,
            }
            .into()
        }
    }

    /// What doesn't fit, at the start of a sentence.
    fn what(&self, clash: &Clash<'_>) -> Arg {
        let first = clash.nodes[0];
        let thing = if let ShapeKind::Element { name, .. } = clash.thing {
            NoteId::Element.with([name.clone()])
        } else {
            NoteId::AText.into()
        };
        let used = self.name_of(first);
        if let Some(unfit) = clash.unfit {
            return match &unfit.written_in {
                Some(item) => NoteId::GetsFrom.with([thing, used.into(), declared(item).into()]),
                None if unfit.at_top => NoteId::StartsWith.with([thing, used.into()]),
                None => NoteId::Holds.with([thing, used.into()]),
            };
        }
        match self.origins.get(first) {
            // A built-in component that shows as an element, like the `<dialog>` of a `<Modal>`.
            Some(&Origin::Element(id))
                if self.body.elements[id].is_component
                    && matches!(clash.thing, ShapeKind::Element { .. }) =>
            {
                NoteId::StartsWith.with([thing, used.into()])
            }
            Some(Origin::Element(_)) => NoteId::ThisElement.with([used]),
            Some(Origin::Text { .. }) => NoteId::ThisText.into(),
            Some(Origin::Expr(_) | Origin::Stmt(_)) | None => NoteId::ThisInsertedValue.into(),
        }
    }

    /// What stands at `node`, in the middle of a sentence.
    fn it(&self, node: ShapeId) -> Arg {
        // A layout shows a page as a value, but nobody would call it that.
        if let ShapeKind::Use { item, .. } = &self.shape.nodes[node].kind
            && matches!(item.kind, ItemKind::Page | ItemKind::Layout)
        {
            return NoteId::Quoted.with([declared(item)]);
        }
        match self.origins.get(node) {
            Some(Origin::Element(_)) => NoteId::TheElement.with([self.name_of(node)]),
            Some(Origin::Text { .. }) => NoteId::TheText.into(),
            Some(Origin::Expr(_) | Origin::Stmt(_)) | None => NoteId::TheValue.into(),
        }
    }

    /// The name that's written at `node`: a tag's, or that of a function which gives markup.
    fn name_of(&self, node: ShapeId) -> Name {
        match (self.origins.get(node), &self.shape.nodes[node].kind) {
            (Some(&Origin::Element(id)), _) => self.body.elements[id].tag.clone(),
            (_, ShapeKind::Use { item, .. }) => declared(item),
            _ => Name::missing(),
        }
    }

    fn anchor(&self, node: BodyNode) -> Anchor {
        Anchor::Body {
            body: self.at.clone(),
            node,
        }
    }

    /// Writes a `<tbody>` around the rows `nodes` of a table. If they come from an `@for`, an `@if` or
    /// an `@match`, it goes around all of that. `None` where they stand in no table of this body, or in a value.
    fn tbody_around(&self, nodes: &[ShapeId]) -> Option<Edit> {
        let (first, last) = (*nodes.first()?, *nodes.last()?);
        let mut tables = self.shape.nodes.iter().filter_map(|(_, node)| {
            let is_table =
                matches!(&node.kind, ShapeKind::Element { name, .. } if name.as_str() == "table");
            is_table.then_some(&node.children)
        });
        let holding = |children: &[ShapeId], row| {
            let mut children = children.iter().copied();
            children.find(|&child| self.shows(child, row))
        };
        let (first, last) = tables
            .find_map(|children| Some((holding(children, first)?, holding(children, last)?)))?;
        let change = |at, place, text: &str| {
            let node = match self.origins.get(at)? {
                Origin::Element(id) => BodyNode::Element(id.into_raw()),
                Origin::Stmt(id) => BodyNode::Stmt(id.into_raw()),
                Origin::Text { .. } | Origin::Expr(_) => return None,
            };
            let (at, text) = (self.anchor(node), text.to_owned());
            Some(Change::Text { at, place, text })
        };
        Some(Edit {
            changes: Box::new([
                change(first, Place::Before, "<tbody>")?,
                change(last, Place::After, "</tbody>")?,
            ]),
            // A browser builds the same table with it.
            safe: true,
        })
    }

    /// Whether `node` stands where `around` does: it's that, or in one of its branches.
    fn shows(&self, around: ShapeId, node: ShapeId) -> bool {
        let shape = &self.shape.nodes[around];
        around == node
            || matches!(shape.kind, ShapeKind::Branch(_))
                && shape.children.iter().any(|&child| self.shows(child, node))
    }

    fn is_in_a_loop(&self, node: ShapeId) -> bool {
        let mut nodes = self.shape.nodes.iter();
        nodes.any(|(id, around)| {
            around.kind == ShapeKind::Branch(BranchKind::For) && self.shows(id, node)
        })
    }
}

/// The name of a component, or of a function that gives markup.
fn declared(item: &ItemKey) -> Name {
    item.name.ident().cloned().unwrap_or_else(Name::missing)
}

/// Whether the two are the same for a browser, like two links, or two headings of any size.
fn is_one_kind(name: &str, other: &str) -> bool {
    const KINDS: &[&[&str]] = &[&["h1", "h2", "h3", "h4", "h5", "h6"], &["dt", "dd"]];
    let is_kind = |kind: &&[&str]| kind.contains(&name) && kind.contains(&other);
    name == other || KINDS.iter().any(is_kind)
}
