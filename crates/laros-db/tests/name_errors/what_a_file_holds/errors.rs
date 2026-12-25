//! What each error of the table says, in full: what's wrong, and a line for each thing that
//! the reader could have meant.

use laros_base::ItemKind;
use laros_diagnostics::Code;
use laros_hir::FileKind;

use super::File;
use crate::{Expected, error};

/// `F057`, at the word of the declaration `name` of `kind`, which `file` doesn't take, or at its name in
/// `tokens.lr`. A file for it alone could be called `own_file`.
pub(super) fn not_taken(file: &File, kind: ItemKind, name: &str, own_file: &str) -> Expected {
    let ending = |word: &str, ending: &str| {
        let fix = if file.keeps_its_name {
            format!("Move `{name}` to a file of its own, for example `{own_file}`.")
        } else {
            format!(
                "If this file is only for `{name}`, call it `{own_file}`.\n\
                 If there's more in it, move `{name}` to a file of its own."
            )
        };
        (
            format!("A {word} needs a file that ends in `{ending}`"),
            fix,
        )
    };
    let whole_app = |word: &str, file: &str| {
        (
            format!("`{word}` goes in the file `{file}`, in the top folder of your project"),
            String::from("Move it there. If you don't have that file yet, make it."),
        )
    };
    let (message, fix) = match kind {
        ItemKind::Component => ending("component", ".component.lr"),
        ItemKind::Store => ending("store", ".store.lr"),
        ItemKind::Collection => ending("collection", ".content.lr"),
        ItemKind::Session => ending("session", ".server.lr"),
        ItemKind::Cookie => ending("cookie", ".server.lr"),
        ItemKind::Metric => ending("metric", ".server.lr"),
        ItemKind::Tag => (
            String::from("A `tag` only works in a server file or a file of the database"),
            format!("Move `{name}` to a file that ends in `.server.lr`, or to one in `db/`."),
        ),
        ItemKind::Page => (
            String::from("A page needs a file called `page.lr`, in the folder `routes/`"),
            format!(
                "To make it a page of your site, move it to one. The folder it's in becomes its \
                 address: `routes/cart/page.lr` is `/cart`.\n\
                 If it's only a part of a page, make it a component, in a file that ends in \
                 `.component.lr`, for example: `component {name}() {{ … }}`."
            ),
        ),
        ItemKind::Layout => (
            String::from("A layout needs a file called `layout.lr`, in the folder `routes/`"),
            String::from(
                "Move it to one. It wraps every page in its folder, and in the folders inside that \
                 one.",
            ),
        ),
        ItemKind::Tokens => whole_app("tokens", "tokens.lr"),
        ItemKind::Theme => whole_app("theme", "tokens.lr"),
        ItemKind::Config => whole_app("config", "app.config.lr"),
        ItemKind::Function
        | ItemKind::Constant
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Impl => (
            String::from("`tokens.lr` only holds your tokens and themes"),
            format!(
                "Move `{name}` to another file, for example `lib/words.lr`, and import it where \
                 you need it."
            ),
        ),
        ItemKind::Test | ItemKind::Setup => unreachable!("{kind:?} has no F057"),
    };
    error(Code::F057, &message, &fix)
}

/// `S190`, at the first of what stands beside the one block of `app.config.lr`, or of `tokens.lr` where
/// `file` says so. It's once in a file, however much stands there.
pub(super) fn outside_the_block(file: FileKind) -> Expected {
    let write_like = if file == FileKind::Tokens {
        "`tokens { color { brand: \"#0a7\" } }`"
    } else {
        "`config { target: Node() }`"
    };
    in_the_block(file, &format!("Write them like {write_like}."))
}

/// `S190`, at a second block of such a file.
pub(super) fn a_second_block(file: FileKind) -> Expected {
    let what = if file == FileKind::Tokens {
        "tokens"
    } else {
        "settings"
    };
    in_the_block(file, &format!("Put its {what} in the first one."))
}

fn in_the_block(file: FileKind, fix: &str) -> Expected {
    let message = if file == FileKind::Tokens {
        "design tokens in `tokens.lr` stand in one `tokens { … }` block"
    } else {
        "settings in `app.config.lr` stand in one `config { … }` block"
    };
    error(Code::S190, message, fix)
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
    error(
        Code::F059,
        &format!("There's no {what} in this file, and that's what it's for"),
        &format!(
            "To write it, for example: `{example}`.\n\
             If the file is for something else, give it another name."
        ),
    )
}

/// `F060`, at an `export` that isn't needed `because` of something. `laros fix` takes it away, with the
/// space behind it.
pub(super) fn needless_export(because: &str) -> Expected {
    let message = format!("You don't need `export` here, because {because}");
    error(Code::F060, &message, "Take it out.").rewritten_with(" ", "")
}

/// `F060`, at an `export` in a file that shares everything.
pub(super) fn export_in_a_shared_file() -> Expected {
    needless_export("other files can import everything in this one")
}

/// `F060`, at an `export` before what no other file can import: a test, or a block that starts with `word`.
pub(super) fn export_before(word: &str) -> Expected {
    let message =
        format!("`export` doesn't work in front of `{word}`, because other files can't import it");
    error(Code::F060, &message, "Take it out.").rewritten_with(" ", "")
}

/// `F060`, at an `export` before something that other files can't import: `what`, or "anything". It could
/// be shared from `own_file`. Whether it's to be is for the author to say, so the edit isn't safe.
pub(super) fn export_that_shares_nothing(what: &str, own_file: &str) -> Expected {
    let message = format!(
        "`export` doesn't work here, because other files can't import {what} from this one"
    );
    let fix = format!(
        "If only this file uses it, take the `export` out.\n\
         If other files need it, move it to a file of its own, for example `{own_file}`, and import \
         it from there."
    );
    let error = error(Code::F060, &message, &fix).rewritten_to_do("");
    error.rewritten_with(" ", "")
}

/// `F060`, at an `expose` before a function in a file that's no server file. `in_another` is what the
/// advice says to do.
pub(super) fn expose_outside_a_server_file(in_another: &str) -> Expected {
    let message = "`expose` only works in a file that ends in `.server.lr`";
    error(Code::F060, message, in_another)
}

/// `F060`, at an `expose` before anything but a function.
pub(super) fn expose_before_no_function() -> Expected {
    let message = "`expose` only works in front of a function";
    error(Code::F060, message, "Take it out.").rewritten_with(" ", "")
}
