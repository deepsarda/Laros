//! Markup element, attribute, and content CST-to-HIR lowering.

use laros_base::Name;
use laros_syntax::{
    SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr,
    ast::{self, AstNode},
};

use crate::literal::{normalize_markup_text, with_line_feeds};

use super::LowerCtx;
use super::model::{
    Attr, AttrPart, AttrPrefix, AttrValue, BlockRole, Element, ElementId, MarkupChild,
};

impl LowerCtx {
    pub(super) fn lower_element(&mut self, elem_node: &SyntaxNode) -> ElementId {
        laros_base::maybe_grow(|| {
            let elem = ast::Element::cast(elem_node.clone());
            let start_tag = elem.as_ref().and_then(ast::Element::start_tag);

            let mut tag = Name::missing();
            let mut self_closing = false;
            let mut attrs = Vec::new();

            if let Some(st) = &start_tag {
                for tok in st
                    .syntax()
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                {
                    if tok.kind() == SyntaxKind::TAG_NAME {
                        tag = Name::new(tok.text());
                    } else if tok.kind() == SyntaxKind::SLASH_GT {
                        self_closing = true;
                    }
                }
                // An attribute's value is no content, so an element in it stands in no `<pre>`.
                self.with_space_kept(false, |ctx| {
                    for attr in st.tag_attributes() {
                        attrs.push(ctx.lower_tag_attribute(&attr));
                    }
                });
            }

            let is_component = tag.is_capitalized();
            let is_pre_or_textarea = matches!(tag.as_str(), "pre" | "textarea");
            let keeps_space = self.keeps_space || is_pre_or_textarea;

            let mut children = Vec::new();
            if let Some(content) = elem.as_ref().and_then(ast::Element::content) {
                children = self.with_space_kept(keeps_space, |ctx| {
                    ctx.lower_content(content.syntax(), is_pre_or_textarea)
                });
            }

            let id = self.body.elements.alloc(Element {
                tag,
                is_component,
                self_closing,
                attrs,
                children,
            });
            self.source_map
                .record_element(id, SyntaxNodePtr::new(elem_node));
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

    fn lower_tag_attribute(&mut self, attr: &ast::TagAttribute) -> Attr {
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
            let mut parts: Vec<AttrPart> = Vec::new();
            let mut has_holes = false;

            for el in val_str.syntax().children_with_tokens() {
                match el {
                    SyntaxElement::Token(tok) => {
                        let Some(piece) = ast::TextPiece::cast(tok) else {
                            continue;
                        };
                        let text = with_line_feeds(piece.value()).into_owned();
                        if let Some(AttrPart::Text(last)) = parts.last_mut() {
                            last.push_str(&text);
                        } else {
                            parts.push(AttrPart::Text(text));
                        }
                    }
                    SyntaxElement::Node(n) if n.kind() == SyntaxKind::INSERTION_EXPR => {
                        has_holes = true;
                        let e = self.lower_insertion_expr(&n, false);
                        parts.push(AttrPart::Hole(e));
                    }
                    SyntaxElement::Node(_) => {}
                }
            }
            if !has_holes {
                let text = match parts.into_iter().next() {
                    Some(AttrPart::Text(s)) => s,
                    Some(AttrPart::Hole(_)) | None => String::new(),
                };
                AttrValue::Text(text)
            } else {
                AttrValue::TextWithHoles(parts)
            }
        } else if let Some(val_hole) = attr.attr_value_hole() {
            // The value is one insertion.
            if let Some(ins) = val_hole.insertion_expr() {
                let e = self.lower_insertion_expr(ins.syntax(), prefix == AttrPrefix::On);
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

    /// What an element holds, in written order. `drops_first_break` is for a `<pre>` or a
    /// `<textarea>`, where one line break straight after the tag doesn't count.
    fn lower_content(
        &mut self,
        content_node: &SyntaxNode,
        drops_first_break: bool,
    ) -> Vec<MarkupChild> {
        // First strip `COMMENT` tokens, decode the escapes, like `\@`, and merge adjacent `MARKUP_TEXT`
        // tokens so whitespace normalization runs on the comment-free stream (Language
        // specification → Markup → Text → Whitespace in text).
        enum RawContentItem {
            Text(String),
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
                    if let Some(RawContentItem::Text(last)) = items.last_mut() {
                        last.push_str(&text);
                    } else {
                        items.push(RawContentItem::Text(text));
                    }
                }
                SyntaxElement::Node(n) => {
                    items.push(RawContentItem::Node(n));
                }
            }
        }

        let total = items.len();
        let mut children = Vec::new();

        for (idx, item) in items.into_iter().enumerate() {
            let at_start = idx == 0;
            let at_end = idx + 1 == total;
            match item {
                RawContentItem::Text(raw) => {
                    let at_start = at_start && (drops_first_break || !self.keeps_space);
                    if let Some(norm) =
                        normalize_markup_text(&raw, at_start, at_end, self.keeps_space)
                    {
                        children.push(MarkupChild::Text(norm));
                    }
                }
                RawContentItem::Node(n) => self.lower_content_node(&n, &mut children),
            }
        }

        children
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
                let e = self.lower_insertion_expr(node, false);
                out.push(MarkupChild::Insertion(e));
            }
            SyntaxKind::ERROR => laros_base::maybe_grow(|| {
                for part in node.children() {
                    self.lower_content_node(&part, out);
                }
            }),
            // `@if`, `@for`, `@match` and `@catch`, and whatever code an error node holds.
            _ => {
                let mut stmts = Vec::new();
                self.lower_stmt_into(node, BlockRole::Markup, &mut stmts);
                out.extend(stmts.into_iter().map(MarkupChild::Stmt));
            }
        }
    }
}
