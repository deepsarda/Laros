//! Code that a fix line shows, read before it's shown. It's written out from the person's own,
//! which may hold a mistake of another kind, like the `===` in `{a === b}`: advice to write that
//! would be answered with the next error. An error that shows such code asks here first, and shows
//! only the form, with a `…` for the code, when that isn't right.

use std::ops::Range;
use std::sync::Arc;

use laros_base::TextRange;
use laros_diagnostics::{MessageLine, NoteId, enough_to_show};

use crate::ast::{AstNode, TagAttribute};
use crate::lexer::Mode;
use crate::parser::event::replay;
use crate::parser::loop_text::{InLaros, Tokens, header_in_laros};
use crate::parser::{Parser, expr, markup, stmt};
use crate::tree::GreenRoot;
use crate::{SyntaxKind, SyntaxNode, validate};

/// What the person has in a header, as a fix line writes it.
pub(in crate::parser) struct ShownHeader {
    pub(in crate::parser) laros: InLaros,
    /// Whether it has Laros's operators in place of another language's. What was wrong with those is
    /// part of the error that shows it.
    pub(in crate::parser) is_rewritten: bool,
}

impl Parser<'_> {
    /// What stands at `header`, after `keyword`, for a fix line, with Laros's operators and quotes. `…`
    /// for one with any other mistake: `is_right` says that none was found in it.
    pub(in crate::parser) fn header_to_show(
        &self,
        keyword: &str,
        header: Range<usize>,
        is_right: bool,
    ) -> ShownHeader {
        let pieces = self.pieces_in(header.clone());
        let tokens = Tokens::of(&pieces).without_extra_close();
        let written = tokens.written();
        let shown = header_in_laros(keyword, tokens).filter(|laros| {
            if laros.code == self.text()[header] {
                is_right
            } else {
                self.kind_of_inserted(&laros.code).is_some()
            }
        });
        let is_rewritten = shown.as_ref().is_some_and(|laros| laros.code != written);
        let mut laros = shown.unwrap_or_else(InLaros::unknown);
        laros.code = enough_to_show(&laros.code).to_owned();
        ShownHeader {
            laros,
            is_rewritten,
        }
    }

    /// [`Self::header_to_show`] of a `header` that may hold any mistake, or `example` where there's none.
    pub(in crate::parser) fn header_or(
        &self,
        keyword: &str,
        header: TextRange,
        example: &str,
    ) -> InLaros {
        if header.is_empty() {
            return example.to_owned().into();
        }
        let is_right = self.kind_of_inserted(&self.text()[header]).is_some();
        self.header_to_show(keyword, header.into(), is_right).laros
    }

    /// Settles whose the mistakes in a `header` are, for the error of another language's word before it,
    /// whose advice has `laros` for what stands there. **The advice of each such word comes through
    /// here, so one rule holds for all of them**:
    ///
    /// - it writes the whole header as Laros does, and is the one error: what's wrong there is part of it;
    /// - or it shows a `…`, which tells nobody what's wrong, so that has errors of its own.
    ///
    /// So whoever reads such a header never does it quietly. It may still be ahead, and is what the
    /// parentheses hold: an error at the `(` would go with it otherwise.
    pub(in crate::parser) fn leave_header_to_word(&mut self, header: TextRange, laros: &InLaros) {
        let is_shown =
            !laros.is_unknown() && laros.code.chars().count() <= MessageLine::Fix.most_chars();
        // What's copied as it stands has no mistake that the advice mends, and an example stands where
        // nothing does.
        if is_shown && !header.is_empty() && laros.code != self.text()[header] {
            self.make_part_of_error([header]);
        }
    }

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

    /// Whether a `!` straight before `code`, a value, is of all of it. Not for one with a mistake.
    pub(in crate::parser) fn takes_not(&self, code: &str) -> bool {
        let kind = self.kind_of_inserted(code);
        kind.is_some_and(|kind| !expr::needs_parens_behind_not(kind))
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

    /// The attributes of a tag that `written` stands in, when nothing in it has an error.
    fn tag_with(&self, written: &str) -> Option<impl Iterator<Item = SyntaxNode>> {
        let root = self.read_without_errors(&format!("<x {written}/>"), |p| {
            p.switch_mode(Mode::Content);
            markup::parse_content_until(p, None);
            true
        })?;
        let is_attribute = |node: &SyntaxNode| node.kind() == SyntaxKind::TAG_ATTRIBUTE;
        let tag = root.descendants().find(is_attribute)?.parent()?;
        Some(tag.children().filter(is_attribute))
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
