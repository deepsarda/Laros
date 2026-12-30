//! What each kind of file may have at its top level (Language specification → Modules → File kinds). A
//! declaration its file doesn't take (`F057`), a second one where the file has one (`F058`), a missing one
//! (`F059`), and an `export` or an `expose` where neither stands (`F060`; What a module shares, rule 2)
//! are an error each, and never two for one mistake.
//!
//! [`File::of`] and [`Declaration::of`] hold the whole table, a row for each kind. Both match on every
//! kind there is, so one more doesn't compile until it has its row, and [`FILES`] and [`DECLARATIONS`]
//! are checked to list them all.

mod beside_the_one_block;
mod correct_files_like_each_mistake;
mod errors;
mod every_declaration_in_every_file;
mod exported_and_exposed;
mod exports_that_laros_fix_takes_away;
mod one_mistake_is_one_error;
mod second_and_missing;
mod sessions;
mod sharing_by_name_and_by_kind;
mod valid_files;
mod wrong_folders;

use laros_base::ItemKind;
use laros_hir::FileKind;

/// Every kind of Laros file, in the order they're declared in.
const FILES: [FileKind; 16] = [
    FileKind::Page,
    FileKind::Layout,
    FileKind::NotFound,
    FileKind::Forbidden,
    FileKind::RouteServer,
    FileKind::Server,
    FileKind::Database,
    FileKind::Client,
    FileKind::Worker,
    FileKind::Component,
    FileKind::Store,
    FileKind::Content,
    FileKind::Test,
    FileKind::Tokens,
    FileKind::Config,
    FileKind::Ordinary,
];

/// Every kind of declaration, in the order they're declared in.
const DECLARATIONS: [ItemKind; 21] = [
    ItemKind::Function,
    ItemKind::Component,
    ItemKind::Page,
    ItemKind::Layout,
    ItemKind::Store,
    ItemKind::Record,
    ItemKind::Union,
    ItemKind::Newtype,
    ItemKind::Interface,
    ItemKind::Impl,
    ItemKind::Collection,
    ItemKind::Tag,
    ItemKind::Session,
    ItemKind::Cookie,
    ItemKind::Metric,
    ItemKind::Config,
    ItemKind::Tokens,
    ItemKind::Theme,
    ItemKind::Test,
    ItemKind::Constant,
    ItemKind::Setup,
];

/// What a kind of file holds.
struct File {
    path: &'static str,
    /// Whether it has to keep its name, by which Laros finds it, or by which code in `db/` is called.
    keeps_its_name: bool,
    /// The one declaration it must have.
    must: Option<ItemKind>,
    /// The one it may have once.
    once: Option<ItemKind>,
    /// What else it may have, any number of times. A `test` isn't in it, which stands in any file.
    may: &'static [&'static [ItemKind]],
    /// Whether it takes setup statements, which have a rule and an error of their own (Declarations →
    /// The order of parts).
    setup: bool,
    /// Which of `export` and `expose` it takes (Modules → What a module shares, rule 2).
    words: &'static [&'static str],
}

const TYPES: &[ItemKind] = &[
    ItemKind::Record,
    ItemKind::Union,
    ItemKind::Newtype,
    ItemKind::Interface,
    ItemKind::Impl,
];
const CODE: &[ItemKind] = &[ItemKind::Function, ItemKind::Constant];
/// What a server file alone takes: "Declared in" of Declarations → Other declarations.
const OF_A_SERVER: &[ItemKind] = &[ItemKind::Session, ItemKind::Cookie, ItemKind::Metric];

impl File {
    /// The table's row of `kind`.
    fn of(kind: FileKind) -> Self {
        // An ordinary file's: "types, plain functions and constants".
        let plain = |path| Self {
            path,
            keeps_its_name: false,
            must: None,
            once: None,
            may: &[CODE, TYPES],
            setup: false,
            words: &[],
        };
        let route = |path, must| Self {
            keeps_its_name: true,
            must: Some(must),
            may: &[&[ItemKind::Component], CODE, TYPES],
            setup: true,
            ..plain(path)
        };
        match kind {
            FileKind::Page => route("routes/a/page.lr", ItemKind::Page),
            FileKind::NotFound => route("routes/a/not-found.lr", ItemKind::Page),
            FileKind::Forbidden => route("routes/a/forbidden.lr", ItemKind::Page),
            FileKind::Layout => route("routes/a/layout.lr", ItemKind::Layout),
            FileKind::RouteServer => Self {
                keeps_its_name: true,
                may: &[&[ItemKind::Tag], OF_A_SERVER, CODE, TYPES],
                words: &["export", "expose"],
                ..plain("routes/a/route.server.lr")
            },
            FileKind::Server => Self {
                may: &[&[ItemKind::Tag], OF_A_SERVER, CODE, TYPES],
                words: &["export", "expose"],
                ..plain("lib/a.server.lr")
            },
            FileKind::Database => Self {
                keeps_its_name: true,
                may: &[&[ItemKind::Tag], CODE, TYPES],
                ..plain("db/a.lr")
            },
            FileKind::Client => Self {
                setup: true,
                words: &["export"],
                ..plain("lib/a.client.lr")
            },
            FileKind::Worker => Self {
                setup: true,
                words: &["export"],
                ..plain("lib/a.worker.lr")
            },
            FileKind::Component => Self {
                may: &[&[ItemKind::Component], CODE, TYPES],
                setup: true,
                ..plain("lib/a.component.lr")
            },
            FileKind::Store => Self {
                may: &[&[ItemKind::Store], CODE, TYPES],
                setup: true,
                ..plain("lib/a.store.lr")
            },
            FileKind::Content => Self {
                may: &[&[ItemKind::Collection], CODE, TYPES],
                ..plain("lib/a.content.lr")
            },
            FileKind::Test => Self {
                may: &[&[ItemKind::Component, ItemKind::Store], CODE, TYPES],
                ..plain("lib/a.test.lr")
            },
            FileKind::Tokens => Self {
                keeps_its_name: true,
                once: Some(ItemKind::Tokens),
                may: &[&[ItemKind::Theme]],
                ..plain("tokens.lr")
            },
            FileKind::Config => Self {
                keeps_its_name: true,
                must: Some(ItemKind::Config),
                may: &[],
                ..plain("app.config.lr")
            },
            FileKind::Ordinary => plain("lib/a.lr"),
            FileKind::Ignored => unreachable!("not a Laros file"),
        }
    }

    /// Whether it takes a declaration of `kind`.
    fn takes(&self, kind: ItemKind) -> bool {
        kind == ItemKind::Test
            || (kind == ItemKind::Setup && self.setup)
            || self.must == Some(kind)
            || self.once == Some(kind)
            || self.may.iter().any(|kinds| kinds.contains(&kind))
    }

    /// The declaration it must have, for a file that has another one to show.
    fn whole(&self) -> &'static str {
        match self.must {
            None => "",
            Some(ItemKind::Page) => "page Main() { <h1>Main</h1> }\n",
            Some(ItemKind::Layout) => {
                "layout Frame(Markup children) { <main>@{children}</main> }\n"
            }
            Some(ItemKind::Config) => "config { }\n",
            Some(kind) => unreachable!("no file must have a {kind:?}"),
        }
    }
}

/// A declaration, as a file writes it.
struct Declaration {
    /// What it needs above it: an import, of a name in [`TYPES_FILE`] or in a package, or the type of an
    /// `impl`, which "**must** be in the file that declares its type" (Types → Interfaces → Where an impl
    /// block goes).
    above: &'static str,
    written: &'static str,
    /// The word that says what it is. An error is there. A constant and a setup statement have none.
    word: &'static str,
    /// Its name, or its word where it has none. The type that a `session` holds isn't its name.
    name: &'static str,
    /// What a file of its own is called, for one that needs its own ending.
    own_file: &'static str,
}

/// The types that a declaration below names, in a file of its own, since `tokens.lr` and
/// `app.config.lr` take none.
const TYPES_FILE: (&str, &str) = (
    "lib/types.lr",
    concat!(
        "record Visit { string id }\n",
        "record Labels { boolean isNew }\n",
        "record Shelf { string title }\n",
    ),
);

impl Declaration {
    /// The table's row of `kind`.
    fn of(kind: ItemKind) -> Self {
        let plain = |word, name, written| Self {
            above: "",
            written,
            word,
            name,
            own_file: "",
        };
        // One that needs a file with its own ending.
        let apart = |own_file, word, name, written| Self {
            own_file,
            ..plain(word, name, written)
        };
        match kind {
            ItemKind::Function => plain(
                "function",
                "twice",
                "function number twice(number n) { return n + n }\n",
            ),
            ItemKind::Constant => plain("", "limit", "number limit = 3\n"),
            ItemKind::Record => plain("record", "Todo", "record Todo { string title }\n"),
            ItemKind::Union => plain("union", "Color", "union Color = Red | Blue\n"),
            ItemKind::Newtype => plain("newtype", "TodoId", "newtype TodoId(string)\n"),
            ItemKind::Interface => plain(
                "interface",
                "Named",
                "interface Named { function string label() }\n",
            ),
            ItemKind::Impl => Self {
                above: "record Shelf { string title }\n",
                ..plain(
                    "impl",
                    "impl Shelf",
                    "impl Shelf { function string label() { return \"shelf\" } }\n",
                )
            },
            ItemKind::Component => apart(
                "card.component.lr",
                "component",
                "Card",
                "component Card() { <p>card</p> }\n",
            ),
            ItemKind::Page => plain("page", "Home", "page Home() { <h1>Home</h1> }\n"),
            ItemKind::Layout => plain(
                "layout",
                "Shell",
                "layout Shell(Markup children) { <main>@{children}</main> }\n",
            ),
            ItemKind::Store => apart(
                "cart.store.lr",
                "store",
                "Cart",
                "store Cart { mut number count = 0 }\n",
            ),
            ItemKind::Collection => apart(
                "post.content.lr",
                "collection",
                "Post",
                "collection Post from \"content/blog/*.md\" { string title }\n",
            ),
            ItemKind::Tag => plain("tag", "Todos", "tag Todos\n"),
            ItemKind::Session => Self {
                above: "import { Visit } from \"~/lib/types\"\n",
                ..apart(
                    "session.server.lr",
                    "session",
                    "session",
                    "@maxAge(30d, renew: 1d)\nsession Visit\n",
                )
            },
            ItemKind::Cookie => apart(
                "currency.server.lr",
                "cookie",
                "currency",
                "@maxAge(365d)\ncookie string currency\n",
            ),
            ItemKind::Metric => Self {
                above: "import { Labels } from \"~/lib/types\"\n",
                ..apart(
                    "sales-in-all.server.lr",
                    "metric",
                    "salesInAll",
                    "metric Counter<Labels> salesInAll\n",
                )
            },
            ItemKind::Config => plain("config", "config", "config { }\n"),
            ItemKind::Tokens => plain("tokens", "tokens", "tokens { color { ink: \"black\" } }\n"),
            ItemKind::Theme => plain("theme", "Dark", "theme Dark { color { ink: \"white\" } }\n"),
            // Any file takes one.
            ItemKind::Test => plain("test", "test", "test \"adds\" { assert 1 + 1 == 2 }\n"),
            // Its error isn't of this table.
            ItemKind::Setup => Self {
                above: "import { Chart } from \"chart.js\"\n",
                ..plain("", "", "Chart.register(1)\n")
            },
        }
    }

    /// The row of `kind`, as a file of the kind `file` writes it: "Every function in `db/` **must** say whether it
    /// reads or writes, with `@reads` or `@writes`".
    fn in_file(kind: ItemKind, file: FileKind) -> Self {
        let row = Self::of(kind);
        if (kind, file) != (ItemKind::Function, FileKind::Database) {
            return row;
        }
        let written = "@reads()\nfunction number twice(number n) { return n + n }\n";
        Self { written, ..row }
    }

    /// What's above it in `file`, which may not take it. One that takes no `impl` takes no record either,
    /// so the type is imported there.
    fn above_in(&self, file: &File) -> &'static str {
        if self.word == "impl" && !file.takes(ItemKind::Impl) {
            "import { Shelf } from \"~/lib/types\"\n"
        } else {
            self.above
        }
    }

    /// Its text with `part`, its word or its name, marked where it first stands.
    fn marking(&self, part: &str) -> String {
        assert!(
            self.written.contains(part),
            "{part:?} in {:?}",
            self.written
        );
        self.written.replacen(part, &format!("«{part}»"), 1)
    }

    /// Where its first word stands, behind its attributes.
    fn start(&self) -> usize {
        match self.written.find('\n') {
            Some(end) if self.written.starts_with('@') => end + 1,
            _ => 0,
        }
    }
}

/// Asserts that `list` names every variant of its enum, which are numbered from `0`.
fn assert_lists_all<K: Copy + PartialEq + std::fmt::Debug>(
    list: &[K],
    number: impl Fn(K) -> usize,
) {
    for (n, &kind) in list.iter().enumerate() {
        assert_eq!(
            number(kind),
            n,
            "{kind:?} is out of its place, or one before it is missing"
        );
    }
}

/// A kind added to either enum has no place in the lists, and no row, until it's written here.
#[test]
fn the_table_has_a_row_for_every_kind() {
    // `Ignored` is declared last, for a file that isn't Laros source.
    assert!(!FILES.contains(&FileKind::Ignored));
    assert_lists_all(&FILES[..], |kind| kind as usize);
    assert_eq!(FILES.len(), FileKind::Ignored as usize);
    assert_lists_all(&DECLARATIONS[..], |kind| kind as usize);
    assert_eq!(DECLARATIONS.last(), Some(&ItemKind::Setup));
}
