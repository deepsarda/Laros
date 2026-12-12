//! Markup element, attribute, and content CST-to-HIR lowering.

use laros_base::Name;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr};

use crate::literal::normalize_markup_text;

use super::LowerCtx;
use super::model::{
    Attr, AttrPart, AttrPrefix, AttrValue, BlockRole, Element, ElementId, MarkupChild,
};

impl LowerCtx {
    pub(super) fn lower_element(&mut self, elem_node: &SyntaxNode) -> ElementId {
        self.lower_element_with_ws(elem_node, false)
    }

    fn lower_element_with_ws(
        &mut self,
        elem_node: &SyntaxNode,
        inherited_preserve_ws: bool,
    ) -> ElementId {
        laros_base::maybe_grow(|| {
            let start_tag = elem_node
                .children()
                .find(|c| c.kind() == SyntaxKind::START_TAG);

            let mut tag = Name::missing();
            let mut self_closing = false;
            let mut attrs = Vec::new();

            if let Some(st) = &start_tag {
                for tok in st
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                {
                    if tok.kind() == SyntaxKind::TAG_NAME {
                        tag = Name::new(tok.text());
                    } else if tok.kind() == SyntaxKind::SLASH_GT {
                        self_closing = true;
                    }
                }
                for attr_node in st
                    .children()
                    .filter(|c| c.kind() == SyntaxKind::TAG_ATTRIBUTE)
                {
                    attrs.push(self.lower_tag_attribute(&attr_node));
                }
            }

            let is_component = tag.is_capitalized();
            let is_pre_or_textarea = matches!(tag.as_str(), "pre" | "textarea");
            let preserve_ws = inherited_preserve_ws || is_pre_or_textarea;

            let mut children = Vec::new();
            if let Some(content) = elem_node
                .children()
                .find(|c| c.kind() == SyntaxKind::CONTENT)
            {
                children = self.lower_content(&content, preserve_ws, is_pre_or_textarea);
            }

            let id = self.elements.alloc(Element {
                tag,
                is_component,
                self_closing,
                attrs,
                children,
            });
            self.source_map
                .element_map
                .insert(id, SyntaxNodePtr::new(elem_node));
            id
        })
    }

    fn lower_tag_attribute(&mut self, attr_node: &SyntaxNode) -> Attr {
        let raw_name = attr_node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .find(|t| t.kind() == SyntaxKind::ATTR_NAME)
            .map(|t| t.text().to_owned())
            .unwrap_or_else(|| String::from("<missing>"));

        let (prefix, name) = if let Some(rest) = raw_name.strip_prefix("on:") {
            (AttrPrefix::On, Name::new(rest))
        } else if let Some(rest) = raw_name.strip_prefix("class:") {
            (AttrPrefix::Class, Name::new(rest))
        } else if let Some(rest) = raw_name.strip_prefix("style:") {
            (AttrPrefix::Style, Name::new(rest))
        } else {
            (AttrPrefix::Plain, Name::from(raw_name))
        };

        let has_eq = attr_node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|t| t.kind() == SyntaxKind::EQ);

        let value = if !has_eq {
            AttrValue::Bare
        } else if let Some(val_str) = attr_node
            .children()
            .find(|c| c.kind() == SyntaxKind::ATTR_VALUE_STR)
        {
            let mut parts: Vec<AttrPart> = Vec::new();
            let mut has_holes = false;
            for el in val_str.children_with_tokens() {
                match el {
                    SyntaxElement::Token(tok) if tok.kind() == SyntaxKind::ATTR_TEXT => {
                        // Decode `@@` escape emitted as a 2-byte `ATTR_TEXT` token -> `"@"`.
                        let piece = if tok.text() == "@@" { "@" } else { tok.text() };
                        if let Some(AttrPart::Text(last)) = parts.last_mut() {
                            last.push_str(piece);
                        } else {
                            parts.push(AttrPart::Text(piece.to_owned()));
                        }
                    }
                    SyntaxElement::Node(n) if n.kind() == SyntaxKind::INSERTION_EXPR => {
                        has_holes = true;
                        let e = self.lower_insertion_expr(&n, false);
                        parts.push(AttrPart::Hole(e));
                    }
                    _ => {}
                }
            }
            if !has_holes {
                let text = match parts.into_iter().next() {
                    Some(AttrPart::Text(s)) => s,
                    _ => String::new(),
                };
                AttrValue::Text(text)
            } else {
                AttrValue::TextWithHoles(parts)
            }
        } else if let Some(val_hole) = attr_node
            .children()
            .find(|c| c.kind() == SyntaxKind::ATTR_VALUE_HOLE)
        {
            if let Some(ins) = val_hole
                .children()
                .find(|c| c.kind() == SyntaxKind::INSERTION_EXPR)
            {
                let e = self.lower_insertion_expr(&ins, prefix == AttrPrefix::On);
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

    fn lower_content(
        &mut self,
        content_node: &SyntaxNode,
        preserve_ws: bool,
        strip_leading_pre_newline: bool,
    ) -> Vec<MarkupChild> {
        // First strip `COMMENT` tokens, unescape `@@` tokens, and merge adjacent `MARKUP_TEXT`
        // tokens so whitespace normalization runs on the comment-free stream (`docs/design.md:10976`).
        enum RawContentItem {
            Text(String),
            Node(SyntaxNode),
        }

        let mut items: Vec<RawContentItem> = Vec::new();
        for el in content_node.children_with_tokens() {
            match el {
                SyntaxElement::Token(tok) => match tok.kind() {
                    SyntaxKind::MARKUP_TEXT => {
                        let piece = if tok.text() == "@@" { "@" } else { tok.text() };
                        if let Some(RawContentItem::Text(last)) = items.last_mut() {
                            last.push_str(piece);
                        } else {
                            items.push(RawContentItem::Text(piece.to_owned()));
                        }
                    }
                    SyntaxKind::COMMENT => {}
                    _ => {}
                },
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
                    let effective_at_start = if preserve_ws {
                        at_start && strip_leading_pre_newline
                    } else {
                        at_start
                    };
                    if let Some(norm) =
                        normalize_markup_text(&raw, effective_at_start, at_end, preserve_ws)
                    {
                        children.push(MarkupChild::Text(norm));
                    }
                }
                RawContentItem::Node(n) => match n.kind() {
                    SyntaxKind::ELEMENT => {
                        let el = self.lower_element_with_ws(&n, preserve_ws);
                        children.push(MarkupChild::Element(el));
                    }
                    SyntaxKind::INSERTION_EXPR => {
                        let e = self.lower_insertion_expr(&n, false);
                        children.push(MarkupChild::Insertion(e));
                    }
                    SyntaxKind::MARKUP_IF
                    | SyntaxKind::MARKUP_FOR
                    | SyntaxKind::MARKUP_MATCH
                    | SyntaxKind::MARKUP_CATCH => {
                        let mut stmts = Vec::new();
                        self.lower_stmt_into(&n, BlockRole::Markup, &mut stmts);
                        for s in stmts {
                            children.push(MarkupChild::Stmt(s));
                        }
                    }
                    SyntaxKind::ERROR => {
                        // Transparent error node inside content: lower any valid child elements/nodes.
                        for inner in n.children() {
                            if inner.kind() == SyntaxKind::ELEMENT {
                                let el = self.lower_element_with_ws(&inner, preserve_ws);
                                children.push(MarkupChild::Element(el));
                            } else if inner.kind() == SyntaxKind::INSERTION_EXPR {
                                let e = self.lower_insertion_expr(&inner, false);
                                children.push(MarkupChild::Insertion(e));
                            }
                        }
                    }
                    _ => {}
                },
            }
        }

        children
    }
}
