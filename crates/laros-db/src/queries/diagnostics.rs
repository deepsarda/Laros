//! Front-end diagnostic aggregation and source-span anchoring.

use std::sync::Arc;

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{Anchor, Change, Code, Diagnostic, Edit, Link, Place};
use laros_hir::{
    Body, BodySourceMap, ItemSourceMap, ResolveAnchor, ResolveDiagnostic, ScopeDiagAnchor,
};
use laros_syntax::{SyntaxKind, SyntaxNode};
use salsa::Database as SalsaDatabase;

use crate::inputs::{FileList, ItemId, SourceFile};

use super::hir::{
    body, body_resolution, body_source_map, file_item_source_map, file_items, file_scope,
    signature_body, signature_body_source_map, signature_resolution,
};
use super::syntax::{file_kind, parse, validate};

/// Collects and anchors all Phase-1 front-end diagnostics for `file`:
/// `file_kind`, `validate` (lexer + parser + structural), `file_scope`, `body` (`S030`),
/// `body_resolution`, and `signature_resolution`.
#[salsa::tracked(returns(clone))]
pub fn front_end_diagnostics(
    db: &dyn SalsaDatabase,
    file_list: FileList,
    file: SourceFile,
) -> Arc<[Diagnostic]> {
    let path = file.path(db);
    let parsed = parse(db, file);
    let root = parsed.syntax();

    let mut out: Vec<Diagnostic> = Vec::new();

    // 1. File-kind path/casing diagnostics (`F001`).
    out.extend(file_kind(db, file).diagnostics.iter().cloned());

    // 2. Syntax & structural validation diagnostics (`S001`..`S032`).
    out.extend(validate(db, file).iter().cloned());

    // 3. File-scope import & duplicate-declaration diagnostics (`F001`..`F005`).
    let scope = file_scope(db, file_list, file);
    let item_smap = file_item_source_map(db, file);
    for sd in &scope.diagnostics {
        let range = resolve_scope_anchor(&root, &item_smap, &sd.anchor);
        let anchor = range.map_or_else(
            || Anchor::File(path.clone()),
            |r| Anchor::Syntax {
                file: path.clone(),
                range: r,
            },
        );
        let mut diag = Diagnostic::new(sd.code, anchor.clone(), sd.args.clone());
        if let Some(repl) = &sd.safe_replacement {
            diag = diag.with_edit(Edit {
                changes: vec![Change::Text {
                    at: anchor,
                    place: Place::Replace,
                    text: repl.clone(),
                }]
                .into(),
                safe: true,
            });
        }
        out.push(diag);
    }

    // 4. Per-item body & signature-body diagnostics (`S030`, `F005`..`F009`).
    let tree = file_items(db, file);
    for item in tree.all_items() {
        let item_id = ItemId::new(db, item.key.clone());

        let b = body(db, file_list, item_id);
        let b_res = body_resolution(db, file_list, item_id);
        if !b.diagnostics.is_empty() || !b_res.diagnostics.is_empty() {
            let b_smap = body_source_map(db, file_list, item_id);
            for bd in &b.diagnostics {
                let anchor = b_smap
                    .expr_map
                    .get(&bd.expr)
                    .map(|ptr| Anchor::Syntax {
                        file: path.clone(),
                        range: ptr.text_range(),
                    })
                    .unwrap_or_else(|| Anchor::File(path.clone()));
                out.push(Diagnostic::new(bd.code, anchor, bd.args.clone()));
            }
            for rd in &b_res.diagnostics {
                out.push(resolve_diag_to_diagnostic(path, &b, &b_smap, rd));
            }
        }

        let sb = signature_body(db, file_list, item_id);
        let sb_res = signature_resolution(db, file_list, item_id);
        if !sb.diagnostics.is_empty() || !sb_res.diagnostics.is_empty() {
            let sb_smap = signature_body_source_map(db, file_list, item_id);
            for bd in &sb.diagnostics {
                let anchor = sb_smap
                    .expr_map
                    .get(&bd.expr)
                    .map(|ptr| Anchor::Syntax {
                        file: path.clone(),
                        range: ptr.text_range(),
                    })
                    .unwrap_or_else(|| Anchor::File(path.clone()));
                out.push(Diagnostic::new(bd.code, anchor, bd.args.clone()));
            }
            for rd in &sb_res.diagnostics {
                out.push(resolve_diag_to_diagnostic(path, &sb, &sb_smap, rd));
            }
        }
    }

    out.into()
}

fn resolve_scope_anchor(
    root: &SyntaxNode,
    smap: &ItemSourceMap,
    anchor: &ScopeDiagAnchor,
) -> Option<TextRange> {
    match anchor {
        ScopeDiagAnchor::ImportPath { import_idx } => {
            let src = smap.import_sources.get(*import_idx)?;
            src.path_range.or_else(|| Some(src.decl_ptr.text_range()))
        }
        ScopeDiagAnchor::ImportSpec {
            import_idx,
            spec_idx,
        } => {
            let src = smap.import_sources.get(*import_idx)?;
            src.spec_ptrs
                .get(*spec_idx)
                .map(|p| p.text_range())
                .or_else(|| Some(src.decl_ptr.text_range()))
        }
        ScopeDiagAnchor::Item(key) => {
            let ptr = smap.item_ptr(key)?;
            let node = ptr.to_node(root);
            node.children()
                .find(|c| c.kind() == SyntaxKind::NAME_DEF)
                .map(|n| n.text_range())
                .or_else(|| Some(ptr.text_range()))
        }
    }
}

fn resolve_diag_to_diagnostic(
    path: &FilePath,
    body: &Body,
    smap: &BodySourceMap,
    rd: &ResolveDiagnostic,
) -> Diagnostic {
    let anchor = resolve_body_anchor(path, smap, rd.anchor);
    let mut diag = Diagnostic::new(rd.code, anchor, rd.args.clone());
    if let Some(rel_local) = rd.related_local
        && let Some(ptr) = smap.local_map.get(&rel_local)
    {
        let note = if rd.code == Code::F005 {
            "first declared here"
        } else if rd.code == Code::F006 {
            "declared below here"
        } else if rd.code == Code::F009 {
            "declared after this default"
        } else {
            "declared here"
        };
        let text = body.locals[rel_local].name.as_str();
        diag = diag.with_chain([Link {
            at: Anchor::Syntax {
                file: path.clone(),
                range: ptr.text_range(),
            },
            text: text.into(),
            note: note.into(),
        }]);
    }
    diag
}

fn resolve_body_anchor(path: &FilePath, smap: &BodySourceMap, anchor: ResolveAnchor) -> Anchor {
    let range = match anchor {
        ResolveAnchor::Expr(id) => smap.expr_map.get(&id).map(|p| p.text_range()),
        ResolveAnchor::Local(id) => smap.local_map.get(&id).map(|p| p.text_range()),
        ResolveAnchor::TypeRef(id) => smap.type_map.get(&id).map(|p| p.text_range()),
        ResolveAnchor::Pat(id) => smap.pat_map.get(&id).map(|p| p.text_range()),
        ResolveAnchor::Element(id) => smap.element_map.get(&id).map(|p| p.text_range()),
        ResolveAnchor::Stmt(id) => smap.stmt_map.get(&id).map(|p| p.text_range()),
    };
    match range {
        Some(r) => Anchor::Syntax {
            file: path.clone(),
            range: r,
        },
        None => Anchor::File(path.clone()),
    }
}
