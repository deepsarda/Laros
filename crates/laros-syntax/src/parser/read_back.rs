//! Code that a quick fix writes, read before it's offered. It's put together from the reader's own, which
//! may hold a mistake of another kind, like the `===` in `{a === b}`: a fix that wrote that would be
//! answered with the next error.

use std::sync::Arc;

use laros_diagnostics::NoteId;

use crate::lexer::Mode;
use crate::parser::event::replay;
use crate::parser::{Parser, markup, stmt};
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
    fn attribute_value(&self, written: &str) -> Option<SyntaxNode> {
        let root = self.read_without_errors(&format!("<x a={written}/>"), |p| {
            p.switch_mode(Mode::Content);
            markup::parse_content_until(p, None);
            true
        })?;
        let is_attribute = |node: &SyntaxNode| node.kind() == SyntaxKind::TAG_ATTRIBUTE;
        let value = root.descendants().find(is_attribute)?.children().last()?;
        let is_value = matches!(
            value.kind(),
            SyntaxKind::ATTR_VALUE_STR | SyntaxKind::ATTR_VALUE_HOLE
        );
        let is_whole = usize::from(value.text_range().len()) == written.len();
        (is_value && is_whole).then_some(value)
    }

    /// Whether `code` is right among the statements of a component's body.
    pub(in crate::parser) fn reads_in_body(&self, code: &str) -> bool {
        let read = self.read_without_errors(code, |p| {
            stmt::parse_stmts_of_body(p, NoteId::AComponent);
            let is_whole = p.at_text_end(); // a `}` of its own ends the statements early
            p.consume_eof_trivia();
            is_whole
        });
        read.is_some()
    }

    /// The tree of `text`, which `read` reads and tells whether that's all of it, when nothing in it
    /// has an error.
    fn read_without_errors(
        &self,
        text: &str,
        read: impl FnOnce(&mut Parser<'_>) -> bool,
    ) -> Option<SyntaxNode> {
        // An error in code that's read back is enough to turn it down, so its fix line is never
        // seen. Reading its code back too would double the work with each value inside a value.
        if self.reads_back {
            return None;
        }
        let mut p = Parser::new(self.file(), text, false, None);
        p.reads_back = true;
        let root = p.start();
        let is_whole = read(&mut p);
        root.complete(&mut p, SyntaxKind::SOURCE_FILE);
        let (events, errors) = p.finish();
        if !is_whole || !errors.is_empty() {
            return None;
        }
        let root = SyntaxNode::new_root(Arc::new(GreenRoot::new(replay(text, events))));
        validate(self.file(), &root).is_empty().then_some(root)
    }
}
