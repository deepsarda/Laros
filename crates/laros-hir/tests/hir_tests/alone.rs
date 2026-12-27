//! The queries' functions for a test that needs none of the rest: a declaration without the `impl` or the
//! `interface` around it, a body without a project, and a file among those that the test lists.

use std::sync::Arc;

use laros_base::FilePath;
use laros_diagnostics::Diagnostic;
use laros_hir::{
    Body, BodyOwner, BodyResolution, BodySourceMap, FileExports, FileKind, FileScope, ItemKey,
    ItemTree, ProjectModules, ProjectView, lower_body, lower_signature_body, resolve_body,
    resolve_file_scope, resolve_signature_body,
};

/// [`lower_body`], with nothing around the declaration that refuses names.
pub(crate) fn lower_body_alone(owner: &BodyOwner) -> (Body, BodySourceMap) {
    lower_body(owner, &[])
}

/// [`lower_signature_body`], with nothing around the declaration that refuses names.
pub(crate) fn lower_signature_alone(owner: &BodyOwner) -> (Body, BodySourceMap) {
    lower_signature_body(owner, &[])
}

/// [`resolve_body`], in a project that has no files for `db`, `content` and `env`.
pub(crate) fn resolve_body_alone(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
) -> BodyResolution {
    resolve_body(item, file_kind, body, file_scope, &no_files())
}

/// [`resolve_signature_body`], in a project that has no files for `db`, `content` and `env`.
pub(crate) fn resolve_signature_alone(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
) -> BodyResolution {
    resolve_signature_body(item, file_kind, body, file_scope, &no_files())
}

fn no_files() -> ProjectModules {
    ProjectModules::build(&[], |_| None)
}

/// [`resolve_file_scope`], in a project of the files in `file_list`, whose exports `exports_of` gives.
pub(crate) fn resolve_scope_among<'a>(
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
    resolve_file_scope(file, file_kind, tree, &project)
}

/// A project of listed files, for [`resolve_scope_among`].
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
