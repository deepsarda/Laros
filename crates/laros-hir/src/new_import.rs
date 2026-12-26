//! The edit that writes a forgotten import, and where it goes (Language specification → Declarations →
//! Scope, "`laros fix` writes the import").

use laros_base::{FilePath, ImportKey, Name, TextRange, TextSize};
use laros_diagnostics::{Anchor, Change, ImportPart, Place};

use crate::declared_names::DeclaredName;
use crate::item_tree::{Import, ImportKind, ImportSpec, ItemSourceMap, ItemTree};
use crate::scope::{names_laros_file, path_from_root};

/// A file that an import is written into.
#[derive(Debug, Clone, Copy)]
pub struct ImportingFile<'a> {
    pub path: &'a FilePath,
    pub tree: &'a ItemTree,
    pub places: &'a ItemSourceMap,
    pub text: &'a str,
}

impl ImportingFile<'_> {
    /// Imports `name` from the Laros file `from`: in the braces of an import from that file, on a line above
    /// the first import, or at the top of a file with none.
    pub(crate) fn import(&self, name: &Name, from: &FilePath) -> Change {
        if let Some(change) = self.beside_other_names(name, from) {
            return change;
        }
        let line_end = self.line_end();
        let import = format!(
            "import {{ {name} }} from \"{}\"{line_end}",
            path_from_root(from)
        );
        let (at, text) = match self.tree.import_key(self.path, 0) {
            // Behind the last one, a comment on that line would stand beside the wrong import.
            Some(first) => {
                let part = ImportPart::Whole;
                (
                    Anchor::Import {
                        import: first,
                        part,
                    },
                    import,
                )
            }
            // Right above the first declaration, it would part that from its documentation.
            None => (self.top(), import + line_end),
        };
        Change::Text {
            at,
            place: Place::Before,
            text,
        }
    }

    /// What the file calls `declared` where it imports that under another name.
    pub(crate) fn called_here(&self, declared: &DeclaredName) -> Option<&Name> {
        self.imports_from(&declared.file)
            .flat_map(|(_, names)| names)
            .find(|spec| spec.imported == declared.name && spec.local != declared.name)
            .map(|spec| &spec.local)
            .filter(|local| !local.is_missing())
    }

    /// Whether the file declares or imports `name` at its top level.
    pub(crate) fn declares(&self, name: &Name) -> bool {
        let imported = |import: &Import| match &import.kind {
            ImportKind::Named(names) => names.iter().any(|spec| spec.local == *name),
            ImportKind::Default(local) | ImportKind::Namespace(local) => local == name,
            ImportKind::SideEffect => false,
        };
        self.tree.items.iter().any(|item| item.name == *name)
            || self.tree.imports.iter().any(imported)
    }

    /// The names that the file imports from the Laros file `from`, with their import.
    fn imports_from(&self, from: &FilePath) -> impl Iterator<Item = (ImportKey, &[ImportSpec])> {
        let imports = self.tree.imports.iter();
        let imports = imports.zip(self.tree.import_keys(self.path));
        imports.filter_map(move |(import, key)| {
            let ImportKind::Named(names) = &import.kind else {
                return None;
            };
            let path = import.path.as_deref()?;
            names_laros_file(self.path, path, from).then_some((key, names.as_slice()))
        })
    }

    /// `name` in front of the names that the file already imports from `from`, laid out as the first one is.
    ///
    /// Behind the last one, a comment there would stand beside the wrong name. In front of the first there's
    /// hardly ever one, and with it, the import gets a line of its own.
    fn beside_other_names(&self, name: &Name, from: &FilePath) -> Option<Change> {
        let mut imports = self.imports_from(from);
        let (import, _) = imports.find(|(_, names)| !names.is_empty())?;
        let first = ImportPart::Specifier(0);
        let start = |part| {
            Some(usize::from(
                self.places.import_range(&import, part)?.start(),
            ))
        };
        let before = &self.text[start(ImportPart::Whole)?..start(first)?];
        if before.contains("<!--") {
            return None;
        }
        let space = match before.rsplit_once('\n') {
            Some((_, indent)) if indent.trim_start().is_empty() => {
                format!("{}{indent}", self.line_end())
            }
            _ => String::from(" "),
        };
        Some(Change::Text {
            at: Anchor::Import {
                import,
                part: first,
            },
            place: Place::Before,
            text: format!("{name},{space}"),
        })
    }

    /// The start of the file's text, behind a byte-order mark.
    fn top(&self) -> Anchor {
        let mark = self.text.starts_with('\u{feff}');
        let start = if mark {
            TextSize::of('\u{feff}')
        } else {
            TextSize::new(0)
        };
        Anchor::Syntax {
            file: self.path.clone(),
            range: TextRange::empty(start),
        }
    }

    /// How the file ends its lines, as far as the first one tells.
    fn line_end(&self) -> &'static str {
        match self.text.split_once('\n') {
            Some((line, _)) if line.ends_with('\r') => "\r\n",
            _ => "\n",
        }
    }
}
