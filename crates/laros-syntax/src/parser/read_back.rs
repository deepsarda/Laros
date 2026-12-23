//! Code that a fix line shows, read before it's shown. It's written out from the person's own,
//! which may hold a mistake of another kind, like the `===` in `{a === b}`: advice to write that
//! would be answered with the next error. An error that shows such code asks here first, and shows
//! only the form, with a `…` for the code, when that isn't right.

use std::sync::Arc;

use crate::ast::{AstNode, TagAttribute};
use crate::lexer::Mode;
use crate::parser::event::replay;
use crate::parser::{Parser, markup};
use crate::tree::GreenRoot;
use crate::{SyntaxKind, SyntaxNode, validate};

impl Parser<'_> {
    /// The kind of the value `code` holds, when it can stand in an attribute's `@{ }` without any
    /// error.
    pub(in crate::parser) fn kind_of_inserted(&self, code: &str) -> Option<SyntaxKind> {
        let value = self.attribute_value(&format!("@{{{code}}}"))?;
        let insertion = value.first_child()?;
        // A `}` in the code itself may have closed it early.
        let is_whole = insertion.text_range() == value.text_range();
        let held = insertion.children().last()?.first_child()?;
        is_whole.then(|| held.kind())
    }

    /// The node of `written` as an attribute's value, when it's one without any error.
    pub(in crate::parser) fn attribute_value(&self, written: &str) -> Option<SyntaxNode> {
        let attribute = self.tag_with(&format!("a={written}"))?.next()?;
        let value = attribute.children().last()?;
        let is_value = matches!(
            value.kind(),
            SyntaxKind::ATTR_VALUE_STR | SyntaxKind::ATTR_VALUE_HOLE
        );
        let is_whole = usize::from(value.text_range().len()) == written.len();
        (is_value && is_whole).then_some(value)
    }

    /// The names of the attributes that `written` is, when they have no error.
    pub(in crate::parser) fn attributes_in(&self, written: &str) -> Option<Vec<String>> {
        let attributes = self.tag_with(written)?;
        attributes
            .map(|attribute| {
                let name = TagAttribute::cast(attribute)?.name_token()?;
                Some(name.text().to_owned())
            })
            .collect()
    }

    /// The attributes of a tag that `written` stands in, when nothing in it has an error.
    fn tag_with(&self, written: &str) -> Option<impl Iterator<Item = SyntaxNode>> {
        // An error in code that's read back is enough to turn it down, so its fix line is never
        // seen. Reading its code back too would double the work with each value inside a value.
        if self.reads_back {
            return None;
        }
        let text = format!("<x {written}/>");
        let mut p = Parser::new(self.file(), &text, false, None);
        p.reads_back = true;
        let root = p.start();
        p.switch_mode(Mode::Content);
        markup::parse_content_until(&mut p, None);
        root.complete(&mut p, SyntaxKind::SOURCE_FILE);
        let (events, errors) = p.finish();
        if !errors.is_empty() {
            return None;
        }
        let root = SyntaxNode::new_root(Arc::new(GreenRoot::new(replay(&text, events))));
        if !validate(self.file(), &root).is_empty() {
            return None;
        }
        let is_attribute = |node: &SyntaxNode| node.kind() == SyntaxKind::TAG_ATTRIBUTE;
        let tag = root.descendants().find(is_attribute)?.parent()?;
        Some(tag.children().filter(is_attribute))
    }
}
