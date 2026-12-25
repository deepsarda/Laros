//! The error of each entry of the table: its message, with the words that are filled in.

use laros_base::ItemKind;
use laros_diagnostics::{
    Message, NoteId,
    messages::{F057, F059, F060, S190},
};
use laros_hir::FileKind;

use super::File;
use crate::{Expected, error};

/// `F057`, at the word of the declaration `name` of `kind`, which `file` doesn't take, or at its name in
/// `tokens.lr`. A file for it alone could be called `own_file`.
pub(super) fn not_taken(file: &File, kind: ItemKind, name: &str, own_file: &str) -> Expected {
    let what = || NoteId::Quoted.with([name]);
    let ending = |kind: &str, ending: &str| {
        let (what, file_for_it) = (what(), own_file);
        if file.keeps_its_name {
            error(F057::EndingInAFileWithAFixedName {
                kind,
                ending,
                what,
                file: file_for_it,
            })
        } else {
            error(F057::Ending {
                kind,
                ending,
                what,
                file: file_for_it,
            })
        }
    };
    let whole_app = |word: &str, file: &str| error(F057::WholeApp { word, file });
    match kind {
        ItemKind::Component => ending("component", ".component.lr"),
        ItemKind::Store => ending("store", ".store.lr"),
        ItemKind::Collection => ending("collection", ".content.lr"),
        // The project's one session, whatever type it holds.
        ItemKind::Session if file.keeps_its_name => error(F057::SessionInAFileWithAFixedName {}),
        ItemKind::Session => error(F057::Session {}),
        ItemKind::Cookie => ending("cookie", ".server.lr"),
        ItemKind::Metric => ending("metric", ".server.lr"),
        ItemKind::Tag => error(F057::Tag { what: what() }),
        ItemKind::Page => error(F057::Page { name }),
        ItemKind::Layout => error(F057::Layout {}),
        ItemKind::Tokens => whole_app("tokens", "tokens.lr"),
        ItemKind::Theme => whole_app("theme", "tokens.lr"),
        ItemKind::Config => whole_app("config", "app.config.lr"),
        ItemKind::Function
        | ItemKind::Constant
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface => error(F057::InTheTokensFile { what: what() }),
        ItemKind::Impl => {
            let name = name.strip_prefix("impl ").expect("the name of an `impl`");
            error(F057::Impl { name })
        }
        ItemKind::Test | ItemKind::Setup => unreachable!("{kind:?} has no F057"),
    }
}

/// `S190`, at the first of what stands beside the one block of `app.config.lr`, or of `tokens.lr` where
/// `file` says so. It's once in a file, however much stands there.
pub(super) fn outside_the_block(file: FileKind) -> Expected {
    in_the_block(file, NoteId::WriteTokensLike, NoteId::WriteSettingsLike)
}

/// `S190`, at a second block of such a file.
pub(super) fn a_second_block(file: FileKind) -> Expected {
    let in_the_first = NoteId::PutTokensInTheFirst;
    in_the_block(file, in_the_first, NoteId::PutSettingsInTheFirst)
}

fn in_the_block(file: FileKind, fix_tokens: NoteId, fix_settings: NoteId) -> Expected {
    let (what, word, fix) = if file == FileKind::Tokens {
        (NoteId::TokensInTokens, "tokens", fix_tokens)
    } else {
        (NoteId::SettingsInConfig, "config", fix_settings)
    };
    error(S190 { what, word, fix })
}

/// `F059`, at the file as a whole, which lacks the declaration it must have.
pub(super) fn missing(kind: FileKind) -> Expected {
    let (what, example) = match kind {
        FileKind::Page => ("page", "page Home() { <h1>Hello</h1> }"),
        FileKind::NotFound => ("page", "page NotFound() { <h1>Nothing here</h1> }"),
        FileKind::Forbidden => (
            "page",
            "page Forbidden() { <h1>This page isn't for you</h1> }",
        ),
        FileKind::Layout => (
            "layout",
            "layout Main(Markup children) { <main>@{children}</main> }",
        ),
        FileKind::Config => ("`config` block", "config { target: Node(port: 3000) }"),
        FileKind::RouteServer
        | FileKind::Server
        | FileKind::Database
        | FileKind::Client
        | FileKind::Worker
        | FileKind::Component
        | FileKind::Store
        | FileKind::Content
        | FileKind::Test
        | FileKind::Tokens
        | FileKind::Ordinary
        | FileKind::Ignored => unreachable!("{kind:?} must have nothing"),
    };
    error(F059 { what, example })
}

/// `F060`, at an `export` that isn't needed `because` of something. `laros fix` takes it away, with the
/// space behind it.
pub(super) fn needless_export(message: impl Into<Message>) -> Expected {
    error(message).rewritten_with(" ", "")
}

/// `F060`, at an `export` in a file that shares everything.
pub(super) fn export_in_a_shared_file() -> Expected {
    needless_export(F060::Shared {})
}

/// `F060`, at an `export` before what no other file can import: a test, or a block that starts with `word`.
pub(super) fn export_before(word: &str) -> Expected {
    error(F060::NotImportableBlock { word }).rewritten_with(" ", "")
}

/// `F060`, at an `export` before something that other files can't import: `what`, or "anything". It could
/// be shared from `own_file`. Whether it's to be is for the author to say, so the edit isn't safe.
pub(super) fn export_that_shares_nothing(message: impl Into<Message>) -> Expected {
    let error = error(message).rewritten_to_do("");
    error.rewritten_with(" ", "")
}

/// `F060`, at an `expose` before a function in a file that's no server file. `in_another` is what the
/// advice says to do.
pub(super) fn expose_outside_a_server_file(message: impl Into<Message>) -> Expected {
    error(message)
}

/// `F060`, at an `expose` before anything but a function.
pub(super) fn expose_before_no_function() -> Expected {
    error(F060::ExposeSomethingElse {}).rewritten_with(" ", "")
}
