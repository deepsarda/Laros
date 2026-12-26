//! What a name that's found nowhere is used as, and which declarations can stand there.

use crate::file_kind::FileKind;
use crate::item_tree::{ItemKind, Shared};
use crate::resolve::lookup::{Namespace, Next, Place};
use crate::resolve::nearest::Wanted;

/// What a name found nowhere is used as, as far as that says which declaration it can mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsedAs {
    /// A value by itself, like the `cart` of `show(cart)`.
    Value,
    /// What's called: `cart()`, or `UserId("u_1")`.
    Called,
    /// What has a member or an item: `cart.total`, `carts[0]`.
    Holder,
    /// The function that gives the paths of a page when the app is built: `@shared(paths: articlePaths())`.
    PathsOfAPage,
    /// The function that a `mock` replaces.
    Mocked,
    /// The tag of a `@reads` or a `@writes`.
    Tag,
    /// A type.
    Type,
    /// What a `uses` clause names: a type or a store.
    Used,
    /// A tag in markup: `<Card />`.
    Element,
    /// The type of an `impl`, in its head or in its functions.
    Implemented,
}

impl UsedAs {
    /// What a name is used as that's looked up in `namespace` and written as `wanted`, or `None` where
    /// no import of the project's could mend it.
    pub(super) fn of(namespace: Namespace<'_>, wanted: Wanted) -> Option<Self> {
        Some(match namespace {
            Namespace::Value { next, place } => match (place, next) {
                // What's imported can't be set, and no function of the project is the tag of a string.
                (Place::Target, _) | (_, Next::Text { .. }) => return None,
                (Place::Tag, _) => Self::Tag,
                (Place::Paths, _) => Self::PathsOfAPage,
                (Place::Mocked, _) => Self::Mocked,
                (Place::Indexed, _) | (Place::Any, Next::Member { .. }) => Self::Holder,
                (Place::Any, Next::Arguments) => Self::Called,
                (Place::Any, Next::Other) => Self::Value,
            },
            // A case, or a name that the pattern itself declares.
            Namespace::CasePattern { qualified: false } => return None,
            Namespace::Type if wanted == Wanted::TypeHead => return None,
            Namespace::Type if wanted == Wanted::Used => Self::Used,
            Namespace::Type | Namespace::IsTarget | Namespace::CasePattern { qualified: true } => {
                Self::Type
            }
            Namespace::Component => Self::Element,
        })
    }

    /// Whether a declaration of `kind` can stand there. A cookie and a metric never do: they belong in a
    /// server file, which shares neither.
    pub(super) fn takes(self, kind: ItemKind) -> bool {
        match self {
            Self::Value => matches!(
                kind,
                ItemKind::Function | ItemKind::Constant | ItemKind::Tag
            ),
            // `UserId("u_1")` builds a newtype, and `Account(asha)` a union's value.
            Self::Called => matches!(
                kind,
                ItemKind::Function | ItemKind::Tag | ItemKind::Newtype | ItemKind::Union
            ),
            Self::Holder => {
                kind.is_type()
                    || matches!(kind, ItemKind::Constant | ItemKind::Tag | ItemKind::Store)
            }
            Self::PathsOfAPage | Self::Mocked => kind == ItemKind::Function,
            Self::Tag => kind == ItemKind::Tag,
            Self::Type => kind.is_type(),
            Self::Used => kind.is_type() || kind == ItemKind::Store,
            Self::Element => matches!(
                kind,
                ItemKind::Component | ItemKind::Store | ItemKind::Page | ItemKind::Layout
            ),
            Self::Implemented => takes_an_impl(kind),
        }
    }

    /// Whether the function that a file of the kind `declared_in` shares with `word` can be used so in a
    /// file of the kind `used_in` (Language specification → Modules → What a module shares).
    pub(super) fn may_run(self, word: Shared, declared_in: FileKind, used_in: FileKind) -> bool {
        if self == Self::Mocked {
            return word == Shared::Expose;
        }
        let is_server = matches!(used_in, FileKind::Server | FileKind::RouteServer);
        match declared_in {
            // "It holds database calls only" (rule 5).
            FileKind::Server | FileKind::RouteServer | FileKind::Client | FileKind::Worker
                if used_in == FileKind::Database =>
            {
                false
            }
            FileKind::Server | FileKind::RouteServer => {
                word == Shared::Expose || is_server || self == Self::PathsOfAPage
            }
            FileKind::Client | FileKind::Worker => !is_server,
            FileKind::Page
            | FileKind::Layout
            | FileKind::NotFound
            | FileKind::Forbidden
            | FileKind::Database
            | FileKind::Component
            | FileKind::Store
            | FileKind::Content
            | FileKind::Test
            | FileKind::Tokens
            | FileKind::Config
            | FileKind::Ordinary
            | FileKind::Ignored => true,
        }
    }
}

/// Whether an `impl` can be for a declaration of `kind` (Language specification → Types → Where an impl block
/// goes, rule 1).
pub(in crate::resolve) const fn takes_an_impl(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Record | ItemKind::Union | ItemKind::Newtype)
}
