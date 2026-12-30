//! [`ScopeResolver`]: the state of one file's scope while it's built, with the binders for
//! npm packages, TypeScript binding files, static assets and local files.

use std::collections::BTreeMap;

use laros_base::{FilePath, ImportKey, Name};
use laros_diagnostics::{
    Anchor, Arg, Diagnostic, Edit, ImportPart, ItemPart, Message,
    messages::{F002, F003, F021, F022, F024, F027, F033, F062, F063},
};

use crate::declared::{right_name, taken_in_file};
use crate::item_tree::{ImportKind, ImportSpec, Item, ItemTree, Signature};

use super::path::{
    LocalLookup, LocalTarget, binding_file_without_ending, is_in_bindings, kind_of_asset,
    named_like_script, nearest_sibling, resolve_local_candidate,
    rewrite_import_path_with_real_case, script_extension,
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
    bindings: BTreeMap<Name, FileBinding>,
    declared_at: BTreeMap<Name, Anchor>,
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
            bindings: BTreeMap::new(),
            declared_at: BTreeMap::new(),
            lost: LostNames {
                refused: tree.refused_names.clone(),
                without_a_type: tree.assigned_names.clone(),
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
            // The value in `const { a, b } = c`, with no type either, has lost none: `a` and `b` are declared.
            if !matches!(item.signature, Signature::Constant { has_type: false }) {
                self.lost.declarations.insert(item.key.kind);
            }
            return;
        }
        let at = Anchor::Item {
            item: item.key.clone(),
            part: ItemPart::Name,
        };
        self.bind(&item.name, FileBinding::LocalItem(item.key.clone()), at);
    }

    /// Binds `name`, declared at `at`, or reports `F005` there, naming what the file
    /// first declared it as. The name that one with the wrong first letter is to have is noted, for the
    /// uses that have it already.
    fn bind(&mut self, name: &Name, binding: FileBinding, at: Anchor) {
        if let Some(capitalized) = binding.is_named_capitalized(name) {
            self.lost.to_be.extend(right_name(name, capitalized));
        }
        if let Some(first) = self.declared_at.get(name) {
            let by_import = matches!(at, Anchor::Import { .. });
            let message = taken_in_file(name, first, by_import);
            self.diagnostics.push(Diagnostic::new(message, at));
            self.lost.refused.insert(name.clone());
        } else {
            self.bindings.insert(name.clone(), binding);
            self.declared_at.insert(name.clone(), at);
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

    /// Reports `message` at the path of the file's `index`th import, where `right` is meant instead.
    fn report_path(&mut self, index: usize, message: impl Into<Message>, right: &str, safe: bool) {
        let at = self.import_anchor(index, ImportPart::Path);
        let edit = Edit {
            safe,
            ..Edit::unsafe_replace(at.clone(), format!("\"{right}\""))
        };
        self.report(Diagnostic::new(message, at).with_edit(edit));
    }

    /// Reports the import path `written`, which starts as one of another tool, where `right` is Laros's.
    pub(super) fn report_start(&mut self, index: usize, written: &str, right: &str) {
        if written.starts_with('/') {
            let found = written;
            self.report_at_path(index, F002::FromTheSite { found, right });
        } else {
            self.report_path(index, F002::OtherStart { right }, right, true);
        }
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

    /// Reports `message` at the `spec`th name of the file's `index`th import, where `near` is meant
    /// instead. An `as` after it stays.
    pub(super) fn report_imported_name(
        &mut self,
        index: usize,
        spec: usize,
        message: Message,
        near: Option<&Name>,
    ) {
        let imported = self.import_anchor(index, ImportPart::Imported(place_in_list(spec)));
        let mut error = Diagnostic::new(message, self.specifier_anchor(index, spec));
        error.edit = near.map(|near| Edit::unsafe_replace(imported, near.as_str()));
        self.report(error);
    }

    /// The scope, and the errors reported while it was built.
    pub(super) fn finish(self) -> (FileScope, Vec<Diagnostic>) {
        let scope = FileScope {
            bindings: self.bindings,
            declared_at: self.declared_at,
            lost: self.lost,
            stylesheets: self.stylesheets,
        };
        (scope, self.diagnostics)
    }

    /// Resolves a local import candidate (`./...`, `../...`, `~/...`), emitting `F003` (wrong
    /// case), `F002` (missing file), `F027` or `F024` (a missing one, where the ending says why) or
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
        let rewritten = |file: &FilePath| {
            rewrite_import_path_with_real_case(self.file, raw_path, file, target_kind)
        };
        match resolve_local_candidate(self.file, candidate_raw, target_kind, self.project) {
            LocalLookup::Exact(target_path) => return Some(target_path),
            LocalLookup::WrongCase(real_path) => {
                let right = rewritten(&real_path);
                let right = right.as_str();
                self.report_path(index, F003::Path { right }, right, true);
            }
            // Which one is meant follows from the errors of their names.
            LocalLookup::Several => {}
            LocalLookup::Missing(ref expected, _)
                if self.report_ending(index, raw_path, expected, target_kind) => {}
            LocalLookup::Missing(expected, all_files) => {
                let found = raw_path;
                match nearest_sibling(&expected, target_kind, self.file, &all_files) {
                    Some(near) => {
                        let near = rewritten(&near);
                        let near = near.as_str();
                        self.report_path(index, F002::Near { found, near }, near, false);
                    }
                    None => {
                        let file = expected.as_str();
                        self.report_at_path(index, F002::Unknown { found, file });
                    }
                }
            }
            LocalLookup::OutsideProject => self.report_at_path(index, F022 {}),
        }
        // Still bind the names as `ImportError`, so their uses don't cascade.
        self.bind_import_error(kind, index);
        None
    }

    /// Reports the import path `raw_path`, which names no `target_kind` of the project, not even
    /// `expected`, when its ending says why, and says whether it does: `F027` when a file of that name has
    /// another ending, or a binding file has one that the path leaves off, and otherwise `F024` for
    /// JavaScript of one's own.
    fn report_ending(
        &mut self,
        index: usize,
        raw_path: &str,
        expected: &FilePath,
        target_kind: LocalTarget,
    ) -> bool {
        let Some(ext) = script_extension(raw_path) else {
            let whole = (target_kind == LocalTarget::LarosFile && is_in_bindings(expected))
                .then(|| binding_file_without_ending(self.file, raw_path, self.project));
            let Some(right) = whole.flatten() else {
                return false;
            };
            let right = right.as_str();
            self.report_path(index, F027::MissingEnding { right }, right, true);
            return true;
        };
        match named_like_script(self.file, raw_path, ext, self.project) {
            Some((LocalTarget::LarosFile, right)) => {
                let right = right.as_str();
                self.report_path(index, F027::LarosFile { right }, right, true);
            }
            Some((LocalTarget::BindingFile | LocalTarget::Asset, right)) => {
                let right = right.as_str();
                self.report_path(index, F027::WrongEnding { right }, right, true);
            }
            // It may be a binding file with another name.
            None if ext.eq_ignore_ascii_case("ts") => return false,
            None => self.report_at_path(index, F024::Script {}),
        }
        true
    }

    pub(super) fn bind_package_import(&mut self, index: usize, raw_path: &str, kind: &ImportKind) {
        if let Some(package) = self.project.unreadable_package(raw_path) {
            self.report_at_path(index, F062 { package });
        }
        let target = ImportTarget::Package(raw_path.to_owned());
        match kind {
            ImportKind::Named(specs) => {
                self.bind_named_specs(specs, index, |this, spec_idx, spec| {
                    let name = &spec.imported;
                    let error = this.project.error_of_import(&target, name, &spec.local);
                    if let Some((message, near)) = error {
                        this.report_imported_name(index, spec_idx, message, near.as_ref());
                    }
                    FileBinding::PackageImport {
                        package: raw_path.to_owned(),
                        export_name: Some(name.clone()),
                    }
                });
            }
            ImportKind::Default(local) => {
                let error = self
                    .project
                    .error_of_import(&target, &Name::new("default"), local);
                if let Some((message, _)) = error {
                    self.report_at_specifier(index, 0, message);
                }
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
                    FileBinding::ImportedNamespace { target },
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
            self.report_at_path(index, F021 {});
            self.bind_import_error(kind, index);
            return;
        }
        if let Some(line) = self.project.broken_line_of(&target_path) {
            let file = Arg::At(Anchor::File(target_path.clone()));
            let line = Arg::Count(line);
            self.report_at_path(index, F063::Broken { file, line });
        }
        let target = ImportTarget::BindingFile(target_path.clone());
        match kind {
            ImportKind::Named(specs) => {
                self.bind_named_specs(specs, index, |this, spec_idx, spec| {
                    let name = &spec.imported;
                    let error = this.project.error_of_import(&target, name, &spec.local);
                    if let Some((message, near)) = error {
                        this.report_imported_name(index, spec_idx, message, near.as_ref());
                    }
                    FileBinding::BindingFileExport {
                        file: target_path.clone(),
                        export_name: name.clone(),
                    }
                });
            }
            ImportKind::Namespace(local) => {
                self.insert_import_binding(
                    local,
                    FileBinding::ImportedNamespace { target },
                    index,
                    0,
                );
            }
            ImportKind::Default(local) => {
                let name = Name::new("default");
                let error = self.project.error_of_import(&target, &name, local);
                if let Some((message, _)) = error {
                    self.report_at_specifier(index, 0, message);
                }
                self.insert_import_binding(
                    local,
                    FileBinding::BindingFileExport {
                        file: target_path,
                        export_name: name,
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
                self.report_names_of_asset(index, raw_path, asset_kind, kind);
                self.bind_import_error(kind, index);
            }
        }
    }

    /// `F033` for an asset that's imported with braces, a `* as` or no name: at the one name that it
    /// has, or else at the path. The quick fix leaves that name alone.
    fn report_names_of_asset(
        &mut self,
        index: usize,
        raw_path: &str,
        asset_kind: AssetKind,
        kind: &ImportKind,
    ) {
        let one = match kind {
            ImportKind::Named(specs) => match specs.as_slice() {
                [only] => Some(&only.local),
                _ => None,
            },
            ImportKind::Namespace(local) => Some(local),
            ImportKind::Default(_) | ImportKind::SideEffect => None,
        };
        let one = one.filter(|name| !name.is_missing());
        let message: Message = if asset_kind == AssetKind::Svg {
            F033::Drawing {}.into()
        } else {
            let what = kind_of_asset(raw_path);
            F033::OneName { what }.into()
        };
        let Some(name) = one else {
            self.report_at_path(index, message);
            return;
        };
        let mut error = Diagnostic::new(message, self.specifier_anchor(index, 0));
        // An SVG is a component, whose name has a capital letter.
        if asset_kind != AssetKind::Svg || name.as_str().starts_with(|c: char| c.is_uppercase()) {
            let names = self.import_anchor(index, ImportPart::Names);
            error.edit = Some(Edit::safe_replace(names, name.as_str()));
        }
        self.report(error);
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
        self.bind(local, binding, at);
    }

    /// Binds each name of `import { … }` to what `binding` gives it (called with the resolver,
    /// the name's place in the list and the name). A name whose imported part is missing binds
    /// as `ImportError` without asking `binding`, so nothing follows from it: the parser already
    /// reported a keyword there, or an empty string.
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
            self.insert_import_binding(&spec.local, bound, index, spec_idx);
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
