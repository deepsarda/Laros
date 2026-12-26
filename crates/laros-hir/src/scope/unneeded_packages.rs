//! An import of a package that does what Laros does itself, like `react` or `next/link` (API reference → 3.10
//! JavaScript globals and what replaces them).

use laros_base::Name;
use laros_diagnostics::words::{self, Place, QuickFix, RowId};
use laros_diagnostics::{Diagnostic, Edit, ImportPart};

use crate::item_tree::ImportKind;

use super::FileBinding;
use super::resolver::ScopeResolver;

/// Where a name that such a package shares is used: as a value, a function, an element or a type.
const USES: [Place; 4] = [Place::Name, Place::CalledName, Place::Element, Place::Type];

impl ScopeResolver<'_> {
    /// Reports the file's `index`th import, of the package `path`, whose `row` says why nobody needs it.
    ///
    /// A name with a row of its own isn't declared, so each use of `useState` says what to write. A use of any
    /// other is no error, since the import has one.
    pub(super) fn refuse_package(
        &mut self,
        index: usize,
        path: &str,
        row: RowId,
        kind: &ImportKind,
    ) {
        let error = Diagnostic::of_word(row, path, self.import_anchor(index, ImportPart::Path));
        let whole = self.import_anchor(index, ImportPart::Whole);
        self.report(match row.row().quick_fix {
            QuickFix::Own => error.with_edit(Edit::safe_replace(whole, "")),
            QuickFix::No | QuickFix::Swap(_) => error,
        });
        let names: Vec<&Name> = match kind {
            ImportKind::Named(specs) => specs.iter().map(|spec| &spec.local).collect(),
            ImportKind::Default(local) | ImportKind::Namespace(local) => vec![local],
            ImportKind::SideEffect => Vec::new(),
        };
        for (spec, name) in names.into_iter().enumerate() {
            let has_a_row = |&place: &Place| words::row(name.as_str(), place).is_some();
            if !USES.iter().any(has_a_row) {
                self.insert_import_binding(name, FileBinding::ImportError, index, spec);
            }
        }
    }
}
