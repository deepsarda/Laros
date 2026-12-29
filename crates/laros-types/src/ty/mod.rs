//! Salsa-free, lifetime-free, deterministic type representation for Laros
//! (Compiler → 11. Type checking → Types, as data).

mod def_id;
mod print;

use std::sync::Arc;

use laros_hir::StdId;

pub use def_id::TypeDefId;
pub use print::{print_ty, print_ty_with};

/// Primitive scalar types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Prim {
    String,
    Number,
    Boolean,
}

impl Prim {
    /// The Laros keyword spelling of this primitive.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Number => "number",
            Self::Boolean => "boolean",
        }
    }
}

/// Index of a declaration's generic type parameter (`0`, `1`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeParamId(pub u32);

/// Body-local inference variable used while inferring a single body.
/// Must never escape `infer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InferVar(pub u32);

/// Identifier for a type imported from an npm package or TypeScript binding file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PkgTypeId {
    pub package: Box<str>,
    pub name: Box<str>,
}

/// Identifier for a `<Boundary>` `@catch` error union (populated in Phase 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatchId(pub u32);

/// What a type holds at any depth, as bits. Inference asks for it at each level it builds a type up by, so
/// [`AdtTy`] and [`FnTy`] keep the answer. Walking the type each time takes time quadratic in its depth.
type Holds = u8;
const UNKNOWN: Holds = 1;
const PARAM: Holds = 1 << 1;
const VAR: Holds = 1 << 2;
const SELF_TY: Holds = 1 << 3;

/// Applied nominal type (`List<string>`, `User`, `Money<Inr>`, `Result<T, E>`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AdtTy {
    pub def: TypeDefId,
    pub args: Box<[Ty]>,
    holds: Holds,
}

/// Function type (`(number, string) => boolean`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FnTy {
    pub params: Box<[Ty]>,
    pub ret: Ty,
    holds: Holds,
}

/// Position-free, Salsa-free Laros type.
///
/// Compound/recursive variants are wrapped in `Arc` so cloning a `Ty` is cheap and the enum stays
/// compact. No byte offsets, spans, lifetimes, or global interners exist anywhere in `Ty`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ty {
    Prim(Prim),
    Void,
    Never,
    Unknown,
    JsValue,
    SelfTy,
    Param(TypeParamId),
    Var(InferVar),
    Package(PkgTypeId),
    CatchErr(CatchId),
    /// Always constructed via [`Ty::nullable`], which flattens `T??` to `T?` and preserves
    /// `Unknown` and `Never`.
    Nullable(Arc<Ty>),
    Adt(Arc<AdtTy>),
    Fn(Arc<FnTy>),
    Pii(Arc<Ty>),
    Owned(Arc<Ty>),
}

impl Ty {
    pub const STRING: Self = Self::Prim(Prim::String);
    pub const NUMBER: Self = Self::Prim(Prim::Number);
    pub const BOOLEAN: Self = Self::Prim(Prim::Boolean);

    /// Constructs a nullable type, flattening nested `Nullable` (`T??` -> `T?`) and preserving
    /// `Unknown`. `Never` is wrapped as `Nullable(Never)` because `never?` is inhabited by `null`.
    #[must_use]
    pub fn nullable(inner: Self) -> Self {
        match inner {
            Self::Nullable(_) | Self::Unknown => inner,
            other @ (Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_)
            | Self::Package(_)
            | Self::CatchErr(_)
            | Self::Adt(_)
            | Self::Fn(_)
            | Self::Pii(_)
            | Self::Owned(_)) => Self::Nullable(Arc::new(other)),
        }
    }

    /// The type without its `?`.
    #[must_use]
    pub fn behind_null(&self) -> &Self {
        if let Self::Nullable(inner) = self {
            inner
        } else {
            self
        }
    }

    /// Constructs an applied nominal type.
    #[must_use]
    pub fn adt(def: TypeDefId, args: impl Into<Box<[Self]>>) -> Self {
        let args: Box<[Self]> = args.into();
        let holds = args.iter().fold(0, |held, arg| held | arg.holds());
        Self::Adt(Arc::new(AdtTy { def, args, holds }))
    }

    /// Constructs a standard library nominal type with arguments.
    #[must_use]
    pub fn std_adt(id: StdId, args: impl Into<Box<[Self]>>) -> Self {
        Self::adt(TypeDefId::Std(id), args)
    }

    /// Constructs a function type.
    #[must_use]
    pub fn func(params: impl Into<Box<[Self]>>, ret: Self) -> Self {
        let params: Box<[Self]> = params.into();
        let holds = params.iter().fold(ret.holds(), |held, p| held | p.holds());
        Self::Fn(Arc::new(FnTy { params, ret, holds }))
    }

    /// Wraps a type in the `Pii<T>` personal-data label.
    ///
    /// If `inner` is `Unknown`, returns `Unknown` to prevent cascading errors.
    #[must_use]
    pub fn pii(inner: Self) -> Self {
        match inner {
            Self::Unknown => Self::Unknown,
            other @ (Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_)
            | Self::Package(_)
            | Self::CatchErr(_)
            | Self::Nullable(_)
            | Self::Adt(_)
            | Self::Fn(_)
            | Self::Pii(_)
            | Self::Owned(_)) => Self::Pii(Arc::new(other)),
        }
    }

    /// Wraps a type in `Owned<T>`.
    #[must_use]
    pub fn owned(inner: Self) -> Self {
        match inner {
            Self::Unknown => Self::Unknown,
            other @ (Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_)
            | Self::Package(_)
            | Self::CatchErr(_)
            | Self::Nullable(_)
            | Self::Adt(_)
            | Self::Fn(_)
            | Self::Pii(_)
            | Self::Owned(_)) => Self::Owned(Arc::new(other)),
        }
    }

    /// Returns `true` if this type is directly `Unknown`.
    #[must_use]
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }

    fn holds(&self) -> Holds {
        match self {
            Self::Adt(adt) => adt.holds,
            Self::Fn(fn_ty) => fn_ty.holds,
            Self::Nullable(inner) | Self::Pii(inner) | Self::Owned(inner) => {
                laros_base::maybe_grow(|| inner.holds())
            }
            Self::Unknown => UNKNOWN,
            Self::Param(_) => PARAM,
            Self::Var(_) => VAR,
            Self::SelfTy => SELF_TY,
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::JsValue
            | Self::Package(_)
            | Self::CatchErr(_) => 0,
        }
    }

    pub(crate) fn any_node(&self, pred: &impl Fn(&Self) -> bool) -> bool {
        laros_base::maybe_grow(|| {
            if pred(self) {
                return true;
            }
            match self {
                Self::Prim(_)
                | Self::Void
                | Self::Never
                | Self::Unknown
                | Self::JsValue
                | Self::SelfTy
                | Self::Param(_)
                | Self::Var(_)
                | Self::Package(_)
                | Self::CatchErr(_) => false,
                Self::Nullable(inner) | Self::Pii(inner) | Self::Owned(inner) => {
                    inner.any_node(pred)
                }
                Self::Adt(adt) => adt.args.iter().any(|a| a.any_node(pred)),
                Self::Fn(fn_ty) => {
                    fn_ty.params.iter().any(|p| p.any_node(pred)) || fn_ty.ret.any_node(pred)
                }
            }
        })
    }

    /// Returns `true` if `Unknown` appears anywhere inside this type at any depth
    /// (Compiler → 11. Type checking → Types, as data: no mismatch is reported when either side holds `Unknown`).
    #[must_use]
    pub fn contains_unknown(&self) -> bool {
        self.holds() & UNKNOWN != 0
    }

    /// Returns `true` if this type mentions any generic `TypeParamId` at any depth.
    #[must_use]
    pub fn contains_param(&self) -> bool {
        self.holds() & PARAM != 0
    }

    /// Returns `true` if this type mentions any body-local `InferVar` at any depth.
    #[must_use]
    pub fn contains_var(&self) -> bool {
        self.holds() & VAR != 0
    }

    /// Returns `true` if this type mentions any `SelfTy` at any depth.
    #[must_use]
    pub fn contains_self(&self) -> bool {
        self.holds() & SELF_TY != 0
    }

    /// Returns `true` if a mismatch check between `self` and `other` should be suppressed because
    /// either side contains `Unknown` at any depth.
    #[must_use]
    pub fn should_suppress_mismatch(&self, other: &Self) -> bool {
        self.contains_unknown() || other.contains_unknown()
    }

    /// Substitutes `TypeParamId(i)` with `args[i]` when in range.
    ///
    /// Runs the `contains_param` guard once at the top level and recurses without re-scanning
    /// subtrees (`O(N)` instead of `O(D^2)`).
    #[must_use]
    pub fn subst_params(&self, args: &[Self]) -> Self {
        if args.is_empty() || !self.contains_param() {
            return self.clone();
        }
        self.subst_params_inner(args)
    }

    fn subst_params_inner(&self, args: &[Self]) -> Self {
        laros_base::maybe_grow(|| match self {
            Self::Param(id) => args
                .get(id.0 as usize)
                .cloned()
                .unwrap_or_else(|| self.clone()),
            Self::Nullable(inner) => Self::nullable(inner.subst_params_inner(args)),
            Self::Adt(adt) => {
                let new_args: Box<[Self]> = adt
                    .args
                    .iter()
                    .map(|a| a.subst_params_inner(args))
                    .collect();
                Self::adt(adt.def.clone(), new_args).or_its_stream()
            }
            Self::Fn(fn_ty) => {
                let params: Box<[Self]> = fn_ty
                    .params
                    .iter()
                    .map(|p| p.subst_params_inner(args))
                    .collect();
                Self::func(params, fn_ty.ret.subst_params_inner(args))
            }
            Self::Pii(inner) => Self::pii(inner.subst_params_inner(args)),
            Self::Owned(inner) => Self::owned(inner.subst_params_inner(args)),
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::SelfTy
            | Self::Var(_)
            | Self::Package(_)
            | Self::CatchErr(_) => self.clone(),
        })
    }

    /// The state of a run that gives a stream is that stream, with the run's errors: a `Stream<C, E>` for the
    /// `Async<T, E, S>` that the library declares, where `T` is a `Stream<C>` (API reference → 10.2).
    fn or_its_stream(self) -> Self {
        if let Self::Adt(state) = &self
            && state.def.is_std_named("Async")
            && let [Self::Adt(value), error, ..] = &state.args[..]
            && value.def.is_std_named("Stream")
            && let [chunk, ..] = &value.args[..]
        {
            return Self::adt(value.def.clone(), [chunk.clone(), error.clone()]);
        }
        self
    }

    /// Substitutes every occurrence of [`Self::SelfTy`] with `self_ty`.
    ///
    /// Runs the `contains_self` guard once at the top level (`O(N)`).
    #[must_use]
    pub fn subst_self(&self, self_ty: &Self) -> Self {
        if !self.contains_self() {
            return self.clone();
        }
        self.subst_self_inner(self_ty)
    }

    fn subst_self_inner(&self, self_ty: &Self) -> Self {
        laros_base::maybe_grow(|| match self {
            Self::SelfTy => self_ty.clone(),
            Self::Nullable(inner) => Self::nullable(inner.subst_self_inner(self_ty)),
            Self::Adt(adt) => {
                let new_args: Box<[Self]> = adt
                    .args
                    .iter()
                    .map(|a| a.subst_self_inner(self_ty))
                    .collect();
                Self::adt(adt.def.clone(), new_args)
            }
            Self::Fn(fn_ty) => {
                let params: Box<[Self]> = fn_ty
                    .params
                    .iter()
                    .map(|p| p.subst_self_inner(self_ty))
                    .collect();
                Self::func(params, fn_ty.ret.subst_self_inner(self_ty))
            }
            Self::Pii(inner) => Self::pii(inner.subst_self_inner(self_ty)),
            Self::Owned(inner) => Self::owned(inner.subst_self_inner(self_ty)),
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::Param(_)
            | Self::Var(_)
            | Self::Package(_)
            | Self::CatchErr(_) => self.clone(),
        })
    }

    /// Substitutes body-local [`InferVar`]s using `resolve`. Used when finalizing `InferenceResult`
    /// so no `Ty::Var` escapes `infer`.
    #[must_use]
    pub fn subst_vars(&self, resolve: &impl Fn(InferVar) -> Option<Self>) -> Self {
        if !self.contains_var() {
            return self.clone();
        }
        self.subst_vars_inner(resolve)
    }

    fn subst_vars_inner(&self, resolve: &impl Fn(InferVar) -> Option<Self>) -> Self {
        laros_base::maybe_grow(|| match self {
            Self::Var(v) => resolve(*v).unwrap_or_else(|| self.clone()),
            Self::Nullable(inner) => Self::nullable(inner.subst_vars_inner(resolve)),
            Self::Adt(adt) => {
                let new_args: Box<[Self]> = adt
                    .args
                    .iter()
                    .map(|a| a.subst_vars_inner(resolve))
                    .collect();
                Self::adt(adt.def.clone(), new_args)
            }
            Self::Fn(fn_ty) => {
                let params: Box<[Self]> = fn_ty
                    .params
                    .iter()
                    .map(|p| p.subst_vars_inner(resolve))
                    .collect();
                Self::func(params, fn_ty.ret.subst_vars_inner(resolve))
            }
            Self::Pii(inner) => Self::pii(inner.subst_vars_inner(resolve)),
            Self::Owned(inner) => Self::owned(inner.subst_vars_inner(resolve)),
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Package(_)
            | Self::CatchErr(_) => self.clone(),
        })
    }

    /// Returns the nesting depth of this type (Compiler → 11. Type checking → Generic calls, and inference → The overlap check on a generic union, once its types are real):
    /// primitives/params/nullary types are `0`, `List<T>` is `1`, `List<List<string>>` is `2`.
    #[must_use]
    pub fn depth(&self) -> usize {
        laros_base::maybe_grow(|| match self {
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_)
            | Self::Package(_)
            | Self::CatchErr(_) => 0,
            Self::Nullable(inner) | Self::Pii(inner) | Self::Owned(inner) => inner.depth() + 1,
            Self::Adt(adt) => adt.args.iter().map(Self::depth).max().map_or(0, |d| d + 1),
            Self::Fn(fn_ty) => {
                let max_child = fn_ty
                    .params
                    .iter()
                    .map(Self::depth)
                    .chain(std::iter::once(fn_ty.ret.depth()))
                    .max()
                    .unwrap_or(0);
                max_child + 1
            }
        })
    }
}
