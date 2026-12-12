//! String literal and multi-line string dedenting CST-to-HIR lowering.

use laros_diagnostics::{Arg as DiagArg, Code};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::literal::{Literal, RawStrPart, decode_escape, dedent_multiline_parts};

use super::model::{BlockRole, BodyDiagnostic, Expr, ExprId, StrPart};
use super::{LowerCtx, is_expr_node};

impl LowerCtx {
    pub(super) fn lower_string_expr(&mut self, node: &SyntaxNode, tag: Option<ExprId>) -> ExprId {
        let is_multiline = node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|t| t.kind() == SyntaxKind::MULTILINE_STRING_OPEN);
        let has_multiline_close = node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|t| t.kind() == SyntaxKind::MULTILINE_STRING_CLOSE);

        let mut raw_parts: Vec<RawStrPart<ExprId>> = Vec::new();
        for el in node.children_with_tokens() {
            match el {
                SyntaxElement::Token(tok) => match tok.kind() {
                    SyntaxKind::STRING_TEXT => push_raw_text(&mut raw_parts, tok.text()),
                    SyntaxKind::STRING_ESCAPE => {
                        if is_multiline {
                            // Keep escapes opaque during multi-line dedenting; decode afterward!
                            raw_parts.push(RawStrPart::Escape(tok.text().to_owned()));
                        } else {
                            let decoded = decode_escape(tok.text());
                            push_raw_text(&mut raw_parts, &decoded);
                        }
                    }
                    _ => {}
                },
                SyntaxElement::Node(n) if n.kind() == SyntaxKind::STRING_INTERP => {
                    let expr = n
                        .children()
                        .find(|c| is_expr_node(c.kind()))
                        .map(|e| self.lower_expr(&e, BlockRole::Value))
                        .unwrap_or_else(|| self.alloc_expr(Expr::Missing, Some(&n)));
                    raw_parts.push(RawStrPart::Expr(expr));
                }
                _ => {}
            }
        }

        let (final_raw_parts, ml_errors) = if is_multiline && has_multiline_close {
            dedent_multiline_parts(raw_parts)
        } else if is_multiline {
            // Unclosed `"""` already got `S007` from the parser; decode escapes without cascading `S030`.
            let decoded = raw_parts
                .into_iter()
                .map(|p| match p {
                    RawStrPart::Escape(raw) => RawStrPart::Text(decode_escape(&raw)),
                    other => other,
                })
                .collect();
            (decoded, Vec::new())
        } else {
            (raw_parts, Vec::new())
        };

        // Pure plain string with no tag and no interpolations becomes `Expr::Lit(Literal::String)`
        // when there are no `${}` holes; strings with holes or a tag become `Expr::Str`.
        let has_interp = final_raw_parts
            .iter()
            .any(|p| matches!(p, RawStrPart::Expr(_)));

        let expr_id = if tag.is_none() && !has_interp {
            let mut text = String::new();
            for p in final_raw_parts {
                match p {
                    RawStrPart::Text(s) => text.push_str(&s),
                    RawStrPart::Escape(raw) => text.push_str(&decode_escape(&raw)),
                    RawStrPart::Expr(_) => {}
                }
            }
            self.alloc_expr(Expr::Lit(Literal::String(text)), Some(node))
        } else {
            let mut parts: Vec<StrPart> = Vec::new();
            for p in final_raw_parts {
                match p {
                    RawStrPart::Text(s) => push_str_part(&mut parts, &s),
                    RawStrPart::Escape(raw) => push_str_part(&mut parts, &decode_escape(&raw)),
                    RawStrPart::Expr(e) => parts.push(StrPart::Interp(e)),
                }
            }
            self.alloc_expr(Expr::Str { parts, tag }, Some(node))
        };

        for err in ml_errors {
            self.diagnostics.push(BodyDiagnostic {
                code: Code::S030,
                expr: expr_id,
                args: vec![
                    DiagArg::Text(err.message.into()),
                    DiagArg::Text(err.fix.into()),
                ],
            });
        }

        expr_id
    }

    pub(super) fn decode_plain_string_node(&mut self, node: &SyntaxNode) -> String {
        let mut raw_parts: Vec<RawStrPart<()>> = Vec::new();
        let is_multiline = node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|t| t.kind() == SyntaxKind::MULTILINE_STRING_OPEN);
        let has_multiline_close = node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|t| t.kind() == SyntaxKind::MULTILINE_STRING_CLOSE);
        for tok in node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
        {
            match tok.kind() {
                SyntaxKind::STRING_TEXT => push_raw_text(&mut raw_parts, tok.text()),
                SyntaxKind::STRING_ESCAPE => {
                    if is_multiline {
                        raw_parts.push(RawStrPart::Escape(tok.text().to_owned()));
                    } else {
                        let dec = decode_escape(tok.text());
                        push_raw_text(&mut raw_parts, &dec);
                    }
                }
                _ => {}
            }
        }
        let final_parts = if is_multiline && has_multiline_close {
            dedent_multiline_parts(raw_parts).0
        } else {
            raw_parts
        };
        let mut out = String::new();
        for p in final_parts {
            match p {
                RawStrPart::Text(s) => out.push_str(&s),
                RawStrPart::Escape(raw) => out.push_str(&decode_escape(&raw)),
                RawStrPart::Expr(()) => {}
            }
        }
        out
    }
}

fn push_str_part(out: &mut Vec<StrPart>, s: &str) {
    if s.is_empty() {
        return;
    }
    if let Some(StrPart::Text(last)) = out.last_mut() {
        last.push_str(s);
    } else {
        out.push(StrPart::Text(s.to_owned()));
    }
}

fn push_raw_text<E>(out: &mut Vec<RawStrPart<E>>, s: &str) {
    if s.is_empty() {
        return;
    }
    if let Some(RawStrPart::Text(last)) = out.last_mut() {
        last.push_str(s);
    } else {
        out.push(RawStrPart::Text(s.to_owned()));
    }
}
