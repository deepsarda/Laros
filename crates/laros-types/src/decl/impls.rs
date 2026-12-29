//! Declaration `impls_of` query: collects all `impl` blocks for a type strictly inside the
//! type's own file (Language specification → Types → Where an impl block goes). Never scans the whole project.

use laros_base::{ItemKey, ItemKind, Name};

use crate::ty::TypeDefId;

use super::DeclDb;
use super::signature::ItemSignatureKind;

/// One method inside an `impl` block.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImplMethodInfo {
    pub key: ItemKey,
    pub name: Name,
}

/// Summary of one `impl` block attached to a type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImplBlockInfo {
    pub impl_key: ItemKey,
    pub interface: Option<TypeDefId>,
    pub interface_name: Option<Name>,
    pub methods: Vec<ImplMethodInfo>,
    /// [`Item::has_lost_part`](laros_hir::Item::has_lost_part): a method that isn't here may be the lost one.
    pub has_lost_part: bool,
}

impl ImplBlockInfo {
    /// Returns `true` if this is an `impl Interface for Type` block.
    #[must_use]
    pub const fn is_interface_impl(&self) -> bool {
        self.interface.is_some() || self.interface_name.is_some()
    }
}

/// All `impl` blocks declared for a type in its own file, preserved in deterministic written order.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ImplsOf {
    /// Every `impl` block for this type in written source order.
    pub blocks: Vec<ImplBlockInfo>,
}

impl ImplsOf {
    /// Iterates over inherent `impl Type { ... }` blocks in written order.
    pub fn inherent(&self) -> impl Iterator<Item = &ImplBlockInfo> {
        self.blocks.iter().filter(|b| !b.is_interface_impl())
    }

    /// Iterates over `impl Interface for Type { ... }` blocks in written order.
    pub fn interfaces(&self) -> impl Iterator<Item = &ImplBlockInfo> {
        self.blocks.iter().filter(|b| b.is_interface_impl())
    }
}

/// Computes `impls_of(def)` reading only `def`'s own file (`ItemTree` + each `impl`'s `signature`).
#[must_use]
pub fn compute_impls_of(db: &dyn DeclDb, def: &TypeDefId) -> ImplsOf {
    let TypeDefId::Item(target_key) = def else {
        return ImplsOf::default();
    };
    let Some(tree) = db.file_items(&target_key.file) else {
        return ImplsOf::default();
    };

    let mut blocks = Vec::new();
    for item in &tree.items {
        if item.kind() != ItemKind::Impl {
            continue;
        }
        let sig = db.signature(&item.key);
        let ItemSignatureKind::Impl {
            interface,
            target_def,
            ..
        } = &sig.kind
        else {
            continue;
        };
        if target_def.as_ref() != Some(def) {
            continue;
        }

        let interface_name = match &item.key.name {
            laros_base::ItemName::Impl(impl_key) => impl_key.interface_name.clone(),
            laros_base::ItemName::Ident(_)
            | laros_base::ItemName::Sole
            | laros_base::ItemName::Session(_)
            | laros_base::ItemName::Test(_)
            | laros_base::ItemName::Setup(_)
            | laros_base::ItemName::Missing => None,
        };
        let methods = item
            .inner
            .iter()
            .map(|m| ImplMethodInfo {
                key: m.key.clone(),
                name: m.name.clone(),
            })
            .collect();

        blocks.push(ImplBlockInfo {
            impl_key: item.key.clone(),
            interface: interface.clone(),
            interface_name,
            methods,
            has_lost_part: item.has_lost_part,
        });
    }

    ImplsOf { blocks }
}
