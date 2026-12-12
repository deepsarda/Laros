//! Structural CST validation pass (`validate(file)`, `docs/design.md:28627-28640`).
//!
//! Checks tree-level structural rules that the resilient grammar deliberately
//! accepts so broken files still parse cleanly:
//! - `head { ... }` must appear first in a page or layout body, and at most once (`S027`, `S029`).
//! - `style { ... }` must appear last in a body, and at most once (`S028`).
//! - `@{ ... }` insertion blocks may hold only constant `VALUE_DECL`s followed by a final value expression (`S031`).

#![allow(clippy::wildcard_enum_match_arm)]

use laros_diagnostics::{Arg, Code};

use crate::{SyntaxError, SyntaxKind, SyntaxNode};

/// Runs structural validation over a parsed CST root.
#[must_use]
pub fn validate(root: &SyntaxNode) -> Vec<SyntaxError> {
    let mut errors = Vec::new();
    walk_validate(root, &mut errors);
    errors
}

fn walk_validate(node: &SyntaxNode, errors: &mut Vec<SyntaxError>) {
    laros_base::maybe_grow(|| {
        match node.kind() {
            SyntaxKind::PAGE_DECL | SyntaxKind::LAYOUT_DECL | SyntaxKind::COMPONENT_DECL => {
                if let Some(body) = node.children().find(|c| c.kind() == SyntaxKind::BLOCK) {
                    validate_ui_body(&body, errors);
                }
            }
            SyntaxKind::INSERTION_EXPR => {
                validate_insertion_block(node, errors);
            }
            _ => {}
        }

        for child in node.children() {
            walk_validate(&child, errors);
        }
    });
}

fn validate_ui_body(body: &SyntaxNode, errors: &mut Vec<SyntaxError>) {
    let stmts: Vec<SyntaxNode> = body.children().collect();
    let total = stmts.len();
    let mut seen_head = false;
    let mut seen_style = false;

    for (idx, stmt) in stmts.iter().enumerate() {
        match stmt.kind() {
            SyntaxKind::HEAD_BLOCK => {
                let kw_range = first_token_range(stmt);
                if seen_head {
                    errors.push(SyntaxError {
                        code: Code::S029,
                        range: kw_range,
                        args: Box::new([]),
                        safe_replacement: None,
                    });
                } else {
                    seen_head = true;
                    if idx != 0 {
                        errors.push(SyntaxError {
                            code: Code::S027,
                            range: kw_range,
                            args: Box::new([]),
                            safe_replacement: None,
                        });
                    }
                }
            }
            SyntaxKind::STYLE_BLOCK => {
                let kw_range = first_token_range(stmt);
                if seen_style {
                    errors.push(SyntaxError {
                        code: Code::S028,
                        range: kw_range,
                        args: Box::new([
                            Arg::Text("a body can have only one `style` block".into()),
                            Arg::Text("Merge the CSS rules into a single `style { ... }` block at the end of the body.".into()),
                        ]),
                        safe_replacement: None,
                    });
                } else {
                    seen_style = true;
                    if idx + 1 != total {
                        errors.push(SyntaxError {
                            code: Code::S028,
                            range: kw_range,
                            args: Box::new([
                                Arg::Text(
                                    "`style` must come last in a component, page, or layout body"
                                        .into(),
                                ),
                                Arg::Text(
                                    "Move the `style { ... }` block to the bottom of the body."
                                        .into(),
                                ),
                            ]),
                            safe_replacement: None,
                        });
                    }
                }
            }
            _ => {}
        }
    }
}

fn validate_insertion_block(node: &SyntaxNode, errors: &mut Vec<SyntaxError>) {
    let stmts: Vec<SyntaxNode> = node.children().collect();
    let total = stmts.len();
    for (idx, stmt) in stmts.iter().enumerate() {
        let is_last = idx + 1 == total;
        match stmt.kind() {
            SyntaxKind::EXPR_STMT if is_last => {}
            SyntaxKind::VALUE_DECL if !is_last => {
                // Only plain constant declarations (no `mut`, `derived`, `source`, `url`, `local`) are allowed.
                let has_non_const_kind = stmt.children_with_tokens().any(|el| {
                    el.as_token().is_some_and(|t| {
                        t.kind() == SyntaxKind::KW_MUT
                            || (t.kind() == SyntaxKind::NAME
                                && matches!(t.text(), "derived" | "source" | "url" | "local"))
                    })
                });
                if has_non_const_kind {
                    errors.push(SyntaxError {
                        code: Code::S031,
                        range: stmt.text_range(),
                        args: Box::new([Arg::Text(stmt.text().to_string().trim().into())]),
                        safe_replacement: None,
                    });
                }
            }
            SyntaxKind::ERROR => {}
            _ => {
                errors.push(SyntaxError {
                    code: Code::S031,
                    range: stmt.text_range(),
                    args: Box::new([Arg::Text(stmt.text().to_string().trim().into())]),
                    safe_replacement: None,
                });
            }
        }
    }
}

fn first_token_range(node: &SyntaxNode) -> laros_base::TextRange {
    node.first_token()
        .map_or_else(|| node.text_range(), |t| t.text_range())
}
