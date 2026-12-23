//! Resolution errors by the text they're at: a source marks each place it expects an error with
//! `«»`, and every error of the last declaration's body is compared, the syntax errors around it
//! included.

use std::ops::Range;

use laros_diagnostics::{Anchor, Code};
use laros_hir::{
    BodyOwner, classify_file_kind, lower_body, lower_item_tree, resolve_body, resolve_file_scope,
};
use laros_syntax::parse_file;

use crate::{fp, render_diag_fix, render_diag_message, syntax_range};

/// An error: its code, the bytes it's at, its message and its fix.
pub(super) type Shown = (Code, Range<usize>, String, String);

/// `marked` without its `«»`, and the bytes each pair stood around.
pub(super) fn unmarked(marked: &str) -> (String, Vec<Range<usize>>) {
    let mut src = String::new();
    let mut ranges = Vec::new();
    for (n, part) in marked.split(['«', '»']).enumerate() {
        if n % 2 == 1 {
            ranges.push(src.len()..src.len() + part.len());
        }
        src.push_str(part);
    }
    (src, ranges)
}

/// The syntax errors of the file `src`, then the errors in the body of its last declaration.
#[track_caller]
pub(super) fn errors(path: &str, src: &str) -> Vec<Shown> {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    let root = parsed.syntax();
    assert_eq!(root.text(), src);
    let syntax = parsed.errors().iter().map(|d| {
        let message = d.code.message_in(&d.args, &parsed);
        let fix = d.code.fix_in(&d.args, &parsed);
        (d.code, syntax_range(d).into(), message, fix)
    });

    let (tree, map) = lower_item_tree(&file, &root);
    let kind = classify_file_kind(&file).kind;
    let scope = resolve_file_scope(&file, kind, &tree, std::slice::from_ref(&file), |_| None);
    assert_eq!(scope.diagnostics, [], "{src}");
    let item = tree.items.last().expect("a declaration");
    let decl = map.item_ptr(&item.key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&root)).expect("a declaration");
    let (body, source_map) = lower_body(&owner);
    assert_eq!(body.diagnostics, [], "{src}");
    let resolved = resolve_body(&item.key, kind, &body, &scope);
    let found = resolved.diagnostics.iter().map(|d| {
        let Anchor::Body { node, .. } = d.anchor else {
            panic!("an error in the body, not at {:?}", d.anchor);
        };
        let range = source_map.node_range(&root, node).expect("a place");
        let message = render_diag_message(d.code, &d.args);
        (
            d.code,
            range.into(),
            message,
            render_diag_fix(d.code, &d.args),
        )
    });
    syntax.chain(found).collect()
}
