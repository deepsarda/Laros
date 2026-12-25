//! [`ScopeResolver`]: the state of one file's scope while it's built, with the binders for
//! npm packages, TypeScript binding files, static assets and local files.

use std::collections::BTreeMap;

use laros_base::{FilePath, ImportKey, Name};
use laros_diagnostics::{
    Anchor, Arg, Diagnostic, Edit, ImportPart, ItemPart, Message,
    messages::{F002, F003, F005, F021, F022, F033, F051, F053, F054},
};

use crate::declared::{imported_from, item_declared, right_name};
use crate::item_tree::{ImportKind, ImportSpec, Item, ItemTree};

use super::path::{
    LocalLookup, LocalTarget, file_named_like_script, is_in_bindings, nearest_sibling,
    resolve_local_candidate, rewrite_import_path_with_real_case, script_extension,
};
use super::{AssetKind, FileBinding, FileScope, ImportTarget, LostNames, ProjectView};

/// Shared mutable state for resolving a single file's top-level declarations and imports.
///
/// Its bindings, stylesheets and diagnostics change only through its methods, so the
/// "first declaration wins, a second is `F005`" rule lives in one place.
pub(super) struct ScopeResolver<'a> {
    file: &'a FilePath,
    project: &'a dyn ProjectView,
    /// The key of each import of the file, in the tree's order.
    import_keys: Vec<ImportKey>,
    /// The path of each import of the file, as written, in the tree's order.
    import_paths: Vec<String>,
    bindings: BTreeMap<Name, FileBinding>,
    declared_as: BTreeMap<Name, Arg>,
    lost: LostNames,
    stylesheets: Vec<String>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> ScopeResolver<'a> {
    pub(super) fn new(file: &'a FilePath, tree: &ItemTree, project: &'a dyn ProjectView) -> Self {
        Self {
            file,
            project,
            import_keys: tree.import_keys(file).collect(),
            import_paths: tree
                .imports
                .iter()
                .map(|import| import.path.clone().unwrap_or_default())
                .collect(),
            bindings: BTreeMap::new(),
            declared_as: BTreeMap::new(),
            lost: LostNames {
                refused: tree.refused_names.clone(),
                ..LostNames::default()
            },
            stylesheets: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    /// The anchor of `part` of the file's `index`th import.
    pub(super) fn import_anchor(&self, index: usize, part: ImportPart) -> Anchor {
        self.import_keys.get(index).map_or_else(
            || Anchor::File(self.file.clone()),
            |import| Anchor::Import {
                import: import.clone(),
                part,
            },
        )
    }

    /// The anchor of the `spec`th name of the file's `index`th import.
    pub(super) fn specifier_anchor(&self, index: usize, spec: usize) -> Anchor {
        self.import_anchor(index, ImportPart::Specifier(place_in_list(spec)))
    }

    /// Binds a top-level declaration's name (Scope, rule 1), or reports `F005` at it when the
    /// file already declares that name. One that lost its name to an error is noted instead.
    pub(super) fn bind_item(&mut self, item: &Item) {
        if item.name.is_missing() {
            self.lost.declarations.insert(item.key.kind);
            return;
        }
        let at = Anchor::Item {
            item: item.key.clone(),
            part: ItemPart::Name,
        };
        let what = item_declared(&item.key);
        self.bind(
            &item.name,
            FileBinding::LocalItem(item.key.clone()),
            at,
            what,
        );
    }

    /// Binds `name`, declared at `at` as `what`, or reports `F005` there, naming what the file
    /// first declared it as, unless [one of the two starts with the wrong
    /// letter](FileBinding::is_misnamed_beside), which has its error. The name that one is to
    /// have is noted, for the uses that have it already.
    fn bind(&mut self, name: &Name, binding: FileBinding, at: Anchor, what: Arg) {
        if let Some(capitalized) = binding.is_named_capitalized(name) {
            self.lost.to_be.extend(right_name(name, capitalized));
        }
        if let Some(first) = self.declared_as.get(name) {
            let one_is_misnamed = binding.is_named_capitalized(name).is_some_and(|this| {
                self.bindings
                    .get(name)
                    .is_some_and(|first| first.is_misnamed_beside(name, this))
            });
            if !one_is_misnamed {
                self.diagnostics.push(Diagnostic::new(
                    F005 {
                        name: name.clone(),
                        first: first.clone(),
                    },
                    at,
                ));
            }
            self.lost.refused.insert(name.clone());
        } else {
            self.bindings.insert(name.clone(), binding);
            self.declared_as.insert(name.clone(), what);
        }
    }

    /// Records an npm package stylesheet imported for its side effect.
    pub(super) fn add_stylesheet(&mut self, path: &str) {
        self.stylesheets.push(path.to_owned());
    }

    /// Reports a scope diagnostic.
    pub(super) fn report(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Reports `message` at the path of the file's `index`th import.
    pub(super) fn report_at_path(&mut self, index: usize, message: impl Into<Message>) {
        let at = self.import_anchor(index, ImportPart::Path);
        self.report(Diagnostic::new(message, at));
    }

    /// Reports `message` at the `spec`th name of the file's `index`th import.
    pub(super) fn report_at_specifier(
        &mut self,
        index: usize,
        spec: usize,
        message: impl Into<Message>,
    ) {
        let at = self.specifier_anchor(index, spec);
        self.report(Diagnostic::new(message, at));
    }

    /// The scope, and the errors reported while it was built.
    pub(super) fn finish(self) -> (FileScope, Vec<Diagnostic>) {
        let scope = FileScope {
            bindings: self.bindings,
            declared_as: self.declared_as,
            lost: self.lost,
            stylesheets: self.stylesheets,
        };
        (scope, self.diagnostics)
    }

    /// Resolves a local import candidate (`./...`, `../...`, `~/...`), emitting `F003` (wrong
    /// case), `F002` (missing file), `F053` or `F054` (a missing one named like a script) or
    /// `F022` (a path out of the project), and binding all imported names as `ImportError` on
    /// failure so downstream uses do not cascade.
    pub(super) fn resolve_local_file(
        &mut self,
        index: usize,
        raw_path: &str,
        candidate_raw: &str,
        target_kind: LocalTarget,
        kind: &ImportKind,
    ) -> Option<FilePath> {
        match resolve_local_candidate(self.file, candidate_raw, target_kind, self.project) {
            LocalLookup::Exact(target_path) => return Some(target_path),
            LocalLookup::WrongCase(real_path) => {
                let suggested = rewrite_import_path_with_real_case(
                    self.file,
                    raw_path,
                    &real_path,
                    target_kind,
                );
                let at = self.import_anchor(index, ImportPart::Path);
                let diagnostic = Diagnostic::new(
                    F003 {
                        found: raw_path,
                        file: Arg::At(Anchor::File(real_path.clone())),
                        right: suggested.as_str(),
                    },
                    at.clone(),
                )
                .with_edit(Edit::safe_replace(at, format!("\"{suggested}\"")));
                self.report(diagnostic);
            }
            // Which one is meant follows from the errors of their names.
            LocalLookup::Several => {}
            LocalLookup::Missing(..) if self.report_script(index, raw_path) => {}
            LocalLookup::Missing(expected, all_files) => {
                let near = nearest_sibling(&expected, target_kind, self.file, &all_files);
                let (found, file) = (raw_path, expected.as_str());
                match near {
                    Some(near) => self.report_at_path(index, F002::Near { found, file, near }),
                    None => self.report_at_path(index, F002::Unknown { found, file }),
                }
            }
            LocalLookup::OutsideProject => {
                self.report_at_path(index, F022 { path: raw_path });
            }
        }
        // Still bind the names as `ImportError`, so their uses don't cascade.
        self.bind_import_error(kind, index);
        None
    }

    /// Reports the import path `raw_path`, which names no file an import can, when it has a
    /// script's extension, and says whether it has: `F053` when there's no such script but a file
    /// of that name an import can name, and otherwise `F054`.
    fn report_script(&mut self, index: usize, raw_path: &str) -> bool {
        let Some(ext) = script_extension(raw_path) else {
            return false;
        };
        let at = self.import_anchor(index, ImportPart::Path);
        let (path, ending) = (raw_path, format!(".{ext}"));
        let error = match file_named_like_script(self.file, raw_path, ext, self.project) {
            Some((file, right)) => {
                let edit = Edit::safe_replace(at.clone(), format!("\"{right}\""));
                let file = Arg::At(Anchor::File(file));
                Diagnostic::new(
                    F053 {
                        path,
                        ending,
                        file,
                        right,
                    },
                    at,
                )
                .with_edit(edit)
            }
            None => Diagnostic::new(F054 { path, ending }, at),
        };
        self.report(error);
        true
    }

    pub(super) fn bind_package_import(&mut self, index: usize, raw_path: &str, kind: &ImportKind) {
        match kind {
            ImportKind::Named(specs) => {
                self.bind_named_specs(specs, index, |_, _, spec| FileBinding::PackageImport {
                    package: raw_path.to_owned(),
                    export_name: Some(spec.imported.clone()),
                });
            }
            ImportKind::Default(local) => {
                self.insert_import_binding(
                    local,
                    FileBinding::PackageImport {
                        package: raw_path.to_owned(),
                        export_name: None,
                    },
                    index,
                    0,
                );
            }
            ImportKind::Namespace(local) => {
                self.insert_import_binding(
                    local,
                    FileBinding::ImportedNamespace {
                        target: ImportTarget::Package(raw_path.to_owned()),
                    },
                    index,
                    0,
                );
            }
            ImportKind::SideEffect => {}
        }
    }

    pub(super) fn resolve_binding_file_import(
        &mut self,
        index: usize,
        raw_path: &str,
        kind: &ImportKind,
    ) {
        let Some(target_path) =
            self.resolve_local_file(index, raw_path, raw_path, LocalTarget::BindingFile, kind)
        else {
            return;
        };
        if !is_in_bindings(&target_path) {
            let file = Arg::At(Anchor::File(target_path.clone()));
            self.report_at_path(index, F021 { file });
            self.bind_import_error(kind, index);
            return;
        }
        match kind {
            ImportKind::Named(specs) => {
                self.bind_named_specs(specs, index, |_, _, spec| FileBinding::BindingFileExport {
                    file: target_path.clone(),
                    export_name: spec.imported.clone(),
                });
            }
            ImportKind::Namespace(local) => {
                self.insert_import_binding(
                    local,
                    FileBinding::ImportedNamespace {
                        target: ImportTarget::BindingFile(target_path),
                    },
                    index,
                    0,
                );
            }
            ImportKind::Default(local) => {
                self.insert_import_binding(
                    local,
                    FileBinding::BindingFileExport {
                        file: target_path,
                        export_name: Name::new("default"),
                    },
                    index,
                    0,
                );
            }
            ImportKind::SideEffect => {}
        }
    }

    pub(super) fn resolve_asset_import(
        &mut self,
        index: usize,
        raw_path: &str,
        asset_kind: AssetKind,
        kind: &ImportKind,
    ) {
        let Some(target_path) =
            self.resolve_local_file(index, raw_path, raw_path, LocalTarget::Asset, kind)
        else {
            return;
        };
        match kind {
            ImportKind::Default(local) => {
                self.insert_import_binding(
                    local,
                    FileBinding::Asset {
                        file: target_path,
                        kind: asset_kind,
                    },
                    index,
                    0,
                );
            }
            ImportKind::Named(_) | ImportKind::Namespace(_) | ImportKind::SideEffect => {
                self.report_at_path(index, F033 { path: raw_path });
                self.bind_import_error(kind, index);
            }
        }
    }

    /// Binds `local`, the `spec`th name of the file's `index`th import. One that error recovery
    /// lost is noted instead.
    pub(super) fn insert_import_binding(
        &mut self,
        local: &Name,
        binding: FileBinding,
        index: usize,
        spec: usize,
    ) {
        if local.is_missing() {
            self.lost.imports = true;
            return;
        }
        let at = self.specifier_anchor(index, spec);
        let path = self.import_paths.get(index).map_or("", String::as_str);
        let what = imported_from(path, at.clone());
        self.bind(local, binding, at, what);
    }

    /// Reports `F051` at each empty name `"" as x` of the file's `index`th import, whatever its
    /// path names: an empty name is no export of anything. One beside a missing `,` may be what
    /// is left of another name, so the syntax error there is the only one.
    pub(super) fn report_empty_names(&mut self, index: usize, kind: &ImportKind) {
        let ImportKind::Named(specs) = kind else {
            return;
        };
        for (spec_idx, spec) in specs.iter().enumerate() {
            if spec.renames_an_empty_name() && !spec.misses_comma {
                let part = ImportPart::Imported(place_in_list(spec_idx));
                let at = self.import_anchor(index, part);
                self.report(Diagnostic::new(F051 {}, at));
            }
        }
    }

    /// Binds each name of `import { … }` to what `binding` gives it (called with the resolver,
    /// the name's place in the list and the name). A name whose imported part is missing binds
    /// as `ImportError` without asking `binding`, so nothing follows from it: a keyword the
    /// parser already reported, or an empty string ([`Self::report_empty_names`]). One beside a
    /// missing `,` may be a part of another name, like the `type` of JavaScript's
    /// `{ type User }`, so unless it's found it declares nothing, and its uses are no second
    /// error.
    pub(super) fn bind_named_specs(
        &mut self,
        specs: &[ImportSpec],
        index: usize,
        mut binding: impl FnMut(&mut Self, usize, &ImportSpec) -> FileBinding,
    ) {
        for (spec_idx, spec) in specs.iter().enumerate() {
            let bound = if spec.imported.is_missing() {
                FileBinding::ImportError
            } else {
                binding(self, spec_idx, spec)
            };
            let is_sure = !spec.misses_comma || matches!(bound, FileBinding::ImportedItem(_));
            if !is_sure && !spec.local.is_missing() {
                self.lost.refused.insert(spec.local.clone());
            } else {
                self.insert_import_binding(&spec.local, bound, index, spec_idx);
            }
        }
    }

    pub(super) fn bind_import_error(&mut self, kind: &ImportKind, index: usize) {
        match kind {
            ImportKind::Named(specs) => {
                self.bind_named_specs(specs, index, |_, _, _| FileBinding::ImportError);
            }
            ImportKind::Default(local) | ImportKind::Namespace(local) => {
                self.insert_import_binding(local, FileBinding::ImportError, index, 0);
            }
            ImportKind::SideEffect => {}
        }
    }
}

/// The place of an import's `spec`th name in its list, as an anchor counts it.
fn place_in_list(spec: usize) -> u32 {
    u32::try_from(spec).unwrap_or(u32::MAX)
}
