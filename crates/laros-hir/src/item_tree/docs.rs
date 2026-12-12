//! Documentation comment extraction for declarations (`docs/design.md:28652, 28967`).

use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr};

/// Extracts the documentation comment immediately above a declaration (with no blank line
/// separating it from the declaration), returning `None` if no doc comment is attached
/// (`docs/design.md:28652, 28967`).
#[must_use]
pub fn docs_for_item(root: &SyntaxNode, ptr: &SyntaxNodePtr) -> Option<String> {
    let decl_node = ptr.to_node(root);
    let mut comment_lines: Vec<String> = Vec::new();
    let mut consecutive_newlines = 0usize;

    let mut prev = decl_node.prev_sibling_or_token();
    while let Some(el) = prev {
        match el {
            SyntaxElement::Token(ref tok) => match tok.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::NEWLINE => {
                    consecutive_newlines += 1;
                    if consecutive_newlines >= 2 {
                        break;
                    }
                }
                SyntaxKind::COMMENT => {
                    consecutive_newlines = 0;
                    let text = tok.text();
                    let inner = text
                        .strip_prefix("<!--")
                        .and_then(|s| s.strip_suffix("-->"))
                        .unwrap_or(text)
                        .trim();
                    comment_lines.push(inner.to_owned());
                }
                _ => break,
            },
            SyntaxElement::Node(_) => break,
        }
        prev = el.prev_sibling_or_token();
    }

    if comment_lines.is_empty() {
        return None;
    }
    comment_lines.reverse();
    Some(comment_lines.join("\n"))
}
