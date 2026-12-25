//! What a file of each kind may hold (Language specification → Modules → File kinds): the
//! declarations its kind doesn't take (`F057`), a second one where it takes one (`F058`), the one
//! it's there for and lacks (`F059`), and an `export` or an `expose` where none stands (`F060`;
//! What a module shares, rule 2).
//!
//! The names of such declarations still resolve, so nothing else follows from these errors.

use laros_base::{FilePath, ItemKind, ItemName};
use laros_diagnostics::{Anchor, Arg, Code, Diagnostic, Edit, ItemPart, NoteId};
use laros_syntax::{file_name_for, file_takes_export};

use crate::database_name::{is_plain_name, reached_as};
use crate::exports::{ExportVisibility, visibility};
use crate::file_kind::{FileKind, FileKindResult};
use crate::item_tree::{Item, ItemTree, Shared};

/// The errors of what `file`, of the kind its path gives it, holds, in written order; the one for
/// what it lacks is last. A file named in another letter case is checked as the kind its name was
/// meant to give it (Modules → Imports, under Where a file is found). One in the wrong folder may
/// need another name, so nothing says what it's to hold.
#[must_use]
pub fn misplaced_items(
    file: &FilePath,
    file_kind: &FileKindResult,
    tree: &ItemTree,
) -> Vec<Diagnostic> {
    if file_kind.is_in_a_wrong_folder() {
        return Vec::new();
    }
    let kind = file_kind.kind;
    let the_one = the_one_declaration(kind);
    let mut first: Option<&Item> = None;
    let mut out = Vec::new();
    for item in &tree.items {
        // What to do with an `export` before it is a question for the file it goes to.
        if !takes(kind, item.kind()) {
            out.push(not_taken(item, kind));
            continue;
        }
        if let Some(the_one) = &the_one
            && the_one.kind == item.kind()
        {
            match first {
                Some(first) => {
                    out.extend(the_one.another.map(|to_do| a_second(item, first, to_do)))
                }
                None => first = Some(item),
            }
        }
        out.extend(shared_wrongly(file, item, kind));
    }
    if let Some(the_one) = the_one
        && first.is_none()
    {
        out.push(lacking(file, &the_one));
    }
    out
}

/// Whether a file of the kind `file` takes a declaration of the kind `item`: the table of File
/// kinds. Two have a rule and an error of their own: a setup statement (`F041`), and what stands
/// beside the block of `app.config.lr` (`S190`), which no tree of such a file holds.
const fn takes(file: FileKind, item: ItemKind) -> bool {
    use FileKind as F;
    match item {
        // "A `test` block may stand in any file."
        ItemKind::Test | ItemKind::Setup => true,
        ItemKind::Function
        | ItemKind::Constant
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Impl => !matches!(file, F::Tokens | F::Config),
        ItemKind::Component => matches!(
            file,
            F::Component | F::Page | F::NotFound | F::Forbidden | F::Layout | F::Test
        ),
        ItemKind::Page => matches!(file, F::Page | F::NotFound | F::Forbidden),
        ItemKind::Layout => matches!(file, F::Layout),
        ItemKind::Store => matches!(file, F::Store | F::Test),
        ItemKind::Collection => matches!(file, F::Content),
        ItemKind::Tag => matches!(file, F::Server | F::RouteServer | F::Database),
        ItemKind::Session | ItemKind::Cookie | ItemKind::Metric => {
            matches!(file, F::Server | F::RouteServer)
        }
        ItemKind::Tokens | ItemKind::Theme => matches!(file, F::Tokens),
        ItemKind::Config => matches!(file, F::Config),
    }
}

/// The kind of file that a declaration of the kind `item` goes to when it can't stay in its own.
const fn home_of(item: ItemKind) -> FileKind {
    match item {
        ItemKind::Page => FileKind::Page,
        ItemKind::Layout => FileKind::Layout,
        ItemKind::Component => FileKind::Component,
        ItemKind::Store => FileKind::Store,
        ItemKind::Collection => FileKind::Content,
        ItemKind::Tag | ItemKind::Session | ItemKind::Cookie | ItemKind::Metric => FileKind::Server,
        ItemKind::Tokens | ItemKind::Theme => FileKind::Tokens,
        ItemKind::Config => FileKind::Config,
        ItemKind::Function
        | ItemKind::Constant
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Impl
        | ItemKind::Setup => FileKind::Ordinary,
        ItemKind::Test => FileKind::Test,
    }
}

/// `F057` for `item`, in a file of the kind `file`.
fn not_taken(item: &Item, file: FileKind) -> Diagnostic {
    let home = home_of(item.kind());
    let (wrong, fix) = if item.kind() == ItemKind::Tag {
        (
            note(NoteId::ATagNeedsAServerFile, []),
            note(NoteId::MoveTheTag, [name_of(item)]),
        )
    } else if item.kind() == ItemKind::Page {
        (
            note(NoteId::APageNeedsItsFile, []),
            note(NoteId::MoveThePageOrMakeAComponent, [name_of(item)]),
        )
    } else if item.kind() == ItemKind::Layout {
        (
            note(NoteId::ALayoutNeedsItsFile, []),
            note(NoteId::MoveTheLayout, []),
        )
    } else if let Some(name) = home.whole_name() {
        let wrong = note(NoteId::GoesInTheProjectsFile, [word_of(item), text(name)]);
        (wrong, note(NoteId::MoveToTheProjectsFile, []))
    } else if let Some(ending) = home.ending() {
        let wrong = note(NoteId::NeedsAnEnding, [word_of(item), text(ending)]);
        let fix = if file.takes_any_name() {
            NoteId::RenameTheFileOrMove
        } else {
            NoteId::MoveToAFileOfItsOwn
        };
        (wrong, note(fix, [name_of(item), text(&file_for(item))]))
    } else {
        let wrong = note(NoteId::OnlyTokensInTokensLr, []);
        let fix = note(NoteId::MoveOutOfTokensLr, [name_of(item)]);
        return Diagnostic::new(Code::F057, at(item, ItemPart::Name), [wrong, fix]);
    };
    Diagnostic::new(Code::F057, at(item, ItemPart::Word), [wrong, fix])
}

/// The declaration a kind of file takes once and is there for, so one without it is a mistake.
struct TheOne {
    kind: ItemKind,
    /// What a message calls it.
    called: &'static str,
    example: &'static str,
    /// What to do with a second one, or `None` where the parser refuses it (`S190`).
    another: Option<NoteId>,
}

const fn the_one_declaration(file: FileKind) -> Option<TheOne> {
    Some(match file {
        FileKind::Page => TheOne {
            kind: ItemKind::Page,
            called: "page",
            example: "page Home() { <h1>Hello</h1> }",
            another: Some(NoteId::MoveToAnotherPageLr),
        },
        FileKind::NotFound => TheOne {
            kind: ItemKind::Page,
            called: "page",
            example: "page NotFound() { <h1>Nothing here</h1> }",
            another: Some(NoteId::KeepOnePage),
        },
        FileKind::Forbidden => TheOne {
            kind: ItemKind::Page,
            called: "page",
            example: "page Forbidden() { <h1>This page isn't for you</h1> }",
            another: Some(NoteId::KeepOnePage),
        },
        FileKind::Layout => TheOne {
            kind: ItemKind::Layout,
            called: "layout",
            example: "layout Main(Markup children) { <main>@{children}</main> }",
            another: Some(NoteId::MoveToAnotherLayoutLr),
        },
        FileKind::Config => TheOne {
            kind: ItemKind::Config,
            called: "`config` block",
            example: "config { target: Node(port: 3000) }",
            another: None,
        },
        // Its `tokens` block is once in it too, and it may have themes alone.
        FileKind::Tokens
        | FileKind::RouteServer
        | FileKind::Server
        | FileKind::Database
        | FileKind::Client
        | FileKind::Worker
        | FileKind::Component
        | FileKind::Store
        | FileKind::Content
        | FileKind::Test
        | FileKind::Ordinary
        | FileKind::Ignored => return None,
    })
}

/// `F058` for `item`, in a file that has `first` already, with what `to_do` with it.
fn a_second(item: &Item, first: &Item, to_do: NoteId) -> Diagnostic {
    let args = [
        word_of(item),
        Arg::Line(at(first, ItemPart::Word)),
        note(to_do, []),
    ];
    // It may be a page of its own, or the one to keep, so that's for the reader to say.
    let edit = Edit {
        safe: false,
        ..Edit::safe_replace(at(item, ItemPart::Word), "component")
    };
    Diagnostic::new(Code::F058, at(item, ItemPart::Word), args).with_edit(edit)
}

/// `F059` for `file`, which is there for `the_one` and has none. That may be lost to any other
/// mistake: a syntax error, or a page written as a component.
fn lacking(file: &FilePath, the_one: &TheOne) -> Diagnostic {
    let args = [text(the_one.called), text(the_one.example)];
    Diagnostic {
        repeats: true,
        ..Diagnostic::new(Code::F059, Anchor::File(file.clone()), args)
    }
}

/// `F060` for the word before `item`, in `file`, of the kind `kind`, which takes the declaration: an
/// `export` before what has no name to import, in any file, or either word where its file takes none.
fn shared_wrongly(file: &FilePath, item: &Item, kind: FileKind) -> Option<Diagnostic> {
    let (wrong, fix, edit) = match item.shared {
        Shared::None => return None,
        // A block like `tokens`, or a test. An `impl` goes wherever its type does.
        Shared::Export if !item.kind().has_file_scope_name() && item.kind() != ItemKind::Impl => (
            note(NoteId::ExportOfWhatNoFileShares, [word_of(item)]),
            note(NoteId::TakeItOut, []),
            Some(without_the_word(item)),
        ),
        Shared::Export if file_takes_export(file) => return None,
        Shared::Export => needless_export(file, item, kind),
        Shared::Expose if item.kind() != ItemKind::Function => (
            note(NoteId::ExposeNeedsAFunction, []),
            note(NoteId::TakeItOut, []),
            Some(without_the_word(item)),
        ),
        Shared::Expose if matches!(kind, FileKind::Server | FileKind::RouteServer) => return None,
        // It asks for a function that the browser can call, so no edit takes it away.
        Shared::Expose => {
            let fix = if kind == FileKind::Ordinary {
                note(
                    NoteId::MakeItAServerFileOrMove,
                    [text(&as_a_server_file(file))],
                )
            } else {
                note(
                    NoteId::MoveTheExposedFunction,
                    [text(&own_file(item, SERVER))],
                )
            };
            (note(NoteId::ExposeNeedsAServerFile, []), fix, None)
        }
    };
    let error = Diagnostic::new(Code::F060, at(item, ItemPart::Sharing), [wrong, fix]);
    Some(Diagnostic { edit, ..error })
}

/// What's wrong with the `export` before `item`, in `file`, of the kind `kind`, which takes none, what
/// to do about it, and the edit (What a module shares, the table of what other files can import).
fn needless_export(file: &FilePath, item: &Item, kind: FileKind) -> (Arg, Arg, Option<Edit>) {
    // An `impl` goes wherever its type does.
    let (imported, name) = if let ItemName::Impl(key) = &item.key.name {
        (ItemKind::Record, text(key.target_type.as_str()))
    } else {
        (item.kind(), name_of(item))
    };
    let is_shared_by =
        |file, shared| visibility(file, imported, shared) == Some(ExportVisibility::AnyFile);
    let needless = if matches!(item.kind(), ItemKind::Page | ItemKind::Layout) {
        Some(note(NoteId::ExportOfAPage, [word_of(item)]))
    } else if matches!(
        kind,
        FileKind::Ordinary | FileKind::Component | FileKind::Store
    ) {
        Some(note(NoteId::ExportInASharedFile, []))
    } else if is_shared_by(kind, Shared::None) {
        Some(note(NoteId::ExportOfWhatIsShared, [name.clone()]))
    } else if kind == FileKind::Database && item.kind() == ItemKind::Function {
        reached_as(file).map(|file| {
            let args = [Arg::Name(file), name.clone()];
            note(NoteId::ExportOfADatabaseFunction, args)
        })
    } else {
        None
    };
    let edit = without_the_word(item);
    if let Some(needless) = needless {
        return (needless, note(NoteId::TakeItOut, []), Some(edit));
    }
    let wrong = if matches!(kind, FileKind::Database | FileKind::Content) {
        note(NoteId::ExportOfWhatStaysPrivate, [name])
    } else {
        note(NoteId::ExportFromAPrivateFile, [])
    };
    let fix = note(NoteId::TakeExportOutOrMove, [text(&file_for(item))]);
    (
        wrong,
        fix,
        Some(Edit {
            safe: false,
            ..edit
        }),
    )
}

/// Takes the `export` or the `expose` before `item` away.
fn without_the_word(item: &Item) -> Edit {
    Edit::safe_replace(at(item, ItemPart::SharingAndSpace), "")
}

/// The ending of a server file.
const SERVER: &str = ".server.lr";

/// The file that `item` could be moved to: one of its own, where its kind needs an ending.
fn file_for(item: &Item) -> String {
    match home_of(item.kind()).ending() {
        Some(ending) => own_file(item, ending),
        None => "lib/words.lr".to_owned(),
    }
}

/// The file of `item` alone that ends in `ending`: `todo-item.component.lr` for `TodoItem`.
fn own_file(item: &Item, ending: &str) -> String {
    let name = match &item.key.name {
        ItemName::Ident(name) => name.as_str(),
        ItemName::Session(ty) if is_plain_name(ty) => ty,
        ItemName::Sole
        | ItemName::Session(_)
        | ItemName::Impl(_)
        | ItemName::Test(_)
        | ItemName::Setup(_)
        | ItemName::Missing => item.kind().word().unwrap_or_default(),
    };
    format!("{}{ending}", file_name_for(name))
}

/// What `file`, an ordinary one, is called as a server file: `save.server.lr` for `lib/save.lr`.
fn as_a_server_file(file: &FilePath) -> String {
    let name = file.file_name();
    let without_lr = name.get(..name.len().saturating_sub(".lr".len()));
    format!("{}{SERVER}", without_lr.unwrap_or(name))
}

/// What a message calls `item`: its name, or the word for its kind where it has none.
fn name_of(item: &Item) -> Arg {
    match &item.key.name {
        ItemName::Ident(name) => Arg::Name(name.clone()),
        ItemName::Session(ty) => Arg::Ty(ty.clone()),
        ItemName::Impl(key) => text(&format!("impl {}", key.target_type.as_str())),
        ItemName::Sole | ItemName::Test(_) | ItemName::Setup(_) | ItemName::Missing => {
            word_of(item)
        }
    }
}

/// The word that starts `item`, like `component`.
fn word_of(item: &Item) -> Arg {
    text(item.kind().word().unwrap_or_default())
}

fn at(item: &Item, part: ItemPart) -> Anchor {
    Anchor::Item {
        item: item.key.clone(),
        part,
    }
}

fn text(text: &str) -> Arg {
    Arg::Text(text.into())
}

fn note<const N: usize>(id: NoteId, args: [Arg; N]) -> Arg {
    Arg::Note(id, Box::new(args))
}
