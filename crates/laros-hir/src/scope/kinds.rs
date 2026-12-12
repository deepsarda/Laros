//! Specialized import binders for npm packages, TypeScript binding files, and static assets.

use std::collections::BTreeMap;

use laros_base::{FilePath, Name};
use laros_diagnostics::{Arg, Code};

use crate::item_tree::ImportKind;

use super::path::{
    LocalLookup, resolve_local_candidate, rewrite_import_path_with_real_case,
    suggest_missing_file_fix,
};
use super::{AssetKind, FileBinding, ImportTarget, ScopeDiagAnchor, ScopeDiagnostic};

pub(super) fn bind_package_import(
    import_idx: usize,
    raw_path: &str,
    kind: &ImportKind,
    bindings: &mut BTreeMap<Name, FileBinding>,
    diagnostics: &mut Vec<ScopeDiagnostic>,
) {
    match kind {
        ImportKind::Named(specs) => {
            for (spec_idx, spec) in specs.iter().enumerate() {
                insert_import_binding(
                    &spec.local,
                    FileBinding::PackageImport {
                        package: raw_path.to_owned(),
                        export_name: Some(spec.imported.clone()),
                    },
                    import_idx,
                    spec_idx,
                    bindings,
                    diagnostics,
                );
            }
        }
        ImportKind::Default(local) => {
            insert_import_binding(
                local,
                FileBinding::PackageImport {
                    package: raw_path.to_owned(),
                    export_name: None,
                },
                import_idx,
                0,
                bindings,
                diagnostics,
            );
        }
        ImportKind::Namespace(local) => {
            insert_import_binding(
                local,
                FileBinding::ImportedNamespace {
                    target: ImportTarget::Package(raw_path.to_owned()),
                },
                import_idx,
                0,
                bindings,
                diagnostics,
            );
        }
        ImportKind::SideEffect => {}
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_binding_file_import(
    file: &FilePath,
    import_idx: usize,
    raw_path: &str,
    kind: &ImportKind,
    exists_exact: &mut impl FnMut(&FilePath) -> bool,
    all_paths: &mut impl FnMut() -> Vec<FilePath>,
    bindings: &mut BTreeMap<Name, FileBinding>,
    diagnostics: &mut Vec<ScopeDiagnostic>,
) {
    match resolve_local_candidate(file, raw_path, exists_exact, all_paths) {
        LocalLookup::Exact(target_path) => {
            let in_bindings = target_path.segments().next() == Some("bindings");
            if !in_bindings {
                diagnostics.push(ScopeDiagnostic {
                    code: Code::F001,
                    anchor: ScopeDiagAnchor::ImportPath { import_idx },
                    args: vec![
                        Arg::Text(
                            format!(
                                "binding file `{}` must live under `bindings/`",
                                target_path.as_str()
                            )
                            .into(),
                        ),
                        Arg::Text("Move this TypeScript binding file into `bindings/`.".into()),
                    ],
                    safe_replacement: None,
                });
                bind_import_error(kind, import_idx, bindings, diagnostics);
                return;
            }
            match kind {
                ImportKind::Named(specs) => {
                    for (spec_idx, spec) in specs.iter().enumerate() {
                        insert_import_binding(
                            &spec.local,
                            FileBinding::BindingFileExport {
                                file: target_path.clone(),
                                export_name: spec.imported.clone(),
                            },
                            import_idx,
                            spec_idx,
                            bindings,
                            diagnostics,
                        );
                    }
                }
                ImportKind::Namespace(local) => {
                    insert_import_binding(
                        local,
                        FileBinding::ImportedNamespace {
                            target: ImportTarget::BindingFile(target_path),
                        },
                        import_idx,
                        0,
                        bindings,
                        diagnostics,
                    );
                }
                ImportKind::Default(local) => {
                    insert_import_binding(
                        local,
                        FileBinding::BindingFileExport {
                            file: target_path,
                            export_name: Name::new("default"),
                        },
                        import_idx,
                        0,
                        bindings,
                        diagnostics,
                    );
                }
                ImportKind::SideEffect => {}
            }
        }
        LocalLookup::WrongCase(real_path) => {
            let suggested = rewrite_import_path_with_real_case(file, raw_path, &real_path, false);
            diagnostics.push(ScopeDiagnostic {
                code: Code::F003,
                anchor: ScopeDiagAnchor::ImportPath { import_idx },
                args: vec![
                    Arg::Text(raw_path.into()),
                    Arg::Text(real_path.as_str().into()),
                    Arg::Text(suggested.clone().into()),
                ],
                safe_replacement: Some(format!("\"{suggested}\"")),
            });
            bind_import_error(kind, import_idx, bindings, diagnostics);
        }
        LocalLookup::Missing(expected, all_snapshot) => {
            let fix = suggest_missing_file_fix(expected.as_ref(), &all_snapshot);
            diagnostics.push(ScopeDiagnostic {
                code: Code::F002,
                anchor: ScopeDiagAnchor::ImportPath { import_idx },
                args: vec![Arg::Text(raw_path.into()), Arg::Text(fix.into())],
                safe_replacement: None,
            });
            bind_import_error(kind, import_idx, bindings, diagnostics);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_asset_import(
    file: &FilePath,
    import_idx: usize,
    raw_path: &str,
    asset_kind: AssetKind,
    kind: &ImportKind,
    exists_exact: &mut impl FnMut(&FilePath) -> bool,
    all_paths: &mut impl FnMut() -> Vec<FilePath>,
    bindings: &mut BTreeMap<Name, FileBinding>,
    diagnostics: &mut Vec<ScopeDiagnostic>,
) {
    match resolve_local_candidate(file, raw_path, exists_exact, all_paths) {
        LocalLookup::Exact(target_path) => match kind {
            ImportKind::Default(local) => {
                insert_import_binding(
                    local,
                    FileBinding::Asset {
                        file: target_path,
                        kind: asset_kind,
                    },
                    import_idx,
                    0,
                    bindings,
                    diagnostics,
                );
            }
            ImportKind::Named(_) | ImportKind::Namespace(_) | ImportKind::SideEffect => {
                diagnostics.push(ScopeDiagnostic {
                    code: Code::F004,
                    anchor: ScopeDiagAnchor::ImportPath { import_idx },
                    args: vec![
                        Arg::Text(raw_path.into()),
                        Arg::Text(target_path.as_str().into()),
                        Arg::Text(
                            "Import an asset with one name: `import hero from \"./hero.png\"`."
                                .into(),
                        ),
                    ],
                    safe_replacement: None,
                });
                bind_import_error(kind, import_idx, bindings, diagnostics);
            }
        },
        LocalLookup::WrongCase(real_path) => {
            let suggested = rewrite_import_path_with_real_case(file, raw_path, &real_path, false);
            diagnostics.push(ScopeDiagnostic {
                code: Code::F003,
                anchor: ScopeDiagAnchor::ImportPath { import_idx },
                args: vec![
                    Arg::Text(raw_path.into()),
                    Arg::Text(real_path.as_str().into()),
                    Arg::Text(suggested.clone().into()),
                ],
                safe_replacement: Some(format!("\"{suggested}\"")),
            });
            bind_import_error(kind, import_idx, bindings, diagnostics);
        }
        LocalLookup::Missing(expected, all_snapshot) => {
            let fix = suggest_missing_file_fix(expected.as_ref(), &all_snapshot);
            diagnostics.push(ScopeDiagnostic {
                code: Code::F002,
                anchor: ScopeDiagAnchor::ImportPath { import_idx },
                args: vec![Arg::Text(raw_path.into()), Arg::Text(fix.into())],
                safe_replacement: None,
            });
            bind_import_error(kind, import_idx, bindings, diagnostics);
        }
    }
}

pub(super) fn insert_import_binding(
    local: &Name,
    binding: FileBinding,
    import_idx: usize,
    spec_idx: usize,
    bindings: &mut BTreeMap<Name, FileBinding>,
    diagnostics: &mut Vec<ScopeDiagnostic>,
) {
    if local.as_str() == "<missing>" {
        return;
    }
    if bindings.contains_key(local) {
        diagnostics.push(ScopeDiagnostic {
            code: Code::F005,
            anchor: ScopeDiagAnchor::ImportSpec {
                import_idx,
                spec_idx,
            },
            args: vec![Arg::Text(local.as_str().into())],
            safe_replacement: None,
        });
    } else {
        bindings.insert(local.clone(), binding);
    }
}

pub(super) fn bind_import_error(
    kind: &ImportKind,
    import_idx: usize,
    bindings: &mut BTreeMap<Name, FileBinding>,
    diagnostics: &mut Vec<ScopeDiagnostic>,
) {
    match kind {
        ImportKind::Named(specs) => {
            for (spec_idx, spec) in specs.iter().enumerate() {
                insert_import_binding(
                    &spec.local,
                    FileBinding::ImportError,
                    import_idx,
                    spec_idx,
                    bindings,
                    diagnostics,
                );
            }
        }
        ImportKind::Default(local) | ImportKind::Namespace(local) => {
            insert_import_binding(
                local,
                FileBinding::ImportError,
                import_idx,
                0,
                bindings,
                diagnostics,
            );
        }
        ImportKind::SideEffect => {}
    }
}
