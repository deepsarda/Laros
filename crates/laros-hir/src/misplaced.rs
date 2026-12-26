//! What a file of each kind may hold (Language specification → Modules → File kinds): the
//! declarations its kind doesn't take (`F057`), a second one where it takes one (`F058`), the one
//! it's there for and lacks (`F059`), and an `export` or an `expose` where none stands (`F060`;
//! What a module shares, rule 2).
//!
//! The names of such declarations still resolve, so nothing else follows from these errors.

use laros_base::{FilePath, ItemKind, ItemName, Name};
use laros_diagnostics::{
    Anchor, Arg, Diagnostic, Edit, ItemPart, Message, NoteId,
    messages::{F057, F058, F059, F060},
};
use laros_syntax::{file_name_for, file_takes_export};

use crate::database_name::reached_as;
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
                Some(first) => out.extend(the_one.another.map(|says| a_second(item, first, says))),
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
pub(crate) const fn takes(file: FileKind, item: ItemKind) -> bool {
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
    let what = called(item);
    let message: Message = if item.kind() == ItemKind::Tag {
        F057::Tag { what }.into()
    } else if item.kind() == ItemKind::Page {
        let name = text(name_or_example(item));
        F057::Page { name }.into()
    } else if item.kind() == ItemKind::Session {
        if file.takes_any_name() {
            F057::Session {}.into()
        } else {
            F057::SessionInAFileWithAFixedName {}.into()
        }
    } else if item.kind() == ItemKind::Layout {
        F057::Layout {}.into()
    } else if let Some(file) = home.whole_name() {
        let word = word_of(item);
        F057::WholeApp { word, file }.into()
    } else if let Some(ending) = home.ending() {
        let kind = word_of(item);
        let own_file = file_for(item);
        if file.takes_any_name() {
            F057::Ending {
                kind,
                ending,
                what,
                file: own_file,
            }
            .into()
        } else {
            F057::EndingInAFileWithAFixedName {
                kind,
                ending,
                what,
                file: own_file,
            }
            .into()
        }
    } else {
        let message: Message = if let ItemName::Impl(key) = &item.key.name {
            let name = key.target_type.clone();
            F057::Impl { name }.into()
        } else {
            F057::InTheTokensFile { what }.into()
        };
        return Diagnostic::new(message, at(item, ItemPart::Name));
    };
    Diagnostic::new(message, at(item, ItemPart::Word))
}

/// The declaration a kind of file takes once and is there for, so one without it is a mistake.
struct TheOne {
    kind: ItemKind,
    /// What a message calls it.
    called: &'static str,
    example: &'static str,
    /// `F058` for a second one, with the line of the first, or `None` where the parser refuses it (`S190`).
    another: Option<fn(Arg) -> Message>,
}

const fn the_one_declaration(file: FileKind) -> Option<TheOne> {
    Some(match file {
        FileKind::Page => TheOne {
            kind: ItemKind::Page,
            called: "page",
            example: "page Home() { <h1>Hello</h1> }",
            another: Some(|line| F058::Page { line }.into()),
        },
        FileKind::NotFound => TheOne {
            kind: ItemKind::Page,
            called: "page",
            example: "page NotFound() { <h1>Nothing here</h1> }",
            another: Some(|line| F058::OnlyPage { line }.into()),
        },
        FileKind::Forbidden => TheOne {
            kind: ItemKind::Page,
            called: "page",
            example: "page Forbidden() { <h1>This page isn't for you</h1> }",
            another: Some(|line| F058::OnlyPage { line }.into()),
        },
        FileKind::Layout => TheOne {
            kind: ItemKind::Layout,
            called: "layout",
            example: "layout Main(Markup children) { <main>@{children}</main> }",
            another: Some(|line| F058::Layout { line }.into()),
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

/// The error that `says` for `item`, in a file that has `first` already.
fn a_second(item: &Item, first: &Item, says: fn(Arg) -> Message) -> Diagnostic {
    let message = says(Arg::Line(at(first, ItemPart::Word)));
    // It may be a page of its own, or the one to keep, so that's for the reader to say.
    let edit = Edit {
        safe: false,
        ..Edit::safe_replace(at(item, ItemPart::Word), "component")
    };
    Diagnostic::new(message, at(item, ItemPart::Word)).with_edit(edit)
}

/// `F059` for `file`, which is there for `the_one` and has none. That may be lost to any other
/// mistake: a syntax error, or a page written as a component.
fn lacking(file: &FilePath, the_one: &TheOne) -> Diagnostic {
    let message = F059 {
        what: the_one.called,
        example: the_one.example,
    };
    Diagnostic {
        repeats: true,
        ..Diagnostic::new(message, Anchor::File(file.clone()))
    }
}

/// `F060` for the word before `item`, in `file`, of the kind `kind`, which takes the declaration: an
/// `export` before what has no name to import, in any file, or either word where its file takes none.
fn shared_wrongly(file: &FilePath, item: &Item, kind: FileKind) -> Option<Diagnostic> {
    let (message, edit): (Message, _) = match item.shared {
        Shared::None => return None,
        // A block like `tokens`, or a test. An `impl` goes wherever its type does.
        Shared::Export if !item.kind().has_file_scope_name() && item.kind() != ItemKind::Impl => {
            let word = word_of(item);
            let message = F060::NotImportableBlock { word };
            (message.into(), Some(without_the_word(item)))
        }
        Shared::Export if file_takes_export(file) => return None,
        Shared::Export => {
            let (message, edit) = needless_export(file, item, kind);
            (message, Some(edit))
        }
        Shared::Expose if item.kind() != ItemKind::Function => {
            let message = F060::ExposeSomethingElse {};
            (message.into(), Some(without_the_word(item)))
        }
        Shared::Expose if matches!(kind, FileKind::Server | FileKind::RouteServer) => return None,
        // It asks for a function that the browser can call, so no edit takes it away.
        Shared::Expose if kind == FileKind::Ordinary => {
            let file = as_a_server_file(file);
            (F060::Expose { file }.into(), None)
        }
        Shared::Expose => {
            let file = own_file(name_or_example(item), SERVER);
            (F060::ExposeBesideOtherCode { file }.into(), None)
        }
    };
    let error = Diagnostic::new(message, at(item, ItemPart::Sharing));
    Some(Diagnostic { edit, ..error })
}

/// What's wrong with the `export` before `item`, in `file`, of the kind `kind`, which takes none, and
/// the edit (What a module shares, the table of what other files can import).
fn needless_export(file: &FilePath, item: &Item, kind: FileKind) -> (Message, Edit) {
    // An `impl` goes wherever its type does.
    let (imported, what) = if let ItemName::Impl(key) = &item.key.name {
        (ItemKind::Record, quoted(&key.target_type))
    } else {
        (item.kind(), called(item))
    };
    let is_shared_by =
        |file, shared| visibility(file, imported, shared) == Some(ExportVisibility::AnyFile);
    let needless: Option<Message> = if matches!(item.kind(), ItemKind::Page | ItemKind::Layout) {
        let kind = word_of(item);
        Some(F060::Page { kind }.into())
    } else if matches!(
        kind,
        FileKind::Ordinary | FileKind::Component | FileKind::Store
    ) {
        Some(F060::Shared {}.into())
    } else if is_shared_by(kind, Shared::None) {
        let what = what.clone();
        Some(F060::SharedAnyway { what }.into())
    } else if kind == FileKind::Database
        && item.kind() == ItemKind::Function
        && let (Some(file), ItemName::Ident(name)) = (reached_as(file), &item.key.name)
    {
        let right = format!("db.{file}.{name}");
        Some(F060::Database { right }.into())
    } else {
        None
    };
    let edit = without_the_word(item);
    if let Some(needless) = needless {
        return (needless, edit);
    }
    let file = file_for(item);
    let message = if matches!(kind, FileKind::Database | FileKind::Content) {
        F060::NotShared { what, file }.into()
    } else {
        F060::NotImportable { file }.into()
    };
    let is_a_guess = Edit {
        safe: false,
        ..edit
    };
    (message, is_a_guess)
}

/// Takes the `export` or the `expose` before `item` away.
fn without_the_word(item: &Item) -> Edit {
    Edit::safe_replace(at(item, ItemPart::SharingAndSpace), "")
}

/// The ending of a server file.
const SERVER: &str = ".server.lr";

/// The file that `item` could be moved to.
fn file_for(item: &Item) -> String {
    file_to_move_to(item.kind(), name_or_example(item))
}

/// The file that a declaration of the kind `kind` called `name` could be moved to: one of its own, where its
/// kind needs an ending.
pub(crate) fn file_to_move_to(kind: ItemKind, name: &str) -> String {
    match home_of(kind).ending() {
        Some(ending) => own_file(name, ending),
        None => "lib/words.lr".to_owned(),
    }
}

/// The file of `name` alone that ends in `ending`: `todo-item.component.lr` for `TodoItem`.
fn own_file(name: &str, ending: &str) -> String {
    format!("{}{ending}", file_name_for(name))
}

/// What `file`, an ordinary one, is called as a server file: `save.server.lr` for `lib/save.lr`.
fn as_a_server_file(file: &FilePath) -> String {
    let name = file.file_name();
    let without_lr = name.get(..name.len().saturating_sub(".lr".len()));
    format!("{}{SERVER}", without_lr.unwrap_or(name))
}

/// What a sentence calls `item`: its name, as code, or "the record" where the name is missing.
fn called(item: &Item) -> Arg {
    match item.key.name.ident() {
        Some(name) => quoted(name),
        None => NoteId::TheKind.with([item.kind().word().unwrap_or("constant")]),
    }
}

/// `name` as code.
fn quoted(name: &Name) -> Arg {
    NoteId::Quoted.with([name.clone()])
}

/// The name of `item`, or one for an example where it's missing.
fn name_or_example(item: &Item) -> &str {
    item.key.name.ident().map_or("Cart", Name::as_str)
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
