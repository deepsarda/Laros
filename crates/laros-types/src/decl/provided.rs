//! Provided values: which type each provider gives, and whether there always is one (Language specification →
//! Effects and contexts → Provided values).

use laros_hir::Item;

use crate::fits::as_result_ty;
use crate::ty::{Ty, TypeDefId};

use super::{DeclDb, ItemSignatureKind};

/// What code gets that names a store, or a type with a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provided {
    /// A value each time.
    Always,
    /// A value, or `null` where there's none, which turns nobody away.
    OrNone,
    /// A value, or the caller is turned away.
    OrRefusal,
}

/// The type that the function `item` provides, and how. `None` if it's no provider.
#[must_use]
pub fn provided_by(db: &dyn DeclDb, item: &Item) -> Option<(TypeDefId, Provided)> {
    let is_marked = |with: &str| item.attrs.iter().any(|attr| attr.as_str() == with);
    let is_identity = is_marked("identity");
    if !is_identity && !is_marked("provides") {
        return None;
    }
    let signature = db.signature(&item.key);
    let ItemSignatureKind::Function(function) = &signature.kind else {
        return None;
    };
    let returned = &function.return_ty;
    let value = as_result_ty(returned).map_or(returned, |(value, _)| value);
    let Ty::Adt(provided) = value.behind_null() else {
        return None;
    };
    let answer = if is_identity || value != returned || !function.requires.is_empty() {
        Provided::OrRefusal
    } else if matches!(value, Ty::Nullable(_)) {
        Provided::OrNone
    } else {
        Provided::Always
    };
    Some((provided.def.clone(), answer))
}
