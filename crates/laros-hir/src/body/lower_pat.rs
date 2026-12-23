//! Pattern CST-to-HIR lowering (`Pat`).

use laros_base::{Name, TextRange};
use laros_diagnostics::BodyNode;
use laros_syntax::{
    SyntaxElement, SyntaxKind, SyntaxNode,
    ast::{self, AstNode},
};

use crate::item_tree::{first_identifier_text, is_type_node};
use crate::literal::Literal;

use super::model::{Local, LocalOrigin, Pat, PatId, Path, TypeRef};
use super::ops::lower_literal;
use super::{LowerCtx, is_pat_node};

/// The parts of the path the case pattern `pat` writes, each with its place: `Shape` and
/// `Circle` in `Shape.Circle(r)`.
pub(super) fn case_segments(pat: &SyntaxNode) -> impl Iterator<Item = (Name, TextRange)> + use<> {
    pat.children_with_tokens().filter_map(|element| {
        let name = match &element {
            SyntaxElement::Token(token) if token.kind() == SyntaxKind::NAME => {
                Name::new(token.text())
            }
            SyntaxElement::Node(node) if node.kind() == SyntaxKind::NAME_REF => {
                Name::from(first_identifier_text(node))
            }
            SyntaxElement::Token(_) | SyntaxElement::Node(_) => return None,
        };
        Some((name, element.text_range()))
    })
}

impl LowerCtx {
    pub(super) fn lower_pat(&mut self, node: &SyntaxNode) -> PatId {
        laros_base::maybe_grow(|| self.lower_pat_inner(node))
    }

    fn lower_pat_inner(&mut self, node: &SyntaxNode) -> PatId {
        if node.kind() == SyntaxKind::ERROR {
            return self.alloc_pat(Pat::Missing, Some(node));
        }
        let Some(pat) = ast::Pat::cast(node.clone()) else {
            return self.alloc_pat(Pat::Missing, Some(node));
        };
        match pat {
            ast::Pat::WildcardPat(_) => self.alloc_pat(Pat::Wildcard, Some(node)),
            ast::Pat::NullPat(_) => self.alloc_pat(Pat::Null, Some(node)),
            ast::Pat::BindPat(_) => {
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
            ast::Pat::TypedPat(_) => {
                let ty = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                let name_node = node.children().find(|c| c.kind() == SyntaxKind::NAME_DEF);
                let name = name_node
                    .as_ref()
                    .map(|n| Name::from(first_identifier_text(n)))
                    .unwrap_or_else(Name::missing);
                let local = self.alloc_local(
                    Local {
                        name,
                        origin: LocalOrigin::PatternBind,
                    },
                    name_node.as_ref(),
                );
                self.alloc_pat(Pat::Typed { ty, local }, Some(node))
            }
            ast::Pat::CasePat(_) => {
                let segments = case_segments(node).map(|(name, _)| name).collect();
                let mut args: Vec<PatId> = node
                    .children()
                    .filter(|c| is_pat_node(c.kind()) || c.kind() == SyntaxKind::ERROR)
                    .map(|p| self.lower_pat(&p))
                    .collect();
                // Design doc (Compiler → 10. The front end → Bodies): `Failed( => raise` has
                // `L_PAREN` with no parsed arg pattern -> synthesize `Pat::Missing` so match
                // coverage knows an arg broke off!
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
            ast::Pat::LiteralPat(literal_pat) => {
                if let Some(string) = literal_pat.string_expr() {
                    let value = string.value();
                    let text = Literal::String(value.plain_text());
                    let pat = self.alloc_pat(Pat::Lit(text), Some(node));
                    self.report_layout(value.errors, BodyNode::Pat(pat.into_raw()));
                    return pat;
                }
                let literal = literal_pat
                    .literal()
                    .map(|token| lower_literal(&token, literal_pat.is_negative()));
                self.alloc_pat(literal.map_or(Pat::Missing, Pat::Lit), Some(node))
            }
            ast::Pat::OrPat(_) => {
                let pats = node
                    .children()
                    .filter(|c| is_pat_node(c.kind()) || c.kind() == SyntaxKind::ERROR)
                    .map(|p| self.lower_pat(&p))
                    .collect();
                self.alloc_pat(Pat::Or(pats), Some(node))
            }
        }
    }
}
