//! Which declarations have a syntax error where others read them, so that a part of one may be missing.

use laros_base::TextRange;
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::model::ItemTree;
use super::source_map::ItemSourceMap;

/// Says of each declaration of `tree` whether it [has lost a part](super::Item::has_lost_part): whether one of the
/// syntax `errors` starts in it, but not in the braces of a function or a component. What stands there, nobody else
/// reads. The braces of a store hold what it declares.
pub fn mark_lost_parts(
    tree: &mut ItemTree,
    map: &ItemSourceMap,
    root: &SyntaxNode,
    mut errors: Vec<TextRange>,
) {
    if errors.is_empty() {
        return;
    }
    // Those that are in no other, in the order of the file.
    let mut bodies: Vec<TextRange> = Vec::new();
    for node in root.descendants() {
        let is_body = node.kind() == SyntaxKind::BLOCK
            && node
                .parent()
                .is_none_or(|of| of.kind() != SyntaxKind::STORE_DECL);
        let text = node.text_range();
        if is_body && bodies.last().is_none_or(|last| last.end() <= text.start()) {
            bodies.push(text);
        }
    }
    errors.retain(|error| {
        let before = bodies.partition_point(|body| body.start() <= error.start());
        let body = before.checked_sub(1).map(|last| bodies[last]);
        // What's missing right in front of a `{` isn't in the braces. One that's never closed is.
        let is_in = |body: &TextRange| {
            let is_in_front = error.is_empty() && error.start() == body.start();
            error.start() <= body.end() && !is_in_front
        };
        !body.as_ref().is_some_and(is_in)
    });
    let around = map.items_around(&errors);
    for item in &mut tree.items {
        item.has_lost_part = around.contains(&item.key);
        for function in &mut item.inner {
            function.has_lost_part = around.contains(&function.key);
        }
    }
}
