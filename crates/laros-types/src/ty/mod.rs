//! Salsa-free, lifetime-free, deterministic type representation for Laros
//! (Compiler → 11. Type checking → Types, as data).

mod def_id;
mod label;
mod print;

use std::cell::Cell;
use std::sync::Arc;

use laros_hir::StdId;

pub use def_id::TypeDefId;
pub(crate) use def_id::library_type;
pub(crate) use print::print_known;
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

/// Identifier for a `<Boundary>` `@catch` error union (populated in Phase 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatchId(pub u32);

/// The most parts a type can have. A declaration that passes its type parameter on twice, as in `Next<Two<T, T>>`, has
/// twice as many at each step, so a short text can make a type that no walk gets to the end of.
const MOST_PARTS: u32 = 10_000;

/// What a type holds at any depth, as bits.
type Holds = u8;
const UNKNOWN: Holds = 1;
const PARAM: Holds = 1 << 1;
const VAR: Holds = 1 << 2;
const SELF_TY: Holds = 1 << 3;
const LABEL: Holds = 1 << 4;
const TOO_LARGE: Holds = 1 << 5;

/// What's inside a type. Inference asks for it at each level it builds a type up by, so [`AdtTy`] and [`FnTy`] keep
/// the answer. Walking the type each time takes time quadratic in its depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Inside {
    holds: Holds,
    /// How many types it's made of, together with itself.
    size: u32,
}

impl Inside {
    /// Of a type made of those `parts`.
    fn of<'a>(parts: impl IntoIterator<Item = &'a Ty>) -> Self {
        let alone = Self { holds: 0, size: 1 };
        parts
            .into_iter()
            .map(Ty::inside)
            .fold(alone, |all, part| Self {
                holds: all.holds | part.holds,
                size: all.size.saturating_add(part.size),
            })
    }

    /// Of a type that had more than [`MOST_PARTS`], and has `count` times `Unknown` in their place.
    const fn of_a_cut_one(count: usize) -> Self {
        Self {
            holds: UNKNOWN | TOO_LARGE,
            size: 1 + count as u32,
        }
    }
}

/// Applied nominal type (`List<string>`, `User`, `Money<Inr>`, `Result<T, E>`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AdtTy {
    pub def: TypeDefId,
    pub args: Box<[Ty]>,
    inside: Inside,
}

/// Whose function it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FnOf {
    Laros,
    /// One of JavaScript, which a package calls or hands out. One that `waits` gives a promise of its value.
    Package {
        waits: bool,
    },
}

/// Function type (`(number, string) => boolean`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FnTy {
    pub params: Box<[Ty]>,
    pub ret: Ty,
    pub of: FnOf,
    inside: Inside,
}

impl FnTy {
    /// Whether it's one of JavaScript.
    pub(crate) fn is_foreign(&self) -> bool {
        self.of != FnOf::Laros
    }

    /// Whether it gives a promise of its value, as only one of JavaScript does.
    pub(crate) fn waits(&self) -> bool {
        self.of == FnOf::Package { waits: true }
    }

    /// The same function with other types in it.
    fn with(&self, change: impl Fn(&Ty) -> Ty) -> Ty {
        let params: Box<[Ty]> = self.params.iter().map(&change).collect();
        Ty::function(params, change(&self.ret), self.of)
    }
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
    /// A value from JavaScript that Laros doesn't know the shape of (API reference → 7.3 → `JsValue`).
    JsValue,
    SelfTy,
    Param(TypeParamId),
    Var(InferVar),
    CatchErr(CatchId),
    /// Always constructed via [`Ty::nullable`], which flattens `T??` to `T?` and preserves
    /// `Unknown` and `Never`.
    Nullable(Arc<Ty>),
    Adt(Arc<AdtTy>),
    Fn(Arc<FnTy>),
    /// Always constructed via [`Ty::pii`], which writes each labeled type in one way.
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

    /// Whether it's a live type, whose values change by themselves. An `Async<T>?`, which may be missing, isn't one.
    #[must_use]
    pub fn is_live(&self) -> bool {
        matches!(self, Self::Adt(adt) if matches!(adt.def, TypeDefId::Std(id) if id.is_live()))
    }

    /// Constructs an applied nominal type.
    #[must_use]
    pub fn adt(def: TypeDefId, args: impl Into<Box<[Self]>>) -> Self {
        let mut args: Box<[Self]> = args.into();
        let mut inside = Inside::of(&args);
        if inside.size > MOST_PARTS {
            args.fill(Self::Unknown);
            inside = Inside::of_a_cut_one(args.len());
        }
        Self::Adt(Arc::new(AdtTy { def, args, inside }))
    }

    /// Constructs a standard library nominal type with arguments.
    #[must_use]
    pub fn std_adt(id: StdId, args: impl Into<Box<[Self]>>) -> Self {
        Self::adt(TypeDefId::Std(id), args)
    }

    /// Constructs a function type.
    #[must_use]
    pub fn func(params: impl Into<Box<[Self]>>, ret: Self) -> Self {
        Self::function(params.into(), ret, FnOf::Laros)
    }

    pub(crate) fn function(mut params: Box<[Self]>, mut ret: Self, of: FnOf) -> Self {
        let mut inside = Inside::of(params.iter().chain([&ret]));
        if inside.size > MOST_PARTS {
            params.fill(Self::Unknown);
            ret = Self::Unknown;
            inside = Inside::of_a_cut_one(params.len() + 1);
        }
        Self::Fn(Arc::new(FnTy {
            params,
            ret,
            of,
            inside,
        }))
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

    fn inside(&self) -> Inside {
        let holds = match self {
            Self::Adt(adt) => return adt.inside,
            Self::Fn(fn_ty) => return fn_ty.inside,
            Self::Nullable(inner) | Self::Owned(inner) => {
                return laros_base::maybe_grow(|| Inside::of([&**inner]));
            }
            Self::Pii(inner) => {
                let mut inside = laros_base::maybe_grow(|| Inside::of([&**inner]));
                inside.holds |= LABEL;
                return inside;
            }
            Self::Unknown => UNKNOWN,
            Self::Param(_) => PARAM,
            Self::Var(_) => VAR,
            Self::SelfTy => SELF_TY,
            Self::Prim(_) | Self::Void | Self::Never | Self::JsValue | Self::CatchErr(_) => 0,
        };
        Inside { holds, size: 1 }
    }

    fn holds(&self) -> Holds {
        self.inside().holds
    }

    /// The type parameter that it mentions first, at any depth.
    pub(crate) fn first_param(&self) -> Option<TypeParamId> {
        let first = Cell::new(None);
        self.any_node(&|it| {
            if let Self::Param(param) = it {
                first.set(Some(*param));
            }
            first.get().is_some()
        });
        first.get()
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

    /// Whether it or a part of it had too many parts, which are `Unknown` now.
    pub(crate) fn is_too_large(&self) -> bool {
        self.holds() & TOO_LARGE != 0
    }

    /// Returns `true` if this type mentions any generic `TypeParamId` at any depth.
    #[must_use]
    pub fn contains_param(&self) -> bool {
        self.holds() & PARAM != 0
    }

    /// Returns `true` if this type mentions the label `Pii` at any depth. The fields of a record aren't looked at.
    #[must_use]
    pub(crate) fn contains_label(&self) -> bool {
        self.holds() & LABEL != 0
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

    /// Substitutes `TypeParamId(i)` with `args[i]` when in range. A part without one stays the same.
    #[must_use]
    pub fn subst_params(&self, args: &[Self]) -> Self {
        if args.is_empty() || !self.contains_param() {
            return self.clone();
        }
        laros_base::maybe_grow(|| match self {
            Self::Param(id) => args
                .get(id.0 as usize)
                .cloned()
                .unwrap_or_else(|| self.clone()),
            Self::Nullable(inner) => Self::nullable(inner.subst_params(args)),
            Self::Adt(adt) => {
                let new_args: Box<[Self]> = adt.args.iter().map(|a| a.subst_params(args)).collect();
                Self::adt(adt.def.clone(), new_args).or_its_stream()
            }
            Self::Fn(fn_ty) => fn_ty.with(|part| part.subst_params(args)),
            Self::Pii(inner) => Self::pii(inner.subst_params(args)),
            Self::Owned(inner) => Self::owned(inner.subst_params(args)),
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::SelfTy
            | Self::Var(_)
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

    /// Substitutes every occurrence of [`Self::SelfTy`] with `self_ty`. A part without one stays the same.
    #[must_use]
    pub fn subst_self(&self, self_ty: &Self) -> Self {
        if !self.contains_self() {
            return self.clone();
        }
        laros_base::maybe_grow(|| match self {
            Self::SelfTy => self_ty.clone(),
            Self::Nullable(inner) => Self::nullable(inner.subst_self(self_ty)),
            Self::Adt(adt) => {
                let new_args: Box<[Self]> =
                    adt.args.iter().map(|a| a.subst_self(self_ty)).collect();
                Self::adt(adt.def.clone(), new_args)
            }
            Self::Fn(fn_ty) => fn_ty.with(|part| part.subst_self(self_ty)),
            Self::Pii(inner) => Self::pii(inner.subst_self(self_ty)),
            Self::Owned(inner) => Self::owned(inner.subst_self(self_ty)),
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::Param(_)
            | Self::Var(_)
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
        laros_base::maybe_grow(|| match self {
            Self::Var(v) => resolve(*v).unwrap_or_else(|| self.clone()),
            Self::Nullable(inner) => Self::nullable(inner.subst_vars(resolve)),
            Self::Adt(adt) => {
                let new_args: Box<[Self]> =
                    adt.args.iter().map(|a| a.subst_vars(resolve)).collect();
                Self::adt(adt.def.clone(), new_args)
            }
            Self::Fn(fn_ty) => fn_ty.with(|part| part.subst_vars(resolve)),
            Self::Pii(inner) => Self::pii(inner.subst_vars(resolve)),
            Self::Owned(inner) => Self::owned(inner.subst_vars(resolve)),
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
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
