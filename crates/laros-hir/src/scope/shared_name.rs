//! Looking a name up in what a Laros file shares (Language specification → Modules → What a
//! module shares): a name in the braces of an import, and one read through a whole file's
//! import, `lib.parse` after `import * as lib from "./lib"`. Both have the same names to find,
//! and the same errors for one that's there and isn't shared.

use laros_base::{FilePath, Name};
use laros_diagnostics::{
    Anchor, Arg, Message, NoteId,
    messages::{F029, F031},
    nearest_name,
};

use crate::database_name::reached_as;
use crate::declared::{as_renamed, is_named_capitalized};
use crate::exports::{ExportEntry, FileExports, is_visible_to};
use crate::file_kind::{FileKind, classify_file_kind};
use crate::item_tree::ItemKind;

/// A name looked up in what `file` shares with a file of the kind `importer`.
pub(crate) struct SharedName<'a> {
    pub(crate) name: &'a Name,
    pub(crate) file: &'a FilePath,
    pub(crate) exports: &'a FileExports,
    pub(crate) importer: FileKind,
}

/// What the lookup of a [`SharedName`] finds.
pub(crate) enum FoundName<'a> {
    /// The declaration the file shares by that name.
    Shared(&'a ExportEntry),
    /// A declaration of the file it doesn't share: what the error says, `F029` or `F031`.
    NotShared(Message),
    /// One that an error in the file refuses to declare, or that a declaration there is to have
    /// once its first letter is right: that error is the one.
    Refused,
    /// The file declares nothing of that name.
    NotDeclared,
}

impl<'a> SharedName<'a> {
    /// Looks the name up.
    ///
    /// Where the importing file runs never hides a name (Modules → Imports, rule 13): a server
    /// file's `export`ed function is found from any file, and a call to it from code that runs
    /// where it can't is the error, at the call.
    pub(crate) fn find(&self) -> FoundName<'a> {
        let file = || Arg::At(Anchor::File(self.file.clone()));
        if let Some(entry) = self.exports.get(self.name) {
            // Only a route's page or layout is kept from some files: from all but test files.
            return if is_visible_to(entry.visibility, self.importer) {
                FoundName::Shared(entry)
            } else {
                FoundName::NotShared(
                    F031 {
                        name: self.name.clone(),
                        file: file(),
                    }
                    .into(),
                )
            };
        }
        match self.exports.private_names.get(self.name) {
            Some(&kind) => {
                let fix = self.or_import_shared(self.how_to_share(kind));
                FoundName::NotShared(
                    F029 {
                        name: self.name.clone(),
                        file: file(),
                        fix,
                    }
                    .into(),
                )
            }
            None if self.exports.refused_names.contains(self.name) => FoundName::Refused,
            None => FoundName::NotDeclared,
        }
    }

    /// The nearest name the file shares with the importing one.
    pub(crate) fn nearest(&self) -> Option<Name> {
        let offered: Vec<Name> = self.offered().collect();
        nearest_name(self.name.as_str(), offered.iter().map(Name::as_str)).map(Name::new)
    }

    /// The names the file shares with the importing one, in the order it declares them, as the
    /// list `list`.
    pub(crate) fn shared(&self, list: NoteId) -> Arg {
        Arg::names(list, self.offered())
    }

    fn offered(&self) -> impl Iterator<Item = Name> {
        self.exports.names_to_offer(self.importer)
    }

    /// The fix `how`, then, when the file shares something with the importing one, what: "Mark
    /// it export to share it with other server files, or import what the file shares: Todo,
    /// listTodos".
    fn or_import_shared(&self, how: Arg) -> Arg {
        if self.offered().next().is_none() {
            return how;
        }
        Arg::Note(
            NoteId::OrImportShared,
            Box::new([how, self.shared(NoteId::NamesAfterColon)]),
        )
    }

    /// How the file's private declaration, of the kind `kind`, could reach other files, by the
    /// file's own kind (Modules → What a module shares). Only a function can be `export`ed, and
    /// only one is reached as `db.<file>.<name>`: anything else has to be declared in a file that
    /// shares it.
    fn how_to_share(&self, kind: ItemKind) -> Arg {
        let note = |id| Arg::Note(id, Box::new([]));
        if kind != ItemKind::Function {
            return note(NoteId::MoveToSharedFile);
        }
        match classify_file_kind(self.file).kind {
            FileKind::Server | FileKind::RouteServer => note(NoteId::MarkExportForServerFiles),
            FileKind::Client | FileKind::Worker => note(NoteId::MarkExport),
            FileKind::Database => {
                let file = reached_as(self.file).unwrap_or_else(Name::missing);
                Arg::Note(
                    NoteId::CallThroughDb,
                    Box::new([
                        Arg::Text(file.as_str().into()),
                        Arg::Name(as_renamed(self.name, is_named_capitalized(kind))),
                    ]),
                )
            }
            FileKind::Page
            | FileKind::Layout
            | FileKind::NotFound
            | FileKind::Forbidden
            | FileKind::Component
            | FileKind::Store
            | FileKind::Content
            | FileKind::Test
            | FileKind::Tokens
            | FileKind::Config
            | FileKind::Ordinary
            | FileKind::Ignored => note(NoteId::MoveToSharedFile),
        }
    }
}
