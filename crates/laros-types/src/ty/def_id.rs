//! Nominal type identity shared across `Ty`, `stdlib`, and declaration queries.

use laros_base::ItemKey;
use laros_hir::{CurrencyId, LibraryFile, LibraryOwner, Resolution, StdId, StdKind};

/// Identity of a nominal type declaration: a user item, a built-in standard library type, or an
/// ISO 4217 currency record.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TypeDefId {
    /// A user-declared `record`, `union`, `newtype`, `interface`, or `collection`.
    Item(ItemKey),
    /// A built-in standard library type (or type-usable built-in API such as `Markup`, `Action`).
    Std(StdId),
    /// An ISO 4217 currency record (`Inr`, `Usd`, ...).
    Currency(CurrencyId),
}

impl TypeDefId {
    /// The declared display name of this type (never an import alias).
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Item(key) => key.name.ident().map_or("<missing>", |n| n.as_str()),
            Self::Std(id) => id.name(),
            Self::Currency(id) => id.name(),
        }
    }

    /// Returns `true` if this is a user-declared item.
    #[must_use]
    pub const fn as_item(&self) -> Option<&ItemKey> {
        match self {
            Self::Item(key) => Some(key),
            Self::Std(_) | Self::Currency(_) => None,
        }
    }

    /// The type of the project or of the library that a name before a dot means: `Shape` in `Shape.Circle`.
    #[must_use]
    pub fn named_by(name: &Resolution) -> Option<Self> {
        match name {
            Resolution::Item(key) => Some(Self::Item(key.clone())),
            Resolution::Std(id) => Some(Self::Std(*id)),
            Resolution::Local(_)
            | Resolution::Currency(_)
            | Resolution::CaseWaiting
            | Resolution::FieldWaiting
            | Resolution::External(_)
            | Resolution::TypeParam(_)
            | Resolution::SelfType
            | Resolution::Unknown => None,
        }
    }

    /// The declaration that has its fields or its cases, a library's type included. `None` for a
    /// type that nothing declares, like `boolean` and `Inr`.
    #[must_use]
    pub fn key(&self) -> Option<&ItemKey> {
        match self {
            Self::Item(key) => Some(key),
            Self::Std(id) => {
                let facts = || LibraryFile::of(LibraryOwner::Std(*id))?.facts();
                Some(&LibraryFile::declaration(*id).or_else(facts)?.key)
            }
            Self::Currency(_) => None,
        }
    }

    /// Returns `true` if this is the standard library entry `id`.
    #[must_use]
    pub fn is_std(&self, id: StdId) -> bool {
        matches!(self, Self::Std(other) if *other == id)
    }

    /// Returns `true` if this is a standard library entry with declared name `name`, which only the compiler's own code
    /// writes: a debug build panics at one that the library doesn't have.
    #[must_use]
    pub fn is_std_named(&self, name: &str) -> bool {
        debug_assert!(
            library_type(name).is_some(),
            "the library has no type `{name}`"
        );
        matches!(self, Self::Std(other) if other.name() == name)
    }
}

/// The library's type `name`. Some, like `Markup` and `Action`, stand among the names that code calls.
pub(crate) fn library_type(name: &str) -> Option<StdId> {
    StdId::of(name, StdKind::Type).or_else(|| StdId::of(name, StdKind::Api))
}
