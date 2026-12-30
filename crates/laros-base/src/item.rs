//! The position-free identity of a declaration and of an import: what every stage, from the
//! item tree to the diagnostics, names a declaration by.
//!
//! It lives here, beside [`FilePath`] and [`Name`], because it's the one identity every crate
//! shares: the item tree makes it, the query database interns it, and a diagnostic's anchor
//! names a declaration by it (Compiler → 12. Diagnostics → Anchors: where a diagnostic
//! points). None of it is a position: adding a declaration or a blank line above another
//! leaves that one's key as it was.

use crate::{FilePath, Name};

/// The kind of a top-level (or `impl`-nested) declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ItemKind {
    Function,
    Component,
    Page,
    Layout,
    Store,
    Record,
    Union,
    Newtype,
    Interface,
    Impl,
    Collection,
    Tag,
    Session,
    Cookie,
    Metric,
    Config,
    Tokens,
    Theme,
    Test,
    Constant,
    Setup,
}

impl ItemKind {
    /// The word that starts a declaration of this kind, like `component`; `None` for a constant and a
    /// setup statement, which start with what they hold.
    #[must_use]
    pub const fn word(self) -> Option<&'static str> {
        Some(match self {
            Self::Function => "function",
            Self::Component => "component",
            Self::Page => "page",
            Self::Layout => "layout",
            Self::Store => "store",
            Self::Record => "record",
            Self::Union => "union",
            Self::Newtype => "newtype",
            Self::Interface => "interface",
            Self::Impl => "impl",
            Self::Collection => "collection",
            Self::Tag => "tag",
            Self::Session => "session",
            Self::Cookie => "cookie",
            Self::Metric => "metric",
            Self::Config => "config",
            Self::Tokens => "tokens",
            Self::Theme => "theme",
            Self::Test => "test",
            Self::Constant | Self::Setup => return None,
        })
    }

    /// Returns `true` if this declaration introduces a type name (`record`, `union`, `newtype`,
    /// `interface`, `collection`).
    #[must_use]
    pub const fn is_type(self) -> bool {
        match self {
            Self::Record | Self::Union | Self::Newtype | Self::Interface | Self::Collection => true,
            Self::Function
            | Self::Component
            | Self::Page
            | Self::Layout
            | Self::Store
            | Self::Impl
            | Self::Tag
            | Self::Session
            | Self::Cookie
            | Self::Metric
            | Self::Config
            | Self::Tokens
            | Self::Theme
            | Self::Test
            | Self::Constant
            | Self::Setup => false,
        }
    }

    /// Returns `true` for a component, page, layout or store: a declaration whose body runs once
    /// per instance and whose functions see each other in any order (Language specification →
    /// Declarations → Scope, rule 2; Components, pages and layouts → The body).
    #[must_use]
    pub const fn has_component_body(self) -> bool {
        match self {
            Self::Component | Self::Page | Self::Layout | Self::Store => true,
            Self::Function
            | Self::Record
            | Self::Union
            | Self::Newtype
            | Self::Interface
            | Self::Impl
            | Self::Collection
            | Self::Tag
            | Self::Session
            | Self::Cookie
            | Self::Metric
            | Self::Config
            | Self::Tokens
            | Self::Theme
            | Self::Test
            | Self::Constant
            | Self::Setup => false,
        }
    }

    /// Returns `true` if this declaration introduces a top-level name in file scope.
    ///
    /// `session SessionData` configures the session using an existing record type and does
    /// NOT declare a new top-level name.
    #[must_use]
    pub const fn has_file_scope_name(self) -> bool {
        match self {
            Self::Function
            | Self::Component
            | Self::Page
            | Self::Layout
            | Self::Store
            | Self::Record
            | Self::Union
            | Self::Newtype
            | Self::Interface
            | Self::Collection
            | Self::Tag
            | Self::Cookie
            | Self::Metric
            | Self::Constant => true,
            Self::Impl
            | Self::Session
            | Self::Config
            | Self::Tokens
            | Self::Theme
            | Self::Test
            | Self::Setup => false,
        }
    }
}

/// What holds a function that isn't at a file's top level, or what a package's union holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Container {
    /// An `impl` block: the function is a method of its type.
    Impl(ImplKey),
    /// An `interface`: the function is one of its signatures, which an `impl` of it gives a
    /// body.
    Interface(Name),
    /// A union of a package's types: the files that these are from, where one isn't from the union's own. Its name is
    /// how it prints, and two can print alike: `Item | Extra`, with the `Item` of another file.
    Union(Name),
}

/// Identifies the enclosing `impl` block of a method.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ImplKey {
    pub target_type: Name,
    pub interface_name: Option<Name>,
}

impl ImplKey {
    /// The name of the type it's for, without the types in its `< >`: the key has the type as it's written,
    /// with a space between each two tokens.
    #[must_use]
    pub fn type_name(&self) -> &str {
        self.target_type
            .as_str()
            .split(' ')
            .next()
            .unwrap_or_default()
    }
}

/// What names a declaration within its file, for its [`ItemKey`].
///
/// Typed rather than a string, so no name a user writes can collide with the name of a
/// declaration that has none (a test, a setup statement, an `impl`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ItemName {
    /// Named by an identifier: a function, component, page, layout, store, type, tag, cookie,
    /// metric, theme or constant.
    Ident(Name),
    /// The one `config` or `tokens` declaration of its file, which has no name of its own.
    Sole,
    /// `impl Interface for Type` or `impl Type`, named by the types it's written with.
    Impl(ImplKey),
    /// `session SessionData`, named by the type it configures, as written.
    Session(Box<str>),
    /// `test "title" { ... }`, named by its title's text.
    Test(Box<str>),
    /// The file's `n`th top-level setup statement, counting from `0`.
    Setup(u32),
    /// A declaration whose name error recovery lost.
    Missing,
}

impl ItemName {
    /// The identifier, for a declaration named by one.
    #[must_use]
    pub const fn ident(&self) -> Option<&Name> {
        match self {
            Self::Ident(name) => Some(name),
            Self::Sole
            | Self::Impl(_)
            | Self::Session(_)
            | Self::Test(_)
            | Self::Setup(_)
            | Self::Missing => None,
        }
    }
}

/// The identity of a declaration: its file, kind, name and container.
///
/// When a file has the same `(kind, name, container)` twice, `nth` tells them apart in written order
/// (`0, 1, ...`). In a valid file only an `impl` may be there twice: `impl P { … }` and another one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemKey {
    pub file: FilePath,
    pub kind: ItemKind,
    pub name: ItemName,
    pub nth: u32,
    /// What holds it, for a function in an `impl` or an `interface`, or what a package's union holds; `None` for
    /// anything else at a file's top level.
    pub container: Option<Container>,
}

impl ItemKey {
    /// For a function in an `impl`, the key of the first `impl` of its file that's written with the same types.
    /// The function's own key doesn't say which of them it's in, and `self` is the same in each.
    #[must_use]
    pub fn first_impl(&self) -> Option<Self> {
        let Some(Container::Impl(of)) = &self.container else {
            return None;
        };
        Some(Self {
            file: self.file.clone(),
            kind: ItemKind::Impl,
            name: ItemName::Impl(of.clone()),
            nth: 0,
            container: None,
        })
    }

    /// Whether this is the layout around every page, which may write the outer two elements of the document (Language
    /// specification → Markup → Tags, rule 11).
    #[must_use]
    pub fn is_root_layout(&self) -> bool {
        self.kind == ItemKind::Layout && self.file.as_str() == "routes/layout.lr"
    }
}

/// The identity of an `import` declaration: its file and the path it imports, written as it
/// is in the file.
///
/// `nth` tells apart imports of one path in one file, in written order: in a valid file it's
/// always `0`. An import added above another of a different path leaves that one's key alone.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ImportKey {
    pub file: FilePath,
    pub path: Box<str>,
    pub nth: u32,
}
