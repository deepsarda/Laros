//! Pattern CST-to-HIR lowering (`Pat`).

use laros_base::Name;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::item_tree::{first_identifier_text, is_type_node};
use crate::literal::Literal;

use super::model::{Local, LocalOrigin, Pat, PatId, Path, TypeRef};
use super::ops::lower_literal_expr;
use super::{LowerCtx, is_pat_node};

impl LowerCtx {
    pub(super) fn lower_pat(&mut self, node: &SyntaxNode) -> PatId {
        laros_base::maybe_grow(|| self.lower_pat_inner(node))
    }

    fn lower_pat_inner(&mut self, node: &SyntaxNode) -> PatId {
        match node.kind() {
            SyntaxKind::ERROR => self.alloc_pat(Pat::Missing, Some(node)),
            SyntaxKind::WILDCARD_PAT => self.alloc_pat(Pat::Wildcard, Some(node)),
            SyntaxKind::NULL_PAT => self.alloc_pat(Pat::Null, Some(node)),
            SyntaxKind::BIND_PAT => {
                let name = Name::from(first_identifier_text(node));
                let local = self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::PatternBind,
                    },
                    Some(node),
                );
                self.alloc_pat(Pat::Bind(local), Some(node))
            }
            SyntaxKind::TYPED_PAT => {
                let ty = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                let name_node = node.children().find(|c| c.kind() == SyntaxKind::NAME_DEF);
                let name = name_node
                    .as_ref()
                    .map(|n| Name::from(first_identifier_text(n)))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let local = self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::PatternBind,
                    },
                    name_node.as_ref(),
                );
                self.alloc_pat(Pat::Typed { ty, local }, Some(node))
            }
            SyntaxKind::CASE_PAT => {
                let mut segments = Vec::new();
                for el in node.children_with_tokens() {
                    match el {
                        SyntaxElement::Token(tok) if tok.kind() == SyntaxKind::NAME => {
                            segments.push(Name::new(tok.text()));
                        }
                        SyntaxElement::Node(n) if n.kind() == SyntaxKind::NAME_REF => {
                            segments.push(Name::from(first_identifier_text(&n)));
                        }
                        _ => {}
                    }
                }
                let mut args: Vec<PatId> = node
                    .children()
                    .filter(|c| is_pat_node(c.kind()) || c.kind() == SyntaxKind::ERROR)
                    .map(|p| self.lower_pat(&p))
                    .collect();
                // Design doc (`docs/design.md:28906`): `Failed( => raise` has `L_PAREN` with no
                // parsed arg pattern -> synthesize `Pat::Missing` so match coverage knows an arg broke off!
                let has_open_paren = node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .any(|t| t.kind() == SyntaxKind::L_PAREN);
                let has_close_paren = node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .any(|t| t.kind() == SyntaxKind::R_PAREN);
                if has_open_paren && !has_close_paren && args.is_empty() {
                    args.push(self.alloc_pat(Pat::Missing, Some(node)));
                }
                self.alloc_pat(
                    Pat::Case {
                        path: Path { segments },
                        args,
                    },
                    Some(node),
                )
            }
            SyntaxKind::LITERAL_PAT => {
                if let Some(str_node) = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::STRING_EXPR)
                {
                    let decoded = self.decode_plain_string_node(&str_node);
                    self.alloc_pat(Pat::Lit(Literal::String(decoded)), Some(node))
                } else {
                    let lit = lower_literal_expr(node);
                    self.alloc_pat(Pat::Lit(lit), Some(node))
                }
            }
            SyntaxKind::OR_PAT => {
                let pats = node
                    .children()
                    .filter(|c| is_pat_node(c.kind()) || c.kind() == SyntaxKind::ERROR)
                    .map(|p| self.lower_pat(&p))
                    .collect();
                self.alloc_pat(Pat::Or(pats), Some(node))
            }
            _ => self.alloc_pat(Pat::Missing, Some(node)),
        }
    }
}
