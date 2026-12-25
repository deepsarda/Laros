//! String CST-to-HIR lowering, over the syntax tree's one string decoder
//! ([`ast::StringExpr::value`]).

use laros_diagnostics::BodyNode;
use laros_syntax::SyntaxNode;
use laros_syntax::ast::{self, AstNode, MultilineStringError};

use crate::literal::Literal;

use super::LowerCtx;
use super::model::{BlockRole, BodyDiagnostic, Expr, ExprId, StrPart};

impl LowerCtx {
    /// A string, with the tag of a tagged string. A string with no tag and no hole is a
    /// literal; any other is `Expr::Str`.
    pub(super) fn lower_string_expr(&mut self, node: &SyntaxNode, tag: Option<ExprId>) -> ExprId {
        let Some(string) = ast::StringExpr::cast(node.clone()) else {
            return self.alloc_expr(Expr::Missing, Some(node));
        };
        let value = string.value();
        let has_escapes = string.has_escapes();
        let expr_id = if tag.is_none() && !value.has_holes() {
            self.alloc_expr(Expr::Lit(Literal::String(value.plain_text())), Some(node))
        } else {
            let mut parts: Vec<StrPart> = Vec::with_capacity(value.parts.len());
            for part in value.parts {
                match part {
                    ast::StringPart::Text(text) => parts.push(StrPart::Text(text)),
                    ast::StringPart::Hole(hole) => {
                        let expr = match hole.expr() {
                            Some(inner) => self.lower_expr(inner.syntax(), BlockRole::Value),
                            None => self.alloc_expr(Expr::Missing, Some(hole.syntax())),
                        };
                        parts.push(StrPart::Interp(expr));
                    }
                }
            }
            let string = Expr::Str {
                parts,
                tag,
                has_escapes,
            };
            self.alloc_expr(string, Some(node))
        };

        self.report_layout(value.errors, BodyNode::Expr(expr_id.into_raw()));
        expr_id
    }

    /// Reports the layout mistakes of the `"""` string that `node`, a value or a pattern, is.
    /// Everywhere else a string goes, like an import's path, takes no `"""` string.
    pub(super) fn report_layout(&mut self, mistakes: Vec<MultilineStringError>, node: BodyNode) {
        let mistakes = mistakes.into_iter().map(|mistake| {
            let (code, args) = mistake.code_and_args();
            BodyDiagnostic {
                code,
                node,
                args: args.into_vec(),
            }
        });
        self.body.diagnostics.extend(mistakes);
    }
}
