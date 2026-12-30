//! Type-inhabitation fixed-point core using canonical DNF antichains of required type-parameter
//! bitmasks.
//!
//! - `InhabitedFn::FALSE` = `[]` (empty disjunction: never inhabited).
//! - `InhabitedFn::TRUE` = `[0]` (empty conjunction: always inhabited).
//! - `Either<A, B>` = `[1 << 0, 1 << 1]`.
//! - `Pair<A, B>` = `[(1 << 0) | (1 << 1)]`.
//! - Conservatively widens to `InhabitedFn::TRUE` when arity > 16 or antichain > 64 masks so
//!   fixed-point iteration is fast and never emits false uninhabited errors.

use laros_hir::StdId;
use smallvec::{SmallVec, smallvec};

use crate::ty::{Ty, TypeDefId};

use super::DeclDb;
use super::type_decl::{TypeDeclKind, UnionMemberKind};

/// Maximum generic arity tracked precisely before conservative widening to `TRUE`.
pub(super) const MAX_INHABITED_ARITY: usize = 16;

/// Maximum antichain length tracked precisely before conservative widening to `TRUE`.
pub(super) const MAX_INHABITED_MASKS: usize = 64;

/// Canonical DNF antichain of minimal required type-parameter bitmasks.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct InhabitedFn(SmallVec<[u32; 2]>);

impl InhabitedFn {
    /// Bottom element: never inhabited (`false`).
    pub const FALSE: Self = Self(SmallVec::new_const());

    /// Returns the canonical slice of minimal required type-parameter bitmasks.
    #[must_use]
    pub fn masks(&self) -> &[u32] {
        &self.0
    }

    /// Returns the top element: always inhabited (`true`).
    #[must_use]
    pub fn always_true() -> Self {
        Self(smallvec![0])
    }

    /// Returns `self` representing a single required type parameter `idx`.
    #[must_use]
    pub fn param(idx: u32) -> Self {
        if idx as usize >= MAX_INHABITED_ARITY {
            return Self::always_true();
        }
        Self(smallvec![1u32 << idx])
    }

    /// Returns `true` when no instantiation can ever inhabit this type.
    #[must_use]
    pub fn is_trivially_false(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns `true` when this type is inhabited regardless of its type arguments.
    #[must_use]
    pub fn is_always_true(&self) -> bool {
        self.0.as_slice() == [0]
    }

    /// Canonicalizes into a sorted minimal antichain, widening to `TRUE` if it exceeds
    /// [`MAX_INHABITED_MASKS`].
    pub fn normalize(&mut self) {
        if self.0.len() <= 1 {
            return;
        }
        self.0
            .sort_unstable_by_key(|&mask| (mask.count_ones(), mask));
        self.0.dedup();
        let mut kept: SmallVec<[u32; 2]> = SmallVec::new();
        for &m in &self.0 {
            if kept.iter().any(|&k| (k & m) == k) {
                continue;
            }
            kept.push(m);
            if kept.len() > MAX_INHABITED_MASKS {
                self.0 = smallvec![0];
                return;
            }
        }
        self.0 = kept;
    }

    /// Logical OR (disjunction / union of minimal masks).
    #[must_use]
    pub fn or(&self, other: &Self) -> Self {
        if self.is_always_true() || other.is_always_true() {
            return Self::always_true();
        }
        if self.is_trivially_false() {
            return other.clone();
        }
        if other.is_trivially_false() {
            return self.clone();
        }
        let mut out = self.0.clone();
        out.extend_from_slice(&other.0);
        let mut res = Self(out);
        res.normalize();
        res
    }

    /// Logical AND (conjunction / pairwise OR of required bitmasks).
    #[must_use]
    pub fn and(&self, other: &Self) -> Self {
        if self.is_trivially_false() || other.is_trivially_false() {
            return Self::FALSE;
        }
        if self.is_always_true() {
            return other.clone();
        }
        if other.is_always_true() {
            return self.clone();
        }
        if self.0.len().saturating_mul(other.0.len()) > MAX_INHABITED_MASKS * 8 {
            return Self::always_true();
        }
        let mut out = SmallVec::with_capacity(self.0.len() * other.0.len());
        for &a in &self.0 {
            for &b in &other.0 {
                out.push(a | b);
            }
        }
        let mut res = Self(out);
        res.normalize();
        res
    }

    /// Evaluates `self` by substituting each parameter bit `i` with `args[i]`.
    #[must_use]
    pub fn eval(&self, args: &[Self]) -> Self {
        if self.is_trivially_false() {
            return Self::FALSE;
        }
        if self.is_always_true() {
            return Self::always_true();
        }
        if args.len() > MAX_INHABITED_ARITY {
            return Self::always_true();
        }
        let mut disj = Self::FALSE;
        for &mask in &self.0 {
            let mut conj = Self::always_true();
            for (bit, arg) in args.iter().enumerate() {
                if ((mask >> bit) & 1) != 0 {
                    conj = conj.and(arg);
                    if conj.is_trivially_false() {
                        break;
                    }
                }
            }
            disj = disj.or(&conj);
            if disj.is_always_true() {
                return disj;
            }
        }
        disj
    }
}

/// Computes one fixed-point step of `inhabited(def)` using [`DeclDb`].
#[must_use]
pub fn compute_inhabited(db: &dyn DeclDb, def: &TypeDefId) -> InhabitedFn {
    match def {
        TypeDefId::Currency(_) => InhabitedFn::always_true(),
        TypeDefId::Std(std_id) => std_inhabited(*std_id),
        TypeDefId::Item(item_key) => {
            let Some(decl) = db.type_decl(item_key) else {
                return InhabitedFn::always_true();
            };
            match &decl.kind {
                TypeDeclKind::Record {
                    type_params,
                    fields,
                } => {
                    if type_params.len() > MAX_INHABITED_ARITY {
                        return InhabitedFn::always_true();
                    }
                    let mut acc = InhabitedFn::always_true();
                    for field in fields {
                        acc = acc.and(&ty_inhabited(db, &field.ty));
                        if acc.is_trivially_false() {
                            return InhabitedFn::FALSE;
                        }
                    }
                    acc
                }
                TypeDeclKind::Union {
                    type_params,
                    members,
                } => {
                    if type_params.len() > MAX_INHABITED_ARITY {
                        return InhabitedFn::always_true();
                    }
                    if members.is_empty() || decl.has_lost_part {
                        // The case that an error took out may be the one that ends it, and an empty
                        // union only arises from an error of the parser.
                        return InhabitedFn::always_true();
                    }
                    let mut acc = InhabitedFn::FALSE;
                    for member in members {
                        let m_inh = match &member.kind {
                            UnionMemberKind::TypeCase { ty }
                            | UnionMemberKind::TaggedObject { ty, .. } => ty_inhabited(db, ty),
                            UnionMemberKind::NewCase { fields, .. } => {
                                let mut c = InhabitedFn::always_true();
                                for f in fields {
                                    c = c.and(&ty_inhabited(db, &f.ty));
                                    if c.is_trivially_false() {
                                        break;
                                    }
                                }
                                c
                            }
                        };
                        acc = acc.or(&m_inh);
                        if acc.is_always_true() {
                            return acc;
                        }
                    }
                    acc
                }
                TypeDeclKind::Newtype { inner, .. } => ty_inhabited(db, inner),
                TypeDeclKind::Interface { .. }
                | TypeDeclKind::Foreign { .. }
                | TypeDeclKind::Collection { .. }
                | TypeDeclKind::Store { .. } => InhabitedFn::always_true(),
            }
        }
    }
}

fn std_inhabited(std_id: StdId) -> InhabitedFn {
    match std_id.name() {
        "never" => InhabitedFn::FALSE,
        // `Result<T, E> = Ok(T) | Err(E)`
        "Result" => InhabitedFn::param(0).or(&InhabitedFn::param(1)),
        // `MapEntry<K, V> = { K key; V value }`
        "MapEntry" => InhabitedFn::param(0).and(&InhabitedFn::param(1)),
        // Everything else (`List`, `Map`, `Set`, `Async`, `Stream`, `RequestError`, primitives,
        // etc.) always has at least one finite value (empty collection, nullary case, etc.).
        _ => InhabitedFn::always_true(),
    }
}

/// Whether there can be a value of the type `ty`. There's none of `never`, and none of a record that
/// holds one.
pub(crate) fn can_have_a_value(db: &dyn DeclDb, ty: &Ty) -> bool {
    !ty_inhabited(db, ty).is_trivially_false()
}

fn ty_inhabited(db: &dyn DeclDb, ty: &Ty) -> InhabitedFn {
    laros_base::maybe_grow(|| match ty {
        Ty::Never => InhabitedFn::FALSE,
        Ty::Prim(_)
        | Ty::Void
        | Ty::Unknown
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Var(_)
        | Ty::CatchErr(_)
        | Ty::Nullable(_)
        | Ty::Fn(_) => InhabitedFn::always_true(),
        Ty::Param(id) => InhabitedFn::param(id.0),
        Ty::Pii(inner) | Ty::Owned(inner) => ty_inhabited(db, inner),
        Ty::Adt(adt) => {
            let fn_val = db.inhabited(&adt.def);
            if fn_val.is_always_true() {
                return InhabitedFn::always_true();
            }
            if fn_val.is_trivially_false() {
                return InhabitedFn::FALSE;
            }
            let arg_vals: SmallVec<[InhabitedFn; 4]> =
                adt.args.iter().map(|a| ty_inhabited(db, a)).collect();
            fn_val.eval(&arg_vals)
        }
    })
}
