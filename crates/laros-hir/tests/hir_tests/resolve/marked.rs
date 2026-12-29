//! Resolution errors by the text they're at: a source marks each place it expects an error with
//! `«»`, and every error of the last declaration is compared, its signature's and its body's, the
//! syntax errors around it included.

use std::ops::Range;

use laros_diagnostics::{Anchor, Code};
use laros_hir::{BodyOwner, classify_file_kind, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::{
    lower_body_alone, lower_signature_alone, resolve_body_alone, resolve_scope_among,
    resolve_signature_alone,
};
pub(super) use crate::unmarked;
use crate::{fp, render_diag_fix, render_diag_message, shown_errors, syntax_range};

/// An error: its code, the bytes it's at, its message and its fix.
pub(super) type Shown = (Code, Range<usize>, String, String);

/// The syntax errors of the file `src`, then the errors in the signature of its last declaration and
/// those in its body.
#[track_caller]
pub(super) fn errors(path: &str, src: &str) -> Vec<Shown> {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    let root = parsed.syntax();
    assert_eq!(root.text(), src);
    let shown = shown_errors(&parsed);
    let syntax = shown.iter().map(|d| {
        let message = d.message.text(&parsed);
        let fix = d.message.help(&parsed);
        (d.code(), syntax_range(d).into(), message, fix)
    });

    let (tree, map) = lower_item_tree(&file, &root);
    let kind = classify_file_kind(&file).kind;
    let (scope, scope_errors) =
        resolve_scope_among(&file, kind, &tree, std::slice::from_ref(&file), |_| None);
    assert_eq!(scope_errors, [], "{src}");
    let item = tree.items.last().expect("a declaration");
    let decl = map.item_ptr(&item.key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&root)).expect("a declaration");
    let (signature, signature_map) = lower_signature_alone(&owner);
    let (body, body_map) = lower_body_alone(&owner);
    let in_signature = resolve_signature_alone(&item.key, kind, &signature, &scope);
    let in_body = resolve_body_alone(&item.key, kind, &body, &scope);
    let parts = [
        (signature, signature_map, in_signature),
        (body, body_map, in_body),
    ];
    let mut found: Vec<Shown> = syntax.collect();
    for (body, source_map, resolved) in parts {
        assert_eq!(body.diagnostics, [], "{src}");
        found.extend(resolved.diagnostics.iter().map(|d| {
            let Anchor::Body { node, .. } = d.anchor else {
                panic!("an error in the declaration, not at {:?}", d.anchor);
            };
            let range = source_map.node_range(&root, node).expect("a place");
            let message = render_diag_message(&d.message);
            (d.code(), range.into(), message, render_diag_fix(&d.message))
        }));
    }
    found
}
