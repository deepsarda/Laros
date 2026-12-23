//! The shape of a clean text's tree, to compare two texts that differ only in their names.

use laros_syntax::{Parse, SyntaxKind, validate};

use crate::invariants::{file, parse};

/// In the text's order, each node with how many children it has, and each token.
pub(crate) type TreeShape = Vec<(SyntaxKind, usize)>;

/// The shape of the tree of `text`, read through `entry`, or its first error.
pub(crate) fn clean_shape(entry: &str, text: &str) -> Result<TreeShape, String> {
    shape_if_clean(&parse(entry, &file(), text))
}

/// The shape of the tree of `parsed`, or its first error.
pub(crate) fn shape_if_clean(parsed: &Parse) -> Result<TreeShape, String> {
    let root = parsed.syntax();
    let of_structure = validate(&file(), &root);
    if let Some(error) = parsed.errors().iter().chain(&of_structure).next() {
        let message = error.code.message_in(&error.args, parsed);
        return Err(format!("{:?}: {message}", error.code));
    }
    let elements = root.descendants_with_tokens().map(|element| {
        let node = element.as_node();
        let children = node.map_or(0, |node| node.children_with_tokens().count());
        (element.kind(), children)
    });
    Ok(elements.collect())
}
