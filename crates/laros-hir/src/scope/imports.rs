//! Top-level file scope resolution (`resolve_file_scope`, `resolve_file_scope_with_lookup`).

use std::collections::BTreeMap;

use laros_base::{FilePath, Name};
use laros_diagnostics::{Arg, Code, nearest_name};

use crate::exports::{FileExports, is_visible_to};
use crate::file_kind::FileKind;
use crate::item_tree::{ImportKind, ItemTree};

use super::kinds::{
    bind_import_error, bind_package_import, insert_import_binding, resolve_asset_import,
    resolve_binding_file_import,
};
use super::path::{
    LocalLookup, classify_asset_extension, extension_of, is_local_path, resolve_local_candidate,
    rewrite_import_path_with_real_case, suggest_missing_file_fix,
};
use super::{FileBinding, FileScope, ImportTarget, ScopeDiagAnchor, ScopeDiagnostic};

/// Resolves a file's imports and top-level declarations into a position-free [`FileScope`].
pub fn resolve_file_scope<'a>(
    file: &FilePath,
    file_kind: FileKind,
    tree: &ItemTree,
    file_list: &[FilePath],
    exports_of: impl FnMut(&FilePath) -> Option<&'a FileExports>,
) -> FileScope {
    resolve_file_scope_with_lookup(
        file,
        file_kind,
        tree,
        |target| file_list.iter().any(|p| p == target),
        || file_list.to_vec(),
        exports_of,
    )
}

/// Resolves a file's imports and top-level declarations using lazy file-existence lookup.
///
/// `exists_exact` is queried first for each local import path; `all_paths` is invoked ONLY
/// when an exact-case lookup misses (for `F003` case-insensitive matching and `F002` sibling
/// suggestions). `exports_of` accepts any smart pointer or reference implementing
/// `Deref<Target = FileExports>` (e.g. `&FileExports` or `Arc<FileExports>`), so Salsa
/// callers query `file_exports` directly without pre-scanning or duplicating path rules
/// (`docs/design.md:28978`).
pub fn resolve_file_scope_with_lookup<D: std::ops::Deref<Target = FileExports>>(
    file: &FilePath,
    file_kind: FileKind,
    tree: &ItemTree,
    mut exists_exact: impl FnMut(&FilePath) -> bool,
    mut all_paths: impl FnMut() -> Vec<FilePath>,
    mut exports_of: impl FnMut(&FilePath) -> Option<D>,
) -> FileScope {
    let mut bindings: BTreeMap<Name, FileBinding> = BTreeMap::new();
    let mut stylesheets: Vec<String> = Vec::new();
    let mut diagnostics: Vec<ScopeDiagnostic> = Vec::new();

    // 1. Register top-level declarations first (top-level names are visible throughout the file).
    for item in &tree.items {
        if !item.kind.has_file_scope_name() {
            continue;
        }
        if item.name.as_str() == "<missing>" {
            continue;
        }
        if bindings.contains_key(&item.name) {
            diagnostics.push(ScopeDiagnostic {
                code: Code::F005,
                anchor: ScopeDiagAnchor::Item(item.key.clone()),
                args: vec![Arg::Text(item.name.as_str().into())],
                safe_replacement: None,
            });
        } else {
            bindings.insert(item.name.clone(), FileBinding::LocalItem(item.key.clone()));
        }
    }

    // 2. Resolve each import declaration in written order.
    for (import_idx, imp) in tree.imports.iter().enumerate() {
        let raw_path = imp.path.as_str();

        // Side-effect import: `import "package/file.css"` (rule 12).
        if matches!(imp.kind, ImportKind::SideEffect) {
            if raw_path.ends_with(".css") && !is_local_path(raw_path) {
                stylesheets.push(raw_path.to_owned());
            } else {
                diagnostics.push(ScopeDiagnostic {
                    code: Code::F002,
                    anchor: ScopeDiagAnchor::ImportPath { import_idx },
                    args: vec![
                        Arg::Text(raw_path.into()),
                        Arg::Text(
                            "Only npm package stylesheets (`import \"pkg/file.css\"`) can be imported without names; use a `style` block or `app.css` for local styles."
                                .into(),
                        ),
                    ],
                    safe_replacement: None,
                });
            }
            continue;
        }

        // Bare npm package import (no `./`, `../`, or `~/` prefix).
        if !is_local_path(raw_path) {
            bind_package_import(
                import_idx,
                raw_path,
                &imp.kind,
                &mut bindings,
                &mut diagnostics,
            );
            continue;
        }

        // Local path (`./...`, `../...`, `~/...`): classify by extension (case-insensitive for rejection/binding).
        if raw_path
            .len()
            .checked_sub(3)
            .is_some_and(|i| raw_path.as_bytes()[i..].eq_ignore_ascii_case(b".ts"))
        {
            resolve_binding_file_import(
                file,
                import_idx,
                raw_path,
                &imp.kind,
                &mut exists_exact,
                &mut all_paths,
                &mut bindings,
                &mut diagnostics,
            );
            continue;
        }

        if let Some(ext) = extension_of(raw_path) {
            if let Some(asset_kind) = classify_asset_extension(ext) {
                resolve_asset_import(
                    file,
                    import_idx,
                    raw_path,
                    asset_kind,
                    &imp.kind,
                    &mut exists_exact,
                    &mut all_paths,
                    &mut bindings,
                    &mut diagnostics,
                );
                continue;
            }
            let ext_lower = ext.to_ascii_lowercase();
            if matches!(
                ext_lower.as_str(),
                "json" | "woff" | "woff2" | "ttf" | "otf" | "css" | "lr"
            ) {
                let fix_msg = match ext_lower.as_str() {
                    "json" => {
                        "JSON files can't be imported directly. Use a content collection or `json.parse<T>`."
                    }
                    "woff" | "woff2" | "ttf" | "otf" => {
                        "Fonts aren't imported: write `@font-face` in `app.css` with files in `static/`."
                    }
                    "css" => "Local CSS files can't be imported: use a `style` block or `app.css`.",
                    "lr" => "Leave off the `.lr` extension in Laros imports.",
                    _ => "Unsupported file extension in import.",
                };
                diagnostics.push(ScopeDiagnostic {
                    code: Code::F002,
                    anchor: ScopeDiagAnchor::ImportPath { import_idx },
                    args: vec![Arg::Text(raw_path.into()), Arg::Text(fix_msg.into())],
                    safe_replacement: None,
                });
                bind_import_error(&imp.kind, import_idx, &mut bindings, &mut diagnostics);
                continue;
            }
        }

        // Standard `.lr` module import: append `.lr` and resolve via exact-case lookup first.
        let candidate_raw = format!("{raw_path}.lr");
        let resolved = match resolve_local_candidate(
            file,
            &candidate_raw,
            &mut exists_exact,
            &mut all_paths,
        ) {
            LocalLookup::Exact(p) => Some(p),
            LocalLookup::WrongCase(real_path) => {
                let suggested_import =
                    rewrite_import_path_with_real_case(file, raw_path, &real_path, true);
                diagnostics.push(ScopeDiagnostic {
                    code: Code::F003,
                    anchor: ScopeDiagAnchor::ImportPath { import_idx },
                    args: vec![
                        Arg::Text(raw_path.into()),
                        Arg::Text(real_path.as_str().into()),
                        Arg::Text(suggested_import.clone().into()),
                    ],
                    safe_replacement: Some(format!("\"{suggested_import}\"")),
                });
                // Still bind as ImportError so uses don't cascade (`docs/design.md:28700`).
                bind_import_error(&imp.kind, import_idx, &mut bindings, &mut diagnostics);
                None
            }
            LocalLookup::Missing(expected, all_snapshot) => {
                let fix = suggest_missing_file_fix(expected.as_ref(), &all_snapshot);
                diagnostics.push(ScopeDiagnostic {
                    code: Code::F002,
                    anchor: ScopeDiagAnchor::ImportPath { import_idx },
                    args: vec![Arg::Text(raw_path.into()), Arg::Text(fix.into())],
                    safe_replacement: None,
                });
                bind_import_error(&imp.kind, import_idx, &mut bindings, &mut diagnostics);
                None
            }
        };

        let Some(target_path) = resolved else {
            continue;
        };

        let target_exports = exports_of(&target_path);
        match &imp.kind {
            ImportKind::Named(specs) => {
                for (spec_idx, spec) in specs.iter().enumerate() {
                    let binding = if let Some(exports) = target_exports.as_deref() {
                        if let Some(entry) = exports.entries.get(&spec.imported) {
                            if is_visible_to(entry.visibility, file_kind) {
                                FileBinding::ImportedItem(entry.item.clone())
                            } else {
                                let shared_list = format_shared_names(exports, file_kind);
                                diagnostics.push(ScopeDiagnostic {
                                    code: Code::F004,
                                    anchor: ScopeDiagAnchor::ImportSpec {
                                        import_idx,
                                        spec_idx,
                                    },
                                    args: vec![
                                        Arg::Text(spec.imported.as_str().into()),
                                        Arg::Text(target_path.as_str().into()),
                                        Arg::Text(
                                            format!(
                                                "`{}` is not shared with this file kind.{shared_list}",
                                                spec.imported
                                            )
                                            .into(),
                                        ),
                                    ],
                                    safe_replacement: None,
                                });
                                FileBinding::ImportError
                            }
                        } else {
                            let visible: Vec<&str> = exports
                                .visible_names_for(file_kind)
                                .into_iter()
                                .map(Name::as_str)
                                .collect();
                            let suggestion =
                                nearest_name(spec.imported.as_str(), visible.iter().copied());
                            let fix = if exports.private_names.contains(&spec.imported) {
                                let shared_list = format_shared_names(exports, file_kind);
                                format!(
                                    "`{}` is private to `{}`.{shared_list}",
                                    spec.imported,
                                    target_path.as_str()
                                )
                            } else if let Some(s) = suggestion {
                                format!(
                                    "Did you mean `{s}`?{}",
                                    format_shared_names(exports, file_kind)
                                )
                            } else {
                                let shared_list = format_shared_names(exports, file_kind);
                                format!(
                                    "Check the exported names of `{}`.{shared_list}",
                                    target_path.as_str()
                                )
                            };
                            diagnostics.push(ScopeDiagnostic {
                                code: Code::F004,
                                anchor: ScopeDiagAnchor::ImportSpec {
                                    import_idx,
                                    spec_idx,
                                },
                                args: vec![
                                    Arg::Text(spec.imported.as_str().into()),
                                    Arg::Text(target_path.as_str().into()),
                                    Arg::Text(fix.into()),
                                ],
                                safe_replacement: None,
                            });
                            FileBinding::ImportError
                        }
                    } else {
                        FileBinding::ImportError
                    };

                    insert_import_binding(
                        &spec.local,
                        binding,
                        import_idx,
                        spec_idx,
                        &mut bindings,
                        &mut diagnostics,
                    );
                }
            }
            ImportKind::Namespace(local) => {
                insert_import_binding(
                    local,
                    FileBinding::ImportedNamespace {
                        target: ImportTarget::LarosFile(target_path),
                    },
                    import_idx,
                    0,
                    &mut bindings,
                    &mut diagnostics,
                );
            }
            ImportKind::Default(local) => {
                diagnostics.push(ScopeDiagnostic {
                    code: Code::F004,
                    anchor: ScopeDiagAnchor::ImportSpec {
                        import_idx,
                        spec_idx: 0,
                    },
                    args: vec![
                        Arg::Text(local.as_str().into()),
                        Arg::Text(target_path.as_str().into()),
                        Arg::Text(
                            "Laros modules have no default export; use `import { Name } from \"...\"`."
                                .into(),
                        ),
                    ],
                    safe_replacement: None,
                });
                insert_import_binding(
                    local,
                    FileBinding::ImportError,
                    import_idx,
                    0,
                    &mut bindings,
                    &mut diagnostics,
                );
            }
            ImportKind::SideEffect => {}
        }
    }

    FileScope {
        bindings,
        stylesheets,
        diagnostics,
    }
}

fn format_shared_names(exports: &FileExports, importer_kind: FileKind) -> String {
    let names: Vec<&str> = exports
        .visible_names_for(importer_kind)
        .into_iter()
        .map(Name::as_str)
        .collect();
    if names.is_empty() {
        String::new()
    } else {
        format!(" It shares: {}.", names.join(", "))
    }
}
