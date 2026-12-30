//! Where a function runs. With the kind of the body that calls it, that decides what a call gives
//! (Language specification → Expressions → Calls, rule 6).

use laros_hir::{FileKind, Item, Shared};

/// Where a function runs, as its file and the word in front of it say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Runs {
    /// On the server, and the browser can call it: an `expose`d function.
    Exposed,
    /// On the server, for the server only: the other functions of a server file, and those of `db/`.
    Server,
    /// In a worker, for the other files: an `export`ed function of a worker file.
    Worker,
    /// Where it's called: every other function of a project, and a method of an `impl`.
    Caller,
    /// Where it's called too, but it's a function of the standard library.
    Library,
    /// In JavaScript, where it's called.
    Foreign {
        /// Whether it returns a promise.
        waits: bool,
        /// Whether it may throw. One that's marked `@nothrow` doesn't, so a throw of it is a bug.
        throws: bool,
    },
}

impl Runs {
    /// Where the function `item` of a file of the kind `file` runs.
    pub(super) const fn of(file: FileKind, item: &Item) -> Self {
        if item.key.container.is_some() {
            return Self::Caller;
        }
        match file {
            FileKind::Server | FileKind::RouteServer => match item.shared {
                Shared::Expose => Self::Exposed,
                Shared::Export | Shared::None => Self::Server,
            },
            FileKind::Database => Self::Server,
            FileKind::Worker => match item.shared {
                Shared::Export => Self::Worker,
                Shared::Expose | Shared::None => Self::Caller,
            },
            FileKind::Page
            | FileKind::Layout
            | FileKind::NotFound
            | FileKind::Forbidden
            | FileKind::Client
            | FileKind::Component
            | FileKind::Store
            | FileKind::Content
            | FileKind::Test
            | FileKind::Tokens
            | FileKind::Config
            | FileKind::Ordinary => Self::Caller,
            // Of the files that aren't a project's, only the library's are read.
            FileKind::Ignored => Self::Library,
        }
    }
}
