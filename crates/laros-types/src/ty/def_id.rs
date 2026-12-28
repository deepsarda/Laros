//! Nominal type identity shared across `Ty`, `stdlib`, and declaration queries.

use laros_base::ItemKey;
use laros_hir::{CurrencyId, StdId};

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

    /// Returns `true` if this is the standard library entry `id`.
    #[must_use]
    pub fn is_std(&self, id: StdId) -> bool {
        matches!(self, Self::Std(other) if *other == id)
    }

    /// Returns `true` if this is a standard library entry with declared name `name`.
    #[must_use]
    pub fn is_std_named(&self, name: &str) -> bool {
        matches!(self, Self::Std(other) if other.name() == name)
    }
}
