//! How a declaration of another file is reached from where its name is missing, and what the error says of it
//! (Language specification → Declarations → Scope).

use laros_base::{FilePath, Name};
use laros_diagnostics::{Anchor, Arg, NoteId};

use crate::database_name::{is_plain_name, reached_as};
use crate::declared::{as_renamed, is_named_capitalized};
use crate::declared_names::{DeclaredName, Sharing};
use crate::exports::is_visible_to;
use crate::file_kind::{FileKind, classify_file_kind};
use crate::item_tree::ItemKind;
use crate::misplaced::{file_to_move_to, takes};
use crate::scope::path_from_root;

use super::used_as::UsedAs;
use super::{FileOfUse, MissingName};

/// How one is reached. An error tells of the files where that takes the least, which is the order here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Way {
    /// The file imports it already, under another name.
    CalledHere,
    /// With an import.
    Import,
    /// The same, but the name stands for something else in one of the file's bodies.
    ImportUnderAnotherName,
    /// As `db.todos.all`.
    ThroughDb,
    /// The `impl` goes where its type is.
    MoveTheImpl,
    /// Its file has to share it.
    Export,
    /// Its file has to let the browser call it.
    Expose,
    /// Only a function on the server can call it.
    CallOnTheServer,
    /// It can't be used where it is.
    MoveToOwnFile,
    /// It can't be used where it is, and only a test wants it.
    TestItThere,
    /// Its name is spelled in another letter case.
    OtherCase,
}

impl Way {
    /// How many files an error names that have one to reach so. Of a way that takes several lines, or a change
    /// of that file, it names one.
    pub(super) const fn most_files(self) -> usize {
        match self {
            Self::CalledHere
            | Self::Import
            | Self::ThroughDb
            | Self::MoveTheImpl
            | Self::OtherCase => 3,
            Self::ImportUnderAnotherName
            | Self::Export
            | Self::Expose
            | Self::CallOnTheServer
            | Self::MoveToOwnFile
            | Self::TestItThere => 1,
        }
    }

    /// Whether the name is the one that's written there, and it can be used with no change of that file. That's
    /// likelier to be meant than a near name of this file, or a word of another language.
    pub(super) fn is_likely_meant(self) -> bool {
        self <= Self::MoveTheImpl
    }
}

impl MissingName {
    /// How `declared` is reached in the file `user`, when it can be what the name means.
    pub(super) fn way_to(&self, declared: &DeclaredName, user: &FileOfUse<'_>) -> Option<Way> {
        if declared.file == *user.importing.path || !self.used_as.takes(declared.kind) {
            return None;
        }
        let is_the_name = declared.name == self.name;
        let way = self.used_as.way_to(declared, user.importing.path)?;
        if way != Way::Import {
            return is_the_name.then_some(way);
        }
        let is_taken = user.names_in_bodies.contains(&declared.name);
        if !is_the_name {
            // One that the file has is the near name already.
            let is_known = is_taken || user.importing.declares(&declared.name);
            return (!is_known).then_some(Way::OtherCase);
        }
        Some(if user.importing.called_here(declared).is_some() {
            Way::CalledHere
        } else if is_taken {
            Way::ImportUnderAnotherName
        } else {
            Way::Import
        })
    }

    /// What the error says of `declared`, which is reached so in the file `user`.
    pub(super) fn help(&self, way: Way, declared: &DeclaredName, user: &FileOfUse<'_>) -> Vec<Arg> {
        let file = Arg::At(Anchor::File(declared.file.clone()));
        let name = Arg::Name(declared.name.clone());
        let path = Arg::from(path_from_root(&declared.file));
        let own_file = || Arg::from(file_to_move_to(declared.kind, declared.name.as_str()));
        match way {
            Way::CalledHere => {
                let here = user.importing.called_here(declared);
                let here = here.unwrap_or(&declared.name).clone();
                vec![NoteId::CalledHere.with([file, Arg::Name(here)])]
            }
            Way::Import => vec![NoteId::ImportFromFile.with([file, name, path])],
            Way::ImportUnderAnotherName => {
                let other = Arg::Name(free_name(declared, user));
                let import = [file, name.clone(), path.clone(), other];
                vec![
                    NoteId::ImportUnderAnotherName.with(import),
                    NoteId::OrRenameYours.with([name, path]),
                ]
            }
            Way::ThroughDb => vec![NoteId::WriteThroughDb.with([file, self.call_of(declared)])],
            Way::MoveTheImpl => vec![NoteId::MoveTheImplTo.with([file])],
            Way::Export => vec![NoteId::ExportItThere.with([file])],
            Way::Expose => vec![
                NoteId::ExposeToEveryone.with([file]),
                NoteId::ExposeToSome.with([name]),
                NoteId::OrMoveOffTheServer.with([own_file()]),
            ],
            Way::CallOnTheServer => {
                vec![NoteId::CallItOnTheServer.with([file, self.call_of(declared)])]
            }
            Way::MoveToOwnFile => vec![NoteId::MoveToOwnFile.with([file, own_file()])],
            Way::TestItThere => vec![NoteId::TestItThere.with([file])],
            Way::OtherCase => vec![NoteId::SpelledOtherwise.with([file, name, path])],
        }
    }

    /// How server code writes the function `declared` where the name stands: `db.todos.all()?` for a call of the
    /// `all` in `db/todos.lr`.
    fn call_of(&self, declared: &DeclaredName) -> Arg {
        let name = &declared.name;
        let is_called = self.used_as == UsedAs::Called;
        let code = match reached_as(&declared.file) {
            Some(file) if kind_of(&declared.file) == FileKind::Database => {
                let call = if is_called { "()?" } else { "" };
                format!("db.{file}.{name}{call}")
            }
            _ => format!("{name}{}", if is_called { "()" } else { "" }),
        };
        code.into()
    }
}

impl UsedAs {
    /// How `declared` is reached for this use in the file `user`, as far as it's shared there and may run.
    fn way_to(self, declared: &DeclaredName, user: &FilePath) -> Option<Way> {
        use FileKind as F;
        let (declared_in, used_in) = (kind_of(&declared.file), kind_of(user));
        let is_function = declared.kind == ItemKind::Function;
        if self == Self::Implemented {
            // The types of a test's file are for its tests. The file of the tokens has an error for any `impl`.
            let may_move = declared_in != F::Test && takes(used_in, ItemKind::Impl);
            return may_move.then_some(Way::MoveTheImpl);
        }
        if let Some(Sharing { visibility, word }) = declared.sharing
            && is_visible_to(visibility, used_in)
            && (!is_function || self.may_run(word, declared_in, used_in))
        {
            return Some(Way::Import);
        }
        let is_on_the_server =
            matches!(used_in, F::Server | F::RouteServer) || self == Self::PathsOfAPage;
        match (declared_in, used_in) {
            // Its settings and tokens are no code.
            (_, F::Config | F::Tokens) => None,
            (F::Database, _) if !is_function || self == Self::PathsOfAPage => None,
            (F::Database, F::Server | F::RouteServer | F::Database | F::Ordinary | F::Test) => {
                Some(Way::ThroughDb)
            }
            (F::Database, _) => Some(Way::CallOnTheServer),
            // "It holds database calls only", and what a test's file has is for its tests.
            (_, F::Database) | (F::Test, _) => None,
            // A `mock` takes only what the browser calls, and nothing but its folder's router a page.
            _ if self == Self::Mocked
                || matches!(declared.kind, ItemKind::Page | ItemKind::Layout) =>
            {
                None
            }
            (_, F::Test) => Some(Way::TestItThere),
            (F::Server | F::RouteServer, _) if is_function => Some(if is_on_the_server {
                Way::Export
            } else if declared.sharing.is_none() {
                Way::Expose
            } else {
                Way::CallOnTheServer
            }),
            (F::Client | F::Worker, _) if is_function && !is_on_the_server => Some(Way::Export),
            _ => Some(Way::MoveToOwnFile),
        }
    }
}

fn kind_of(file: &FilePath) -> FileKind {
    classify_file_kind(file).kind
}

/// A name for `declared` in the file `user`, which has one like it: `shopCart` for the `cart` of `lib/shop.lr`,
/// or `otherCart` where the file's name makes none that's free.
fn free_name(declared: &DeclaredName, user: &FileOfUse<'_>) -> Name {
    let (name, file) = (&declared.name, declared.file.file_name());
    let file = file.split('.').next().unwrap_or_default();
    let behind = |first: &str| {
        let whole = Name::new(&format!("{first}{}", as_renamed(name, true)));
        as_renamed(&whole, is_named_capitalized(declared.kind))
    };
    let says_more = is_plain_name(file) && !file.eq_ignore_ascii_case(name.as_str());
    let from_file = says_more.then(|| behind(file));
    let is_free =
        |name: &Name| !user.names_in_bodies.contains(name) && !user.importing.declares(name);
    from_file.filter(is_free).unwrap_or_else(|| behind("other"))
}
