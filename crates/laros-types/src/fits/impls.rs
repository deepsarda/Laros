//! Where a type has the functions of an interface from.

use laros_base::{ItemKey, ItemKind};
use laros_hir::StdId;

use crate::decl::{DeclDb, TypeDeclKind};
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
        return order_of(db, ty, &mut Vec::new());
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

/// The `impl` of `Comparable` that `ty` has: what `<`, `.sorted()` and `.max()` need. A newtype without one of its own
/// has that of the type in it. Those that hold themselves are `visited`.
fn order_of(db: &dyn DeclDb, ty: &Ty, visited: &mut Vec<TypeDefId>) -> Option<ImplOf> {
    laros_base::maybe_grow(|| match ty {
        Ty::Prim(Prim::Number | Prim::String) | Ty::Unknown | Ty::Never => Some(ImplOf::BuiltIn),
        Ty::Pii(inner) | Ty::Owned(inner) => order_of(db, inner, visited),
        Ty::Adt(adt) => {
            let is_built_in = matches!(
                adt.def,
                TypeDefId::Std(id)
                    if matches!(
                        id.name(),
                        "Instant"
                            | "PlainDate"
                            | "PlainTime"
                            | "PlainDateTime"
                            | "ZonedDateTime"
                            | "Duration"
                            | "Money"
                            | "Percent"
                            | "Size"
                            | "Rate"
                    )
            );
            if is_built_in {
                return Some(ImplOf::BuiltIn);
            }
            let own = written_impl(db, &adt.def, &TypeDefId::Std(StdId::COMPARABLE));
            if own.is_some() || visited.contains(&adt.def) {
                return own;
            }
            let TypeDefId::Item(key) = &adt.def else {
                return None;
            };
            if key.kind != ItemKind::Newtype {
                return None;
            }
            let declared = db.type_decl(key)?;
            let TypeDeclKind::Newtype { inner, .. } = &declared.kind else {
                return None;
            };
            visited.push(adt.def.clone());
            order_of(db, inner, visited)
        }
        Ty::Prim(Prim::Boolean)
        | Ty::Void
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Package(_)
        | Ty::CatchErr(_)
        | Ty::Nullable(_)
        | Ty::Fn(_) => None,
    })
}
