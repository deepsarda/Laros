//! Top-level file scope resolution: a file's declarations, then its imports in written order
//! (Language specification → Modules → Imports; Compiler → 10. The front end → Name
//! resolution → Imports).

use std::sync::Arc;

use laros_base::FilePath;
use laros_diagnostics::words::{self, Place};
use laros_diagnostics::{
    Anchor, Arg, Diagnostic, Edit, ImportPart, Message, NoteId,
    messages::{F024, F027, F031, F050},
};

use crate::exports::{FileExports, shares_nothing_with};
use crate::file_kind::{FileKind, classify_file_kind};
use crate::item_tree::{Import, ImportKind, ItemTree};

use super::path::{
    LocalTarget, classify_asset_extension, extension_of, is_local_path, with_laros_ending,
};
use super::repeated::repeated_names;
use super::resolver::ScopeResolver;
use super::shared_name::{FoundName, SharedName};
use super::{FileBinding, FileScope, ImportTarget, ProjectView};

/// Resolves a file's imports and top-level declarations into a position-free [`FileScope`] and
/// its errors, against a project of the files in `file_list` whose exports `exports_of` gives.
pub fn resolve_file_scope<'a>(
    file: &FilePath,
    file_kind: FileKind,
    tree: &ItemTree,
    file_list: &[FilePath],
    exports_of: impl Fn(&FilePath) -> Option<&'a FileExports>,
) -> (FileScope, Vec<Diagnostic>) {
    let project = ListedProject {
        files: file_list,
        exports_of,
    };
    resolve_file_scope_in(file, file_kind, tree, &project)
}

/// A project of listed files, for [`resolve_file_scope`].
struct ListedProject<'f, F> {
    files: &'f [FilePath],
    exports_of: F,
}

impl<'a, F> ProjectView for ListedProject<'_, F>
where
    F: Fn(&FilePath) -> Option<&'a FileExports>,
{
    fn has_file(&self, path: &FilePath) -> bool {
        self.files.contains(path)
    }

    fn all_files(&self) -> Vec<FilePath> {
        let mut files = self.files.to_vec();
        files.sort();
        files
    }

    fn exports_of(&self, path: &FilePath) -> Option<Arc<FileExports>> {
        (self.exports_of)(path).map(|exports| Arc::new(exports.clone()))
    }
}

/// Resolves a file's imports and top-level declarations into a position-free [`FileScope`],
/// reading the rest of the project through `project`. Beside it are the errors, at their imports
/// and declarations: those of the imports, of a name declared twice, and of one written twice in
/// a list of a declaration or taken by a type parameter of one.
pub fn resolve_file_scope_in(
    file: &FilePath,
    file_kind: FileKind,
    tree: &ItemTree,
    project: &dyn ProjectView,
) -> (FileScope, Vec<Diagnostic>) {
    let mut resolver = ScopeResolver::new(file, tree, project);

    // Declarations and imports bind in written order, so of two of one name the later is the
    // one redeclared (Scope, rule 3). Every name is visible throughout the file all the same
    // (rule 1): binding only settles which of two is first.
    let mut imports = tree.imports.iter().enumerate().peekable();
    for (position, item) in tree.items.iter().enumerate() {
        while let Some((index, import)) = imports.next_if(|(_, import)| {
            usize::try_from(import.items_before).unwrap_or(usize::MAX) <= position
        }) {
            resolve_import(&mut resolver, project, file_kind, index, import);
        }
        if item.key.kind.has_file_scope_name() {
            resolver.bind_item(item);
        }
    }
    for (index, import) in imports {
        resolve_import(&mut resolver, project, file_kind, index, import);
    }

    let (scope, mut diagnostics) = resolver.finish();
    diagnostics.extend(repeated_names(tree, &scope));
    (scope, diagnostics)
}

/// Resolves `import`, the file's `index`th.
fn resolve_import(
    resolver: &mut ScopeResolver<'_>,
    project: &dyn ProjectView,
    file_kind: FileKind,
    index: usize,
    import: &Import,
) {
    let kind = &import.kind;
    if !import
        .path
        .as_deref()
        .is_some_and(names_a_file_with_no_exports)
    {
        resolver.report_empty_names(index, kind);
    }
    let Some(raw_path) = import.path.as_deref() else {
        resolver.bind_import_error(kind, index);
        return;
    };
    if raw_path.is_empty() {
        let write = match kind {
            ImportKind::SideEffect => NoteId::WriteStylesheetPath,
            ImportKind::Named(_) | ImportKind::Default(_) | ImportKind::Namespace(_) => {
                NoteId::WriteImportPath
            }
        };
        resolver.report_at_path(index, F050 { fix: write });
        resolver.bind_import_error(kind, index);
        return;
    }

    let extension = extension_of(raw_path);
    let refused = extension
        .filter(|_| is_local_path(raw_path))
        .and_then(Refused::of);

    // An import with no names brings in a package's stylesheet, and nothing else (rule 12). For an
    // asset, the error says how to give it one.
    let asset_kind = extension.and_then(classify_asset_extension);
    if matches!(kind, ImportKind::SideEffect) && !(is_local_path(raw_path) && asset_kind.is_some())
    {
        if let Some(refused @ (Refused::Json | Refused::Font | Refused::LocalCss)) = refused {
            let diagnostic = refused.diagnostic(resolver, index, raw_path);
            resolver.report(diagnostic);
        } else if raw_path.ends_with(".css") {
            resolver.add_stylesheet(raw_path);
        } else {
            let whole = resolver.import_anchor(index, ImportPart::Whole);
            let without = Edit::unsafe_replace(whole.clone(), "");
            resolver.report(Diagnostic::new(F024::NoNames {}, whole).with_edit(without));
        }
        return;
    }

    if !is_local_path(raw_path) {
        match words::row(raw_path, Place::Package) {
            Some(row) => resolver.refuse_package(index, raw_path, row, kind),
            None => resolver.bind_package_import(index, raw_path, kind),
        }
        return;
    }

    if raw_path
        .len()
        .checked_sub(3)
        .is_some_and(|i| raw_path.as_bytes()[i..].eq_ignore_ascii_case(b".ts"))
    {
        resolver.resolve_binding_file_import(index, raw_path, kind);
        return;
    }

    if let Some(asset_kind) = asset_kind {
        resolver.resolve_asset_import(index, raw_path, asset_kind, kind);
        return;
    }
    if let Some(refused) = refused {
        let diagnostic = refused.diagnostic(resolver, index, raw_path);
        resolver.report(diagnostic);
        resolver.bind_import_error(kind, index);
        return;
    }

    // A Laros file: its path with `.lr`, in exact letter case first.
    let candidate = with_laros_ending(raw_path);
    let Some(target) =
        resolver.resolve_local_file(index, raw_path, &candidate, LocalTarget::LarosFile, kind)
    else {
        return;
    };
    if let Some(of) = shares_nothing_with(classify_file_kind(&target).kind, file_kind) {
        let file = Arg::At(Anchor::File(target));
        resolver.report_at_path(index, F031 { file, kind: of });
        resolver.bind_import_error(kind, index);
        return;
    }
    let exports = project.exports_of(&target);
    match kind {
        ImportKind::Named(specs) => {
            resolver.bind_named_specs(specs, index, |resolver, spec_idx, spec| {
                let Some(exports) = exports.as_deref() else {
                    return FileBinding::ImportError;
                };
                let name = SharedName {
                    name: &spec.imported,
                    file: &target,
                    exports,
                    importer: file_kind,
                };
                bind_shared_name(resolver, index, spec_idx, &name, spec.misses_comma)
            });
        }
        ImportKind::Namespace(local) => {
            resolver.insert_import_binding(
                local,
                FileBinding::ImportedNamespace {
                    target: ImportTarget::LarosFile {
                        file: target,
                        path: raw_path.to_owned(),
                    },
                },
                index,
                0,
            );
        }
        ImportKind::Default(local) => {
            // A name error recovery lost has its error already, and nothing says it was one
            // name rather than some in braces.
            let written = "import X from";
            if !local.is_missing()
                && let Some(row) = words::row(written, Place::Import)
            {
                let at = resolver.specifier_anchor(index, 0);
                resolver.report(Diagnostic::of_word(row, written, at));
            }
            resolver.insert_import_binding(local, FileBinding::ImportError, index, 0);
        }
        ImportKind::SideEffect => {}
    }
}

/// Whether `raw_path` names an asset, or a file Laros never imports. Its own error says what to
/// write instead, which has no braces, so nothing is said of the names in them.
fn names_a_file_with_no_exports(raw_path: &str) -> bool {
    let ext = extension_of(raw_path).filter(|_| is_local_path(raw_path));
    ext.is_some_and(|ext| {
        classify_asset_extension(ext).is_some()
            || Refused::of(ext).is_some_and(|refused| refused != Refused::WithLrExtension)
    })
}

/// A local file of an extension Laros never imports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refused {
    Json,
    Font,
    LocalCss,
    /// A Laros file, written with its `.lr`.
    WithLrExtension,
}

impl Refused {
    fn of(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "json" => Some(Self::Json),
            "woff" | "woff2" | "ttf" | "otf" => Some(Self::Font),
            "css" => Some(Self::LocalCss),
            "lr" => Some(Self::WithLrExtension),
            _ => None,
        }
    }

    /// The error at the import's path: `F024`, or `F027` for the `.lr`.
    fn diagnostic(self, resolver: &ScopeResolver<'_>, index: usize, raw_path: &str) -> Diagnostic {
        let at = resolver.import_anchor(index, ImportPart::Path);
        let message: Message = match self {
            Self::Json => F024::Json {}.into(),
            Self::Font => F024::Font {}.into(),
            Self::LocalCss => F024::Css {}.into(),
            Self::WithLrExtension => {
                let right = &raw_path[..raw_path.len() - ".lr".len()];
                return Diagnostic::new(F027::LarosFile { right }, at.clone())
                    .with_edit(Edit::safe_replace(at, format!("\"{right}\"")));
            }
        };
        Diagnostic::new(message, at)
    }
}

/// The binding of `name`, the `spec`th name of the file's `index`th import: the declaration the
/// target shares, or an `ImportError` after the one error that says why it can't be imported
/// (`F028` or `F029`). When the name `may_be_a_part` of another, one the target doesn't
/// declare is no error, since the syntax error beside it is.
fn bind_shared_name(
    resolver: &mut ScopeResolver<'_>,
    index: usize,
    spec: usize,
    name: &SharedName<'_>,
    may_be_a_part: bool,
) -> FileBinding {
    match name.find() {
        FoundName::Shared(entry) => return FileBinding::ImportedItem(entry.item.clone()),
        FoundName::NotShared(message) => resolver.report_at_specifier(index, spec, message),
        FoundName::Refused => {}
        FoundName::NotDeclared if may_be_a_part => {}
        FoundName::NotDeclared => {
            let (message, near) = name.not_declared();
            resolver.report_imported_name(index, spec, message, near.as_ref());
        }
    }
    FileBinding::ImportError
}
