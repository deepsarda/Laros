//! Where a type has the functions of an interface from.

use laros_base::ItemKey;
use laros_hir::StdId;

use crate::decl::DeclDb;
use crate::ty::{Prim, Ty, TypeDefId};

/// The `impl` that a type has of an interface.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImplOf {
    /// The `impl` block with this key.
    Written(ItemKey),
    /// The language's own, like that of `Comparable` for `number`.
    BuiltIn,
    /// The one that a function around it was called with, for the constraint at this position among those of
    /// the functions around it, the outermost's first. A type parameter has no other.
    PassedOn(usize),
}

/// The `impl` of `interface` that `ty` has. `None` for a type without one, and for a type parameter: only the
/// function that declares it says what it has.
#[must_use]
pub fn impl_of(db: &dyn DeclDb, ty: &Ty, interface: &TypeDefId) -> Option<ImplOf> {
    if interface.is_std(StdId::COMPARABLE) {
        return order_of(db, ty);
    }
    let Ty::Adt(adt) = ty else {
        return None;
    };
    written_impl(db, &adt.def, interface)
}

fn written_impl(db: &dyn DeclDb, def: &TypeDefId, interface: &TypeDefId) -> Option<ImplOf> {
    let impls = db.impls_of(def);
    let block = impls
        .interfaces()
        .find(|block| block.interface.as_ref() == Some(interface))?;
    Some(ImplOf::Written(block.impl_key.clone()))
}

/// The `impl` of `Comparable` that `ty` has: what `<`, `.sorted()` and `.max()` need (Language specification → Types →
/// Interfaces, rule 6).
fn order_of(db: &dyn DeclDb, ty: &Ty) -> Option<ImplOf> {
    let mut ty = ty;
    while let Ty::Pii(inner) | Ty::Owned(inner) = ty {
        ty = inner;
    }
    let adt = match ty {
        Ty::Prim(Prim::Number | Prim::String) | Ty::Unknown | Ty::Never => {
            return Some(ImplOf::BuiltIn);
        }
        Ty::Adt(adt) => adt,
        Ty::Prim(Prim::Boolean)
        | Ty::Void
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Package(_)
        | Ty::CatchErr(_)
        | Ty::Nullable(_)
        | Ty::Fn(_)
        | Ty::Pii(_)
        | Ty::Owned(_) => return None,
    };
    let TypeDefId::Std(id) = adt.def else {
        return written_impl(db, &adt.def, &TypeDefId::Std(StdId::COMPARABLE));
    };
    let has_order = match id {
        StdId::MONEY => is_of_one_currency(&adt.args),
        StdId::INSTANT
        | StdId::PLAIN_DATE
        | StdId::PLAIN_TIME
        | StdId::PLAIN_DATE_TIME
        | StdId::ZONED_DATE_TIME
        | StdId::DURATION
        | StdId::PERCENT
        | StdId::SIZE
        | StdId::RATE => true,
        _ => false,
    };
    has_order.then_some(ImplOf::BuiltIn)
}

/// Whether the compiler can see the currency of a `Money` with these type arguments. A type parameter may stand for
/// `Currency`, which is any of them.
fn is_of_one_currency(args: &[Ty]) -> bool {
    match args {
        [Ty::Adt(currency)] => matches!(currency.def, TypeDefId::Currency(_)),
        [currency] => matches!(currency, Ty::Unknown | Ty::Never),
        _ => false,
    }
}
