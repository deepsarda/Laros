//! What a name that's found nowhere is used as, and which declarations can stand there.

use crate::item_tree::ItemKind;
use crate::resolve::lookup::{Namespace, Next, Place};
use crate::resolve::nearest::Wanted;

/// What a name found nowhere is used as, as far as that says which declaration it can mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsedAs {
    /// A value, or what's called: the `cart` of `show(cart)`, of `cart.total` and of `cart()`.
    Value,
    /// A type, or what a `uses` clause names, which may be a store.
    Type,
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
            // What's imported can't be set. The paths of a page are made when the app is built, where other
            // functions can run.
            Namespace::Value {
                place: Place::Target,
                ..
            }
            | Namespace::Value {
                place: Place::List,
                next: Next::Arguments,
            } => return None,
            Namespace::Value { .. } => Self::Value,
            // A case, or a name that the pattern itself declares.
            Namespace::CasePattern { qualified: false } => return None,
            Namespace::Type if wanted == Wanted::TypeHead => return None,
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
            // `UserId("u_1")` builds a newtype, and `Shape.Circle` is a case.
            Self::Value => {
                kind.is_type()
                    || matches!(
                        kind,
                        ItemKind::Function | ItemKind::Constant | ItemKind::Tag | ItemKind::Store
                    )
            }
            Self::Type => kind.is_type() || kind == ItemKind::Store,
            Self::Element => matches!(
                kind,
                ItemKind::Component | ItemKind::Store | ItemKind::Page | ItemKind::Layout
            ),
            Self::Implemented => takes_an_impl(kind),
        }
    }
}

/// Whether an `impl` can be for a declaration of `kind` (Language specification → Types → Where an impl block
/// goes, rule 1).
pub(in crate::resolve) const fn takes_an_impl(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Record | ItemKind::Union | ItemKind::Newtype)
}
