//! Markup element, attribute, and content CST-to-HIR lowering.

use laros_base::{Name, TextRange, TextSize};
use laros_syntax::{
    SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken,
    ast::{self, AstNode},
};

use crate::item_tree::refused_names;
use crate::literal::{normalize_markup_text, with_line_feeds};

use super::LowerCtx;
use super::lower_shared::parts_of;
use super::model::{
    Attr, AttrPrefix, AttrValue, BlockRole, Element, ElementId, MarkupChild, StrPart,
};

impl LowerCtx {
    pub(super) fn lower_element(&mut self, elem_node: &SyntaxNode) -> ElementId {
        laros_base::maybe_grow(|| {
            let elem = ast::Element::cast(elem_node.clone());
            let start_tag = elem.as_ref().and_then(ast::Element::start_tag);

            let mut tag = Name::missing();
            let mut name_at = None;
            let mut attrs = Vec::new();
            let mut attr_names = Vec::new();

            if let Some(st) = &start_tag {
                if let Some(name) = st.name_token() {
                    tag = Name::new(name.text());
                    name_at = Some(name.text_range());
                }
                // An attribute's value is no content, so an element in it stands in no `<pre>`.
                self.with_space_kept(false, |ctx| {
                    for attr in parts_of(st.syntax()) {
                        let name = attr.as_ref().and_then(ast::TagAttribute::name_token);
                        attr_names.push(name.map(|token| token.text_range()));
                        attrs.push(ctx.lower_tag_attribute(attr));
                    }
                });
            }

            let is_component = tag.is_capitalized();
            let is_pre_or_textarea = matches!(tag.as_str(), "pre" | "textarea");
            let keeps_space = self.keeps_space || is_pre_or_textarea;

            let (mut children, mut texts) = (Vec::new(), Vec::new());
            if let Some(content) = elem.as_ref().and_then(ast::Element::content) {
                (children, texts) = self.with_space_kept(keeps_space, |ctx| {
                    ctx.lower_content(content.syntax(), is_pre_or_textarea)
                });
            }

            let end_tag = elem.as_ref().and_then(ast::Element::end_tag);
            let id = self.body.elements.alloc(Element {
                tag,
                is_component,
                has_closing_tag: end_tag.is_some_and(|end| end.name_token().is_some()),
                attrs,
                children,
            });
            self.source_map
                .record_element(id, SyntaxNodePtr::new(elem_node), name_at, attr_names);
            for (child, range) in texts {
                self.source_map.record_text(id, child, range);
            }
            id
        })
    }

    /// Runs `lower` with the text of every element it lowers kept exactly as written, or not:
    /// see [`LowerCtx::keeps_space`].
    fn with_space_kept<T>(&mut self, keeps_space: bool, lower: impl FnOnce(&mut Self) -> T) -> T {
        let around = std::mem::replace(&mut self.keeps_space, keeps_space);
        let lowered = lower(self);
        self.keeps_space = around;
        lowered
    }

    fn lower_tag_attribute(&mut self, attr: Option<ast::TagAttribute>) -> Attr {
        let Some(attr) = attr else {
            return Attr {
                prefix: AttrPrefix::Plain,
                name: Name::missing(),
                value: AttrValue::Missing,
            };
        };
        // The attribute's prefix (plain, `on:`, `class:`, `style:`) and its name after it.
        let (prefix, name) = match attr.name_token() {
            Some(token) => {
                let (prefix, rest) = ast::AttrPrefix::split(token.text());
                let prefix = match prefix {
                    ast::AttrPrefix::Plain => AttrPrefix::Plain,
                    ast::AttrPrefix::On => AttrPrefix::On,
                    ast::AttrPrefix::Class => AttrPrefix::Class,
                    ast::AttrPrefix::Style => AttrPrefix::Style,
                };
                (prefix, Name::new(rest))
            }
            None => (AttrPrefix::Plain, Name::missing()),
        };

        // Lower the attribute value, which can be a string with optional holes, a single hole, or
        // missing.
        let value = if !attr.has_eq() {
            AttrValue::Bare
        } else if let Some(val_str) = attr.attr_value_str() {
            // Lower the string value, which may contain holes (insertion expressions) and escapes, like
            // `\@`.
            let mut parts: Vec<StrPart> = Vec::new();
            let mut has_holes = false;

            for el in val_str.syntax().children_with_tokens() {
                match el {
                    SyntaxElement::Token(tok) => {
                        let Some(piece) = ast::TextPiece::cast(tok) else {
                            continue;
                        };
                        let text = with_line_feeds(piece.value()).into_owned();
                        if let Some(StrPart::Text(last)) = parts.last_mut() {
                            last.push_str(&text);
                        } else {
                            parts.push(StrPart::Text(text));
                        }
                    }
                    SyntaxElement::Node(n) if n.kind() == SyntaxKind::INSERTION_EXPR => {
                        has_holes = true;
                        let e = self.lower_insertion_expr(&n);
                        parts.push(StrPart::Interp(e));
                    }
                    SyntaxElement::Node(_) => {}
                }
            }
            if !has_holes {
                let text = match parts.into_iter().next() {
                    Some(StrPart::Text(s)) => s,
                    Some(StrPart::Interp(_)) | None => String::new(),
                };
                AttrValue::Text(text)
            } else {
                AttrValue::TextWithHoles(parts)
            }
        } else if let Some(val_hole) = attr.attr_value_hole() {
            // The value is one insertion.
            if let Some(ins) = val_hole.insertion_expr() {
                let e = self.lower_insertion_expr(ins.syntax());
                AttrValue::Value(e)
            } else {
                AttrValue::Missing
            }
        } else {
            AttrValue::Missing
        };

        Attr {
            prefix,
            name,
            value,
        }
    }

    /// What an element holds, in written order, and where each text among it stands. `drops_first_break` is for a `<pre>` or a
    /// `<textarea>`, where one line break straight after the tag doesn't count.
    fn lower_content(
        &mut self,
        content_node: &SyntaxNode,
        drops_first_break: bool,
    ) -> (Vec<MarkupChild>, Vec<(u32, TextRange)>) {
        // First strip `COMMENT` tokens, decode the escapes, like `\@`, and merge adjacent `MARKUP_TEXT`
        // tokens so whitespace normalization runs on the comment-free stream (Language
        // specification → Markup → Text → Whitespace in text).
        enum RawContentItem {
            Text(String, Option<TextRange>),
            Node(SyntaxNode),
        }

        let mut items: Vec<RawContentItem> = Vec::new();
        for el in content_node.children_with_tokens() {
            match el {
                SyntaxElement::Token(tok) => {
                    // A comment, or any token but text, drops out.
                    let Some(piece) = ast::TextPiece::cast(tok) else {
                        continue;
                    };
                    let text = with_line_feeds(piece.value()).into_owned();
                    let words = words_of(piece.syntax());
                    if let Some(RawContentItem::Text(last, range)) = items.last_mut() {
                        last.push_str(&text);
                        *range = match (*range, words) {
                            (Some(before), Some(words)) => Some(before.cover(words)),
                            (before, words) => before.or(words),
                        };
                    } else {
                        items.push(RawContentItem::Text(text, words));
                    }
                }
                SyntaxElement::Node(n) => {
                    items.push(RawContentItem::Node(n));
                }
            }
        }

        let total = items.len();
        let (mut children, mut texts) = (Vec::new(), Vec::new());

        for (idx, item) in items.into_iter().enumerate() {
            let at_start = idx == 0;
            let at_end = idx + 1 == total;
            match item {
                RawContentItem::Text(raw, range) => {
                    let at_start = at_start && (drops_first_break || !self.keeps_space);
                    if let Some(norm) =
                        normalize_markup_text(&raw, at_start, at_end, self.keeps_space)
                    {
                        let child = u32::try_from(children.len()).unwrap_or(u32::MAX);
                        texts.extend(range.map(|range| (child, range)));
                        children.push(MarkupChild::Text(norm));
                    }
                }
                RawContentItem::Node(n) => self.lower_content_node(&n, &mut children),
            }
        }

        (children, texts)
    }

    /// What a node of an element's content makes there. An error node is transparent: each part
    /// it holds makes what it would on its own (Compiler → 4. Error nodes, rule 1), so an
    /// `@else` that follows no `@if` still gives the body its block.
    fn lower_content_node(&mut self, node: &SyntaxNode, out: &mut Vec<MarkupChild>) {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "every other node is a statement of the content, as in a block"
        )]
        match node.kind() {
            SyntaxKind::ELEMENT => {
                let el = self.lower_element(node);
                out.push(MarkupChild::Element(el));
            }
            SyntaxKind::INSERTION_EXPR => {
                let e = self.lower_insertion_expr(node);
                out.push(MarkupChild::Insertion(e));
            }
            SyntaxKind::ERROR if refused_names(node).next().is_none() => {
                laros_base::maybe_grow(|| {
                    for part in node.children() {
                        self.lower_content_node(&part, out);
                    }
                })
            }
            // `@if`, `@for`, `@match` and `@catch`, and whatever code an error node holds.
            _ => {
                let mut stmts = Vec::new();
                self.lower_stmt_into(node, BlockRole::Markup, &mut stmts);
                out.extend(stmts.into_iter().map(MarkupChild::Stmt));
            }
        }
    }
}

/// Where the words of a text stand, without the white space around them. `None` if it has none.
fn words_of(text: &SyntaxToken) -> Option<TextRange> {
    let (all, range) = (text.text(), text.text_range());
    let words = all.trim_ascii();
    let before = all.len() - all.trim_ascii_start().len();
    let start = range.start() + TextSize::try_from(before).ok()?;
    let len = TextSize::try_from(words.len()).ok()?;
    (!words.is_empty()).then(|| TextRange::at(start, len))
}
