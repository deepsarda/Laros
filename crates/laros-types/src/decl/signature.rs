//! What the signature of a declaration says: its parameters, what it gives, its type parameters and its clauses. It
//! names other types only by their [`TypeDefId`], so a change of their fields or members leaves it as it is.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::Diagnostic;
use laros_hir::TypeRefId;

use crate::ty::{Ty, TypeDefId, TypeParamId};

use super::runs::Runs;

/// A generic type parameter declared on a function, record, union, or component.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeParamSig {
    pub id: TypeParamId,
    pub name: Name,
    /// What it is where nothing in a call says it. `None` in Laros, which wants to be told then; a package's
    /// always has one.
    pub left_open: Option<Ty>,
}

/// A `where T is Interface` constraint in a function's signature.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConstraintSig {
    pub param: TypeParamId,
    pub param_name: Name,
    pub interface: Option<TypeDefId>,
    pub interface_name: Name,
    /// Index of the interface `TypeRef` inside the signature body, for diagnostics.
    pub interface_ty_ref: TypeRefId,
}

/// A parameter in a function, component, page, layout, or tag signature.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParamSig {
    pub name: Name,
    pub ty: Ty,
    pub has_default: bool,
    pub is_lost: bool,
}

impl ParamSig {
    /// Whether it's the one that `name` means. Two names that are missing are two mistakes, and not the same name.
    #[must_use]
    pub fn is_called(&self, name: &Name) -> bool {
        !name.is_missing() && self.name == *name
    }
}

/// Signature of a `function`, `impl` method, or `interface` method.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FnSig {
    pub runs: Runs,
    pub type_params: Vec<TypeParamSig>,
    pub params: Vec<ParamSig>,
    pub return_ty: Ty,
    pub constraints: Vec<ConstraintSig>,
    pub requires: Vec<Ty>,
    pub uses: Vec<Ty>,
    pub reports: Vec<Ty>,
}

/// Signature of a `component`, `page`, or `layout`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CallableSig {
    pub type_params: Vec<TypeParamSig>,
    pub params: Vec<ParamSig>,
    pub requires: Vec<Ty>,
    pub uses: Vec<Ty>,
}

/// Position-free, Salsa-free signature of one declaration.
///
/// Firewall invariant: for `Record`, `Union`, `Newtype`, `Interface`, and `Collection`, field and
/// member types live strictly in [`TypeDecl`](super::TypeDecl), never here.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemSignatureKind {
    Function(FnSig),
    Component(CallableSig),
    Page(CallableSig),
    Layout(CallableSig),
    Record {
        type_params: Vec<TypeParamSig>,
    },
    Union {
        type_params: Vec<TypeParamSig>,
    },
    Newtype,
    Interface,
    Collection,
    Tag {
        params: Vec<ParamSig>,
    },
    Impl {
        interface: Option<TypeDefId>,
        target_def: Option<TypeDefId>,
        target: Ty,
    },
    Constant {
        ty: Ty,
    },
    Cookie {
        ty: Ty,
    },
    Metric {
        ty: Ty,
    },
    Session {
        ty: Ty,
    },
    Store,
    Config {
        /// The type of each `env` entry, by its name.
        env: BTreeMap<Name, Ty>,
    },
    Tokens,
    Theme,
    Test,
    Setup,
    Missing,
}

/// Complete cached result of `signature(item)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ItemSignature {
    pub kind: ItemSignatureKind,
    /// Whether it has an attribute or a default, whose code `infer` checks. Only then does `infer` read the
    /// signature's body, which also changes with the type of each field.
    pub has_code: bool,
    /// Diagnostics emitted while lowering written types in this declaration's signature header.
    pub diagnostics: Vec<Diagnostic>,
}

impl ItemSignature {
    /// Returns the number of generic type parameters declared on this item.
    #[must_use]
    pub fn type_param_count(&self) -> usize {
        self.type_params().len()
    }

    /// The generic type parameters declared on this item.
    #[must_use]
    pub fn type_params(&self) -> &[TypeParamSig] {
        match &self.kind {
            ItemSignatureKind::Function(sig) => &sig.type_params,
            ItemSignatureKind::Component(sig)
            | ItemSignatureKind::Page(sig)
            | ItemSignatureKind::Layout(sig) => &sig.type_params,
            ItemSignatureKind::Record { type_params }
            | ItemSignatureKind::Union { type_params } => type_params,
            ItemSignatureKind::Newtype
            | ItemSignatureKind::Interface
            | ItemSignatureKind::Collection
            | ItemSignatureKind::Tag { .. }
            | ItemSignatureKind::Impl { .. }
            | ItemSignatureKind::Constant { .. }
            | ItemSignatureKind::Cookie { .. }
            | ItemSignatureKind::Metric { .. }
            | ItemSignatureKind::Session { .. }
            | ItemSignatureKind::Store
            | ItemSignatureKind::Config { .. }
            | ItemSignatureKind::Tokens
            | ItemSignatureKind::Theme
            | ItemSignatureKind::Test
            | ItemSignatureKind::Setup
            | ItemSignatureKind::Missing => &[],
        }
    }

    /// What its `requires` names, and what its `uses` does.
    #[must_use]
    pub fn requires_and_uses(&self) -> (&[Ty], &[Ty]) {
        if let ItemSignatureKind::Function(sig) = &self.kind {
            (&sig.requires, &sig.uses)
        } else if let ItemSignatureKind::Component(sig)
        | ItemSignatureKind::Page(sig)
        | ItemSignatureKind::Layout(sig) = &self.kind
        {
            (&sig.requires, &sig.uses)
        } else {
            (&[], &[])
        }
    }

    /// If this is an `impl` item, returns its resolved target [`TypeDefId`].
    #[must_use]
    pub fn impl_target(&self) -> Option<&TypeDefId> {
        match &self.kind {
            ItemSignatureKind::Impl { target_def, .. } => target_def.as_ref(),
            ItemSignatureKind::Function(_)
            | ItemSignatureKind::Component(_)
            | ItemSignatureKind::Page(_)
            | ItemSignatureKind::Layout(_)
            | ItemSignatureKind::Record { .. }
            | ItemSignatureKind::Union { .. }
            | ItemSignatureKind::Newtype
            | ItemSignatureKind::Interface
            | ItemSignatureKind::Collection
            | ItemSignatureKind::Tag { .. }
            | ItemSignatureKind::Constant { .. }
            | ItemSignatureKind::Cookie { .. }
            | ItemSignatureKind::Metric { .. }
            | ItemSignatureKind::Session { .. }
            | ItemSignatureKind::Store
            | ItemSignatureKind::Config { .. }
            | ItemSignatureKind::Tokens
            | ItemSignatureKind::Theme
            | ItemSignatureKind::Test
            | ItemSignatureKind::Setup
            | ItemSignatureKind::Missing => None,
        }
    }
}
