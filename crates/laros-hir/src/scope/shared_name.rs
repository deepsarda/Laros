//! Looking a name up in what a Laros file shares (Language specification → Modules → What a
//! module shares): a name in the braces of an import, and one read through a whole file's
//! import, `lib.parse` after `import * as lib from "./lib"`. Both have the same names to find,
//! and the same errors for one that's there and isn't shared.

use laros_base::{FilePath, Name};
use laros_diagnostics::{
    Anchor, Arg, Message, NoteId,
    messages::{F028, F029},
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
    /// A declaration of the file it doesn't share: what the error says, `F029`.
    NotShared(Message),
    /// One that has its error elsewhere: an error in the file refuses to declare it, or a declaration
    /// there is to have that name once its first letter is right, or nothing can be imported from the
    /// file.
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
        if let Some(entry) = self.exports.get(self.name) {
            return if is_visible_to(entry.visibility, self.importer) {
                FoundName::Shared(entry)
            } else {
                FoundName::Refused
            };
        }
        match self.exports.private_names.get(self.name) {
            Some(&kind) => FoundName::NotShared(self.not_shared(kind)),
            None if self.exports.refused_names.contains(self.name) => FoundName::Refused,
            None => FoundName::NotDeclared,
        }
    }

    /// What the error says of a name that the file doesn't declare, and the name that's meant, if one it
    /// shares is near.
    pub(crate) fn not_declared(&self) -> (Message, Option<Name>) {
        let shared = self.exports.names_to_offer(self.importer).collect();
        nothing_called(self.name, self.file, shared)
    }

    /// What `F029` says of the file's private declaration, of the kind `kind`: how other files can have
    /// it, by the file's own kind (Modules → What a module shares). Only a function can be `export`ed,
    /// and only one is reached as `db.<file>.<name>`: anything else goes to a file that shares it.
    fn not_shared(&self, kind: ItemKind) -> Message {
        let name = self.name.clone();
        let is_function = kind == ItemKind::Function;
        match classify_file_kind(self.file).kind {
            // Nothing in the advice for the server's own code opens a function to everyone.
            FileKind::Server | FileKind::RouteServer
                if is_function
                    && (self.importer.is_server_file() || self.importer == FileKind::Test) =>
            {
                F029::Export { name }.into()
            }
            FileKind::Server | FileKind::RouteServer if is_function => F029::Server { name }.into(),
            FileKind::Client | FileKind::Worker if is_function => F029::Export { name }.into(),
            FileKind::Database if is_function => {
                let file = reached_as(self.file).unwrap_or_else(Name::missing);
                let function = as_renamed(self.name, is_named_capitalized(kind));
                let right = format!("db.{file}.{function}");
                F029::Database { name, right }.into()
            }
            FileKind::Server | FileKind::RouteServer | FileKind::Client | FileKind::Worker => {
                F029::Value { name }.into()
            }
            FileKind::Database => F029::ValueOfTheDatabase { name }.into(),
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
            | FileKind::Ignored => F029::NoPlaceToShare { name }.into(),
        }
    }
}

/// What `F028` says of `name`, which `file` doesn't declare, and the name that's meant, if one of `names`
/// is near: those that can be used from there, in the order the file declares them.
pub(crate) fn nothing_called(
    name: &Name,
    file: &FilePath,
    names: Vec<Name>,
) -> (Message, Option<Name>) {
    let near = nearest_name(name.as_str(), names.iter().map(Name::as_str)).map(Name::new);
    let (name, file) = (name.clone(), Arg::At(Anchor::File(file.clone())));
    let message = match &near {
        Some(near) => {
            let near = near.clone();
            F028::Near { file, name, near }.into()
        }
        None if names.is_empty() => F028::EmptyFile { file, name }.into(),
        None => {
            let names = Arg::names(NoteId::Names, names);
            F028::OtherNames { file, name, names }.into()
        }
    };
    (message, near)
}
